//! Test utilities for writing integration tests against a Wayland compositor.
//!
//! This module provides lightweight Wayland client primitives designed for use
//! in integration tests. Unlike the full `AppRunner` stack, these utilities
//! don't require EGL/Skia — they use SHM buffers and raw protocol interactions.
//!
//! # Example
//!
//! ```no_run
//! use otto_kit::testing::TestClient;
//!
//! let mut client = TestClient::connect("wayland-1").unwrap();
//! let toplevel = client.create_toplevel("test-window", 200, 150);
//! client.roundtrip().unwrap();
//! assert!(toplevel.lock().unwrap().configured);
//! ```

use std::{
    os::unix::io::{AsFd, AsRawFd},
    os::unix::net::UnixStream,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};

use wayland_client::{
    protocol::{
        wl_buffer, wl_callback, wl_compositor, wl_data_device, wl_data_device_manager,
        wl_data_offer, wl_data_source, wl_keyboard, wl_pointer, wl_region, wl_registry, wl_seat,
        wl_shm, wl_shm_pool, wl_subcompositor, wl_subsurface, wl_surface,
    },
    Connection, Dispatch, EventQueue, QueueHandle,
};
use wayland_protocols::xdg::shell::client::{
    xdg_popup, xdg_positioner, xdg_surface, xdg_toplevel, xdg_wm_base,
};

use wayland_protocols::wp::cursor_shape::v1::client::{
    wp_cursor_shape_device_v1, wp_cursor_shape_manager_v1,
};
use wayland_protocols::wp::text_input::zv3::client::{
    zwp_text_input_manager_v3, zwp_text_input_v3,
};

use crate::protocols::{
    otto_style_transaction_v1, otto_surface_style_manager_v1, otto_surface_style_v1,
    otto_timing_function_v1,
};
use wayland_protocols::ext::background_effect::v1::client::{
    ext_background_effect_manager_v1, ext_background_effect_surface_v1,
};
pub use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_shell_v1::Layer;
pub use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::KeyboardInteractivity;
use wayland_protocols_wlr::layer_shell::v1::client::{zwlr_layer_shell_v1, zwlr_layer_surface_v1};

/// Shared state for the test client's Wayland event dispatching.
#[derive(Debug)]
pub struct TestClientState {
    pub wl_compositor: Option<wl_compositor::WlCompositor>,
    pub wl_subcompositor: Option<wl_subcompositor::WlSubcompositor>,
    pub zwlr_layer_shell: Option<zwlr_layer_shell_v1::ZwlrLayerShellV1>,
    /// Every layer surface this client has created, so a configure can be
    /// routed back to the one it belongs to.
    pub layer_surfaces: Vec<Arc<Mutex<TestLayerSurface>>>,
    pub wl_shm: Option<wl_shm::WlShm>,
    pub wl_seat: Option<wl_seat::WlSeat>,
    pub xdg_wm_base: Option<xdg_wm_base::XdgWmBase>,
    /// The compositor-side material protocol, when the compositor advertises it.
    pub otto_surface_style_manager:
        Option<otto_surface_style_manager_v1::OttoSurfaceStyleManagerV1>,
    pub ext_background_effect_manager:
        Option<ext_background_effect_manager_v1::ExtBackgroundEffectManagerV1>,
    /// The `capabilities` bitmask the background-effect global sent on bind.
    pub background_effect_capabilities: Option<u32>,
    pub shm_formats: Vec<wl_shm::Format>,
    /// The seat's keyboard, once the compositor announces the capability.
    pub wl_keyboard: Option<wl_keyboard::WlKeyboard>,
    /// The text-input manager, for a test acting as an application with a
    /// text field that reports where its caret is.
    pub text_input_manager: Option<zwp_text_input_manager_v3::ZwpTextInputManagerV3>,
    pub text_input: Option<zwp_text_input_v3::ZwpTextInputV3>,
    /// Whether the compositor has told the text input it has focus
    /// (`zwp_text_input_v3.enter` without a later `leave`).
    pub text_input_entered: bool,
    /// Every `zwp_text_input_v3.done` serial received, in order.
    pub text_input_done_serials: Vec<u32>,
    /// Keys delivered to this client, as `(evdev code, pressed)` in arrival
    /// order — what a remote input injector's key presses look like from the
    /// application's side.
    pub keys: Vec<(u32, bool)>,
    /// Every keymap the compositor sent, as xkb text, in arrival order. A
    /// virtual keyboard brings its own, so the last one is what the keys in
    /// `keys` mean.
    pub keymaps: Vec<String>,
    /// Whether the compositor has given this client's surface keyboard focus.
    pub keyboard_focused: bool,
    /// The seat's pointer, once the compositor announces the capability.
    pub wl_pointer: Option<wl_pointer::WlPointer>,
    /// The serial of the most recent pointer button press. Starting a drag
    /// needs one: the compositor checks it against the grab it handed out, and
    /// a made-up number is refused.
    pub last_button_serial: Option<u32>,
    /// The serial of the most recent `wl_pointer.enter`. Naming a cursor shape
    /// needs one, the same way starting a drag needs a press serial.
    pub last_enter_serial: Option<u32>,
    /// The cursor-shape protocol, when the compositor advertises it. A client
    /// that binds this asks for a cursor by name and lets the compositor draw
    /// it, rather than uploading a bitmap of its own.
    pub wp_cursor_shape_manager: Option<wp_cursor_shape_manager_v1::WpCursorShapeManagerV1>,
    /// Drag and drop, when the compositor advertises it.
    pub wl_data_device_manager: Option<wl_data_device_manager::WlDataDeviceManager>,
    pub wl_data_device: Option<wl_data_device::WlDataDevice>,
    /// Set when a drag this client started was cancelled by the compositor.
    pub drag_cancelled: bool,
}

impl TestClientState {
    fn new() -> Self {
        Self {
            wl_compositor: None,
            wl_subcompositor: None,
            zwlr_layer_shell: None,
            layer_surfaces: Vec::new(),
            wl_shm: None,
            wl_seat: None,
            xdg_wm_base: None,
            otto_surface_style_manager: None,
            ext_background_effect_manager: None,
            background_effect_capabilities: None,
            shm_formats: Vec::new(),
            wl_keyboard: None,
            text_input_manager: None,
            text_input: None,
            text_input_entered: false,
            text_input_done_serials: Vec::new(),
            keys: Vec::new(),
            keymaps: Vec::new(),
            keyboard_focused: false,
            wl_pointer: None,
            last_button_serial: None,
            last_enter_serial: None,
            wp_cursor_shape_manager: None,
            wl_data_device_manager: None,
            wl_data_device: None,
            drag_cancelled: false,
        }
    }
}

/// A lightweight Wayland client for integration testing.
///
/// Connects to a compositor via the given socket name and provides methods
/// for creating surfaces, toplevels, and performing roundtrips.
pub struct TestClient {
    pub conn: Connection,
    pub queue: EventQueue<TestClientState>,
    pub qh: QueueHandle<TestClientState>,
    pub state: TestClientState,
}

/// How long a blocking client call waits before giving up.
///
/// Nothing here should ever take seconds: the compositor under test runs in a
/// thread of the same process and dispatches every 16ms. A wait this long means
/// it has stopped dispatching — a bug worth a failed test, never a test run
/// that hangs until CI times it out an hour later.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

/// User data for the `wl_display.sync` callback a bounded roundtrip waits on.
struct SyncDone(Arc<AtomicBool>);

impl Dispatch<wl_callback::WlCallback, SyncDone> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_callback::WlCallback,
        _event: wl_callback::Event,
        data: &SyncDone,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        data.0.store(true, Ordering::SeqCst);
    }
}

impl TestClient {
    /// Connect to the compositor at the given socket name.
    pub fn connect(socket_name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let socket_path = crate::xdg::runtime_dir()
            .ok_or("no runtime directory to find the compositor's socket in")?
            .join(socket_name);

        Self::from_stream(UnixStream::connect(&socket_path)?)
    }

    /// Connect over an already connected socket — one end of a socketpair
    /// the compositor handed out, the way it connects its own components.
    pub fn from_stream(stream: UnixStream) -> Result<Self, Box<dyn std::error::Error>> {
        let conn = Connection::from_socket(stream)?;
        let mut queue = conn.new_event_queue();
        let qh = queue.handle();

        let display = conn.display();
        display.get_registry(&qh, ());

        let mut state = TestClientState::new();
        // Initial roundtrip to bind globals
        queue.roundtrip(&mut state)?;

        Ok(Self {
            conn,
            queue,
            qh,
            state,
        })
    }

    /// Perform a blocking roundtrip — sends pending requests and waits for
    /// the compositor to process them and respond.
    ///
    /// Bounded by [`DEFAULT_TIMEOUT`]: an unresponsive compositor fails the
    /// test rather than hanging it. Use [`TestClient::roundtrip_timeout`] to
    /// pick a different bound.
    pub fn roundtrip(&mut self) -> Result<usize, Box<dyn std::error::Error>> {
        self.roundtrip_timeout(DEFAULT_TIMEOUT)
    }

    /// A roundtrip that gives up after `timeout` instead of blocking forever.
    ///
    /// `wayland_client`'s own `roundtrip` waits on the socket with no deadline,
    /// so a compositor that stops dispatching wedges the whole test binary. This
    /// drives the same `wl_display.sync` handshake by hand, polling the
    /// connection fd so the wait can end.
    pub fn roundtrip_timeout(
        &mut self,
        timeout: Duration,
    ) -> Result<usize, Box<dyn std::error::Error>> {
        let done = Arc::new(AtomicBool::new(false));
        self.conn.display().sync(&self.qh, SyncDone(done.clone()));

        let deadline = Instant::now() + timeout;
        let mut dispatched = 0;
        loop {
            self.conn.flush()?;
            dispatched += self.queue.dispatch_pending(&mut self.state)?;
            if done.load(Ordering::SeqCst) {
                return Ok(dispatched);
            }

            let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                return Err(format!(
                    "compositor did not answer wl_display.sync within {timeout:?}"
                )
                .into());
            };

            // `prepare_read` returns `None` when another event was queued
            // between the dispatch above and now — loop round and drain it.
            let Some(guard) = self.queue.prepare_read() else {
                continue;
            };
            if poll_readable(guard.connection_fd().as_raw_fd(), remaining)? {
                guard.read()?;
            }
        }
    }

    /// Dispatch pending events without blocking.
    pub fn dispatch_pending(&mut self) -> Result<usize, Box<dyn std::error::Error>> {
        let n = self.queue.dispatch_pending(&mut self.state)?;
        self.conn.flush()?;
        Ok(n)
    }

    /// Create a wl_surface.
    pub fn create_surface(&self) -> wl_surface::WlSurface {
        self.state
            .wl_compositor
            .as_ref()
            .expect("compositor not bound")
            .create_surface(&self.qh, ())
    }

    /// Ask the compositor to give a surface a translucent, blurred material,
    /// the way a real otto-kit app dresses its popups.
    ///
    /// Returns the style object so the caller can keep it alive — dropping it
    /// destroys the style and the surface goes back to plain. Returns `None`
    /// when the compositor does not advertise `otto_surface_style_manager_v1`.
    pub fn request_material(
        &self,
        surface: &wl_surface::WlSurface,
    ) -> Option<otto_surface_style_v1::OttoSurfaceStyleV1> {
        let manager = self.state.otto_surface_style_manager.as_ref()?;
        let style = manager.get_surface_style(surface, &self.qh, ());
        style.set_background_color(0.9, 0.9, 0.9, 0.85);
        style.set_blend_mode(otto_surface_style_v1::BlendMode::BackgroundBlur);
        Some(style)
    }

    /// Ask for the standard `ext-background-effect-v1` blur behind `surface`,
    /// the way foot or wezterm do with a translucent background: the whole
    /// surface as the blur region. Takes effect on the surface's next commit.
    ///
    /// Returns the effect object so the caller can keep it alive — dropping
    /// it removes the blur on the next commit. Returns `None` when the
    /// compositor does not advertise `ext_background_effect_manager_v1`.
    pub fn request_background_blur(
        &self,
        surface: &wl_surface::WlSurface,
        width: i32,
        height: i32,
    ) -> Option<ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1> {
        let manager = self.state.ext_background_effect_manager.as_ref()?;
        let effect = manager.get_background_effect(surface, &self.qh, ());
        let region = self
            .state
            .wl_compositor
            .as_ref()
            .expect("compositor not bound")
            .create_region(&self.qh, ());
        region.add(0, 0, width, height);
        effect.set_blur_region(Some(&region));
        region.destroy();
        Some(effect)
    }

    /// Ask the compositor to round the surface's corners, the way every
    /// otto-kit window does. The client's buffer keeps its square corners —
    /// the rounding is a clip the compositor applies — which is exactly why
    /// such a window cannot be scanned out raw.
    pub fn request_rounded(
        &self,
        surface: &wl_surface::WlSurface,
    ) -> Option<otto_surface_style_v1::OttoSurfaceStyleV1> {
        let manager = self.state.otto_surface_style_manager.as_ref()?;
        let style = manager.get_surface_style(surface, &self.qh, ());
        style.set_corner_radius(36.0);
        style.set_masks_to_bounds(otto_surface_style_v1::ClipMode::Enabled);
        Some(style)
    }

    /// A drag icon: a plain surface with a buffer already attached, ready to
    /// be handed to [`Self::start_drag`].
    ///
    /// It is *not* committed here. A surface only takes the drag-icon role
    /// when `start_drag` gives it one, and committing a buffer before that
    /// would map it as an ordinary surface instead.
    pub fn create_drag_icon(
        &mut self,
        width: u32,
        height: u32,
    ) -> (wl_surface::WlSurface, ShmBuffer) {
        let shm = self.state.wl_shm.clone().expect("shm not bound");
        let buffer = ShmBuffer::new(&shm, &self.qh, width, height);
        let surface = self.create_surface();
        surface.attach(Some(buffer.buffer()), 0, 0);
        (surface, buffer)
    }

    /// Start a drag from `origin`, optionally carrying `icon` under the
    /// cursor — what a file manager does when a press turns into a drag.
    ///
    /// Needs a real press serial, so the caller has to have pressed the
    /// pointer over `origin` first; returns `None` when no press has been
    /// seen, rather than inventing one the compositor would refuse.
    pub fn start_drag(
        &mut self,
        origin: &wl_surface::WlSurface,
        icon: Option<&wl_surface::WlSurface>,
        mime_types: &[&str],
    ) -> Option<wl_data_source::WlDataSource> {
        let manager = self.state.wl_data_device_manager.clone()?;
        let seat = self.state.wl_seat.clone()?;
        let serial = self.state.last_button_serial?;

        let device = match self.state.wl_data_device.clone() {
            Some(device) => device,
            None => {
                let device = manager.get_data_device(&seat, &self.qh, ());
                self.state.wl_data_device = Some(device.clone());
                device
            }
        };

        let source = manager.create_data_source(&self.qh, ());
        for mime in mime_types {
            source.offer(mime.to_string());
        }
        device.start_drag(Some(&source), origin, icon, serial);
        // The icon has its role now, so its buffer can go up.
        if let Some(icon) = icon {
            icon.damage(0, 0, i32::MAX, i32::MAX);
            icon.commit();
        }
        Some(source)
    }

    /// Create an XDG toplevel window and attach a minimal SHM buffer.
    ///
    /// Returns a shared reference to the toplevel state which tracks
    /// configure events.
    /// Hand the compositor a cursor bitmap of this client's own, the way a
    /// client that does not use the cursor-shape protocol does — Chromium
    /// among them.
    ///
    /// Returns the cursor surface and its buffer, which the caller keeps
    /// alive, or `None` when the pointer has not entered one of this client's
    /// surfaces yet: the enter serial is what authorises the request.
    pub fn set_cursor_surface(
        &mut self,
        width: u32,
        height: u32,
    ) -> Option<(wl_surface::WlSurface, ShmBuffer)> {
        let pointer = self.state.wl_pointer.clone()?;
        let serial = self.state.last_enter_serial?;
        let shm = self.state.wl_shm.clone().expect("shm not bound");

        let buffer = ShmBuffer::new(&shm, &self.qh, width, height);
        let surface = self.create_surface();
        surface.attach(Some(buffer.buffer()), 0, 0);
        surface.damage(0, 0, width as i32, height as i32);
        surface.commit();

        pointer.set_cursor(serial, Some(&surface), 0, 0);
        Some((surface, buffer))
    }

    /// Report where this client's text cursor is, as an application with a
    /// focused text field does.
    ///
    /// The rectangle is in the client's own surface coordinates. Enables the
    /// text input on first use, since a compositor discards requests from one
    /// that was never enabled. Returns whether the compositor offers
    /// `zwp_text_input_manager_v3` at all.
    pub fn set_text_cursor(&mut self, x: i32, y: i32, width: i32, height: i32) -> bool {
        let (Some(manager), Some(seat)) = (
            self.state.text_input_manager.clone(),
            self.state.wl_seat.clone(),
        ) else {
            return false;
        };
        let text_input = self.state.text_input.clone().unwrap_or_else(|| {
            let input = manager.get_text_input(&seat, &self.qh, ());
            input.enable();
            input.commit();
            self.state.text_input = Some(input.clone());
            input
        });
        text_input.set_cursor_rectangle(x, y, width, height);
        text_input.commit();
        let _ = self.roundtrip();
        true
    }

    /// Ask the compositor to draw `shape` as the cursor, the way a client that
    /// binds the cursor-shape protocol does instead of uploading a bitmap.
    ///
    /// Returns `false` when the compositor advertises no cursor-shape global,
    /// or when the pointer has not entered one of this client's surfaces yet —
    /// the enter serial is what authorises the request.
    pub fn set_cursor_shape(&mut self, shape: wp_cursor_shape_device_v1::Shape) -> bool {
        let (Some(manager), Some(pointer), Some(serial)) = (
            self.state.wp_cursor_shape_manager.clone(),
            self.state.wl_pointer.clone(),
            self.state.last_enter_serial,
        ) else {
            return false;
        };

        let device = manager.get_pointer(&pointer, &self.qh, ());
        device.set_shape(serial, shape);
        device.destroy();
        true
    }

    pub fn create_toplevel(
        &mut self,
        title: &str,
        width: u32,
        height: u32,
    ) -> Arc<Mutex<TestToplevel>> {
        self.create_toplevel_inner(title, None, width, height, false, None)
    }

    /// Create a toplevel that is a child of `parent` — a dialog, in
    /// xdg-shell's terms. A compositor floats one rather than tiling it.
    pub fn create_child_toplevel(
        &mut self,
        title: &str,
        parent: &Arc<Mutex<TestToplevel>>,
        width: u32,
        height: u32,
    ) -> Arc<Mutex<TestToplevel>> {
        let parent_toplevel = parent
            .lock()
            .unwrap()
            .toplevel
            .clone()
            .expect("the parent has an xdg_toplevel");
        self.create_toplevel_inner(title, None, width, height, false, Some(&parent_toplevel))
    }

    /// Create a toplevel that also announces an `app_id`, the way a real
    /// application does. The id is set before the first commit, so it is
    /// already there when the compositor maps the window and registers it with
    /// the foreign-toplevel protocols.
    pub fn create_toplevel_with_app_id(
        &mut self,
        title: &str,
        app_id: &str,
        width: u32,
        height: u32,
    ) -> Arc<Mutex<TestToplevel>> {
        self.create_toplevel_inner(title, Some(app_id), width, height, false, None)
    }

    /// Create a toplevel that asks to be maximized before its first commit,
    /// the way a browser restoring a maximized window from its last session
    /// does. The request arrives before the surface has ever been mapped.
    pub fn create_maximized_toplevel(
        &mut self,
        title: &str,
        width: u32,
        height: u32,
    ) -> Arc<Mutex<TestToplevel>> {
        self.create_toplevel_inner(title, None, width, height, true, None)
    }

    fn create_toplevel_inner(
        &mut self,
        title: &str,
        app_id: Option<&str>,
        width: u32,
        height: u32,
        maximized: bool,
        parent: Option<&xdg_toplevel::XdgToplevel>,
    ) -> Arc<Mutex<TestToplevel>> {
        let surface = self.create_surface();

        let xdg_wm_base = self
            .state
            .xdg_wm_base
            .as_ref()
            .expect("xdg_wm_base not bound");

        let toplevel_state = Arc::new(Mutex::new(TestToplevel {
            configured: false,
            width: width as i32,
            height: height as i32,
            maximized: false,
            activated: false,
            closed: false,
            title: title.to_string(),
            surface: surface.clone(),
            buffer: None,
            xdg_surface: None,
            toplevel: None,
        }));

        let xdg_surface = xdg_wm_base.get_xdg_surface(&surface, &self.qh, toplevel_state.clone());
        toplevel_state.lock().unwrap().xdg_surface = Some(xdg_surface.clone());
        let toplevel = xdg_surface.get_toplevel(&self.qh, toplevel_state.clone());
        toplevel_state.lock().unwrap().toplevel = Some(toplevel.clone());
        toplevel.set_title(title.to_string());
        // Before the first commit, so the window is already a dialog when the
        // compositor maps it and decides where it goes.
        if let Some(parent) = parent {
            toplevel.set_parent(Some(parent));
        }
        if let Some(app_id) = app_id {
            toplevel.set_app_id(app_id.to_string());
        }
        if maximized {
            toplevel.set_maximized();
        }

        // Commit to trigger the initial configure
        surface.commit();

        // Attach a minimal SHM buffer
        let buffer = ShmBuffer::new(
            self.state.wl_shm.as_ref().expect("wl_shm not bound"),
            &self.qh,
            width,
            height,
        );
        surface.attach(Some(buffer.buffer()), 0, 0);
        toplevel_state.lock().unwrap().buffer = Some(buffer.buffer().clone());

        // Roundtrip to receive configure
        let _ = self.roundtrip();

        // Commit the buffer after configure
        surface.commit();

        toplevel_state
    }

    /// Hang a subsurface with a `width`x`height` SHM buffer off `parent`, at
    /// `x`/`y` in the parent's surface-local coordinates — which may lie
    /// outside the parent, the way Files' Peek panel does.
    ///
    /// Commits the parent too, since that is what applies a subsurface's
    /// position and first buffer. Returns the objects for the caller to keep
    /// alive.
    pub fn create_subsurface(
        &mut self,
        parent: &wl_surface::WlSurface,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    ) -> (
        wl_surface::WlSurface,
        wl_subsurface::WlSubsurface,
        ShmBuffer,
    ) {
        let subcompositor = self
            .state
            .wl_subcompositor
            .clone()
            .expect("wl_subcompositor not bound");
        let shm = self.state.wl_shm.clone().expect("wl_shm not bound");

        let surface = self.create_surface();
        let subsurface = subcompositor.get_subsurface(&surface, parent, &self.qh, ());
        subsurface.set_position(x, y);

        let buffer = ShmBuffer::new(&shm, &self.qh, width, height);
        surface.attach(Some(buffer.buffer()), 0, 0);
        surface.damage(0, 0, width as i32, height as i32);
        surface.commit();
        parent.commit();
        let _ = self.roundtrip();

        (surface, subsurface, buffer)
    }

    /// A subsurface of `parent` that never gets a buffer, so it never shows.
    /// Terminals and video players keep such surfaces around for overlays.
    pub fn create_unmapped_subsurface(
        &mut self,
        parent: &wl_surface::WlSurface,
    ) -> (wl_surface::WlSurface, wl_subsurface::WlSubsurface) {
        let subcompositor = self
            .state
            .wl_subcompositor
            .clone()
            .expect("wl_subcompositor not bound");
        let surface = self.create_surface();
        let subsurface = subcompositor.get_subsurface(&surface, parent, &self.qh, ());
        parent.commit();
        let _ = self.roundtrip();
        (surface, subsurface)
    }

    /// Bring up a layer-shell surface — a panel, the way otto-bar does — with
    /// a `width`x`height` SHM buffer, anchored to the top-left of the output
    /// the compositor picks for it.
    ///
    /// Returns once the surface is mapped: configured, acked and committed
    /// with a buffer.
    pub fn create_layer_surface(
        &mut self,
        namespace: &str,
        layer: Layer,
        width: u32,
        height: u32,
        interactivity: KeyboardInteractivity,
    ) -> Arc<Mutex<TestLayerSurface>> {
        let shell = self
            .state
            .zwlr_layer_shell
            .clone()
            .expect("zwlr_layer_shell_v1 not bound");
        let surface = self.create_surface();
        let layer_surface =
            shell.get_layer_surface(&surface, None, layer, namespace.to_string(), &self.qh, ());
        layer_surface.set_size(width, height);
        layer_surface
            .set_anchor(zwlr_layer_surface_v1::Anchor::Top | zwlr_layer_surface_v1::Anchor::Left);
        layer_surface.set_exclusive_zone(0);
        layer_surface.set_keyboard_interactivity(interactivity);

        let state = Arc::new(Mutex::new(TestLayerSurface {
            configured: false,
            width: width as i32,
            height: height as i32,
            closed: false,
            surface: surface.clone(),
            layer_surface: layer_surface.clone(),
            buffer: None,
        }));
        self.state.layer_surfaces.push(state.clone());

        // Commit to trigger the initial configure, ack it on the roundtrip,
        // then attach a buffer and commit again to map the surface.
        surface.commit();
        let _ = self.roundtrip();

        let buffer = ShmBuffer::new(
            self.state.wl_shm.as_ref().expect("wl_shm not bound"),
            &self.qh,
            width,
            height,
        );
        surface.attach(Some(buffer.buffer()), 0, 0);
        state.lock().unwrap().buffer = Some(buffer.buffer().clone());
        surface.commit();
        let _ = self.roundtrip();

        state
    }

    /// Create an XDG popup anchored to `parent`, the way a client puts up a
    /// tooltip or a context menu, and attach a minimal SHM buffer.
    ///
    /// `x`/`y` are the anchor rect's origin in the parent's surface-local
    /// coordinates.
    pub fn create_popup(
        &mut self,
        parent: &Arc<Mutex<TestToplevel>>,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    ) -> Arc<Mutex<TestPopup>> {
        self.create_popup_inner(PopupParent::Toplevel(parent), x, y, width, height, 0, None)
    }

    /// Create an XDG popup on a layer surface (`zwlr_layer_surface_v1.get_popup`),
    /// the way a panel opens one of its menus, and attach a minimal SHM buffer.
    pub fn create_layer_popup(
        &mut self,
        parent: &Arc<Mutex<TestLayerSurface>>,
        width: u32,
        height: u32,
    ) -> Arc<Mutex<TestPopup>> {
        self.create_popup_inner(PopupParent::Layer(parent), 10, 10, width, height, 0, None)
    }

    /// Create a popup that asks for an explicit grab (`xdg_popup.grab`) with
    /// `serial` before it is mapped, the way a menu opened by a click does.
    /// The compositor may refuse and send `popup_done` (`TestPopup::done`).
    pub fn create_grabbing_popup(
        &mut self,
        parent: &Arc<Mutex<TestToplevel>>,
        width: u32,
        height: u32,
        serial: u32,
    ) -> Arc<Mutex<TestPopup>> {
        self.create_popup_inner(
            PopupParent::Toplevel(parent),
            10,
            10,
            width,
            height,
            0,
            Some(serial),
        )
    }

    /// Create a popup that pads its buffer with a drop shadow, the way a GTK
    /// menu does: the surface is `width` x `height`, and `shadow` points of it
    /// on every side are shadow, so the menu itself is the window geometry
    /// inset by `shadow`. The anchor is measured against that geometry, not
    /// against the buffer.
    pub fn create_popup_with_shadow(
        &mut self,
        parent: &Arc<Mutex<TestToplevel>>,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        shadow: i32,
    ) -> Arc<Mutex<TestPopup>> {
        self.create_popup_inner(
            PopupParent::Toplevel(parent),
            x,
            y,
            width,
            height,
            shadow,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn create_popup_inner(
        &mut self,
        parent: PopupParent<'_>,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        shadow: i32,
        grab: Option<u32>,
    ) -> Arc<Mutex<TestPopup>> {
        let surface = self.create_surface();
        let xdg_wm_base = self
            .state
            .xdg_wm_base
            .as_ref()
            .expect("xdg_wm_base not bound");

        let positioner = xdg_wm_base.create_positioner(&self.qh, ());
        // The client asks for the size of what it draws — the menu, not the
        // shadow padding around it.
        positioner.set_size(width as i32 - 2 * shadow, height as i32 - 2 * shadow);
        positioner.set_anchor_rect(x, y, 1, 1);
        positioner.set_anchor(xdg_positioner::Anchor::BottomLeft);
        positioner.set_gravity(xdg_positioner::Gravity::BottomRight);

        let popup_state = Arc::new(Mutex::new(TestPopup {
            configured: false,
            width: width as i32,
            height: height as i32,
            done: false,
            surface: surface.clone(),
            buffer: None,
        }));

        let xdg_surface = xdg_wm_base.get_xdg_surface(&surface, &self.qh, popup_state.clone());
        let popup = match parent {
            PopupParent::Toplevel(toplevel) => {
                let parent_xdg = toplevel
                    .lock()
                    .unwrap()
                    .xdg_surface
                    .clone()
                    .expect("parent toplevel has no xdg_surface");
                xdg_surface.get_popup(
                    Some(&parent_xdg),
                    &positioner,
                    &self.qh,
                    popup_state.clone(),
                )
            }
            PopupParent::Layer(layer) => {
                let popup = xdg_surface.get_popup(None, &positioner, &self.qh, popup_state.clone());
                layer.lock().unwrap().layer_surface.get_popup(&popup);
                popup
            }
        };
        positioner.destroy();
        if let Some(serial) = grab {
            popup.grab(
                self.state.wl_seat.as_ref().expect("wl_seat not bound"),
                serial,
            );
        }
        if shadow > 0 {
            xdg_surface.set_window_geometry(
                shadow,
                shadow,
                width as i32 - 2 * shadow,
                height as i32 - 2 * shadow,
            );
        }

        // Commit to trigger the initial configure, then attach and commit.
        surface.commit();
        let buffer = ShmBuffer::new(
            self.state.wl_shm.as_ref().expect("wl_shm not bound"),
            &self.qh,
            width,
            height,
        );
        surface.attach(Some(buffer.buffer()), 0, 0);
        popup_state.lock().unwrap().buffer = Some(buffer.buffer().clone());
        let _ = self.roundtrip();
        surface.commit();

        popup_state
    }
}

/// The surface a test popup hangs off.
enum PopupParent<'a> {
    Toplevel(&'a Arc<Mutex<TestToplevel>>),
    Layer(&'a Arc<Mutex<TestLayerSurface>>),
}

/// Tracks the state of a test layer-shell surface.
#[derive(Debug)]
pub struct TestLayerSurface {
    pub configured: bool,
    pub width: i32,
    pub height: i32,
    /// The compositor closed the surface.
    pub closed: bool,
    pub surface: wl_surface::WlSurface,
    pub layer_surface: zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
    pub buffer: Option<wl_buffer::WlBuffer>,
}

impl TestLayerSurface {
    /// Ask for a different keyboard interactivity and commit, the way a panel
    /// takes the keyboard while a menu is open and releases it afterwards.
    pub fn set_keyboard_interactivity(&self, interactivity: KeyboardInteractivity) {
        self.layer_surface.set_keyboard_interactivity(interactivity);
        self.commit_frame();
    }

    /// Stretch across the top edge and reserve `height` of it, the way a
    /// menu bar does, then commit.
    pub fn reserve_top(&self, height: i32) {
        self.layer_surface.set_anchor(
            zwlr_layer_surface_v1::Anchor::Top
                | zwlr_layer_surface_v1::Anchor::Left
                | zwlr_layer_surface_v1::Anchor::Right,
        );
        self.layer_surface.set_exclusive_zone(height);
        self.commit_frame();
    }

    /// Re-attach the buffer, damage the whole surface and commit.
    pub fn commit_frame(&self) {
        self.surface.attach(self.buffer.as_ref(), 0, 0);
        self.surface.damage(0, 0, self.width, self.height);
        self.surface.commit();
    }
}

/// Tracks the state of a test XDG popup.
#[derive(Debug)]
pub struct TestPopup {
    pub configured: bool,
    pub width: i32,
    pub height: i32,
    /// The compositor dismissed the popup.
    pub done: bool,
    pub surface: wl_surface::WlSurface,
    pub buffer: Option<wl_buffer::WlBuffer>,
}

impl TestPopup {
    /// Re-attach the buffer, damage the whole surface and commit — a popup
    /// redrawing its own content.
    pub fn commit_frame(&self) {
        self.surface.attach(self.buffer.as_ref(), 0, 0);
        self.surface.damage(0, 0, self.width, self.height);
        self.surface.commit();
    }
}

/// Tracks the state of a test XDG toplevel.
#[derive(Debug)]
pub struct TestToplevel {
    pub configured: bool,
    /// Size the compositor last configured, which is not the size of the
    /// attached buffer: this client never resizes itself.
    pub width: i32,
    pub height: i32,
    /// Whether the last configure carried the `maximized` state.
    pub maximized: bool,
    /// Whether the last configure carried the `activated` state.
    pub activated: bool,
    pub closed: bool,
    pub title: String,
    /// The toplevel's wl_surface, so tests can push further commits.
    pub surface: wl_surface::WlSurface,
    /// The buffer attached at map time, so tests can re-attach it.
    pub buffer: Option<wl_buffer::WlBuffer>,
    /// The toplevel's xdg_surface, so tests can hang popups off it.
    pub xdg_surface: Option<xdg_surface::XdgSurface>,
    /// The `xdg_toplevel` itself, so a test can make another window its
    /// child — a dialog, which a tiling workspace floats rather than tiles.
    pub toplevel: Option<xdg_toplevel::XdgToplevel>,
}

impl TestToplevel {
    /// Re-attach the buffer, damage the whole surface and commit,
    /// simulating a client redraw.
    pub fn commit_frame(&self) {
        self.surface.attach(self.buffer.as_ref(), 0, 0);
        self.surface.damage(0, 0, self.width, self.height);
        self.surface.commit();
    }
}

/// A minimal SHM buffer backed by a memfd.
pub struct ShmBuffer {
    _pool: wl_shm_pool::WlShmPool,
    buffer: wl_buffer::WlBuffer,
}

impl ShmBuffer {
    pub fn new(
        shm: &wl_shm::WlShm,
        qh: &QueueHandle<TestClientState>,
        width: u32,
        height: u32,
    ) -> Self {
        let stride = width * 4;
        let size = (stride * height) as usize;

        // Create a memfd for the SHM pool
        let fd = rustix::fs::memfd_create(c"otto-test-shm", rustix::fs::MemfdFlags::CLOEXEC)
            .expect("memfd_create failed");

        rustix::io::retry_on_intr(|| rustix::fs::ftruncate(&fd, size as u64))
            .expect("ftruncate failed");

        let pool = shm.create_pool(fd.as_fd(), size as i32, qh, ());
        let buffer = pool.create_buffer(
            0,
            width as i32,
            height as i32,
            stride as i32,
            wl_shm::Format::Argb8888,
            qh,
            (),
        );

        Self {
            _pool: pool,
            buffer,
        }
    }

    pub fn buffer(&self) -> &wl_buffer::WlBuffer {
        &self.buffer
    }
}

// --- Wayland dispatch implementations ---

impl Dispatch<wl_registry::WlRegistry, ()> for TestClientState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _data: &(),
        _conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "wl_compositor" => {
                    state.wl_compositor = Some(registry.bind(name, version.min(6), qh, ()));
                }
                "wl_subcompositor" => {
                    state.wl_subcompositor = Some(registry.bind(name, version.min(1), qh, ()));
                }
                "zwlr_layer_shell_v1" => {
                    state.zwlr_layer_shell = Some(registry.bind(name, version.min(4), qh, ()));
                }
                "wl_shm" => {
                    state.wl_shm = Some(registry.bind(name, version.min(1), qh, ()));
                }
                "wl_seat" => {
                    state.wl_seat = Some(registry.bind(name, version.min(9), qh, ()));
                }
                "xdg_wm_base" => {
                    state.xdg_wm_base = Some(registry.bind(name, version.min(6), qh, ()));
                }
                "wl_data_device_manager" => {
                    state.wl_data_device_manager =
                        Some(registry.bind(name, version.min(3), qh, ()));
                }
                "otto_surface_style_manager_v1" => {
                    state.otto_surface_style_manager =
                        Some(registry.bind(name, version.min(2), qh, ()));
                }
                "ext_background_effect_manager_v1" => {
                    state.ext_background_effect_manager =
                        Some(registry.bind(name, version.min(1), qh, ()));
                }
                "wp_cursor_shape_manager_v1" => {
                    state.wp_cursor_shape_manager =
                        Some(registry.bind(name, version.min(1), qh, ()));
                }
                "zwp_text_input_manager_v3" => {
                    state.text_input_manager = Some(registry.bind(name, version.min(1), qh, ()));
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<zwp_text_input_manager_v3::ZwpTextInputManagerV3, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &zwp_text_input_manager_v3::ZwpTextInputManagerV3,
        _event: zwp_text_input_manager_v3::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<zwp_text_input_v3::ZwpTextInputV3, ()> for TestClientState {
    fn event(
        state: &mut Self,
        _proxy: &zwp_text_input_v3::ZwpTextInputV3,
        event: zwp_text_input_v3::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            zwp_text_input_v3::Event::Enter { .. } => state.text_input_entered = true,
            zwp_text_input_v3::Event::Leave { .. } => state.text_input_entered = false,
            zwp_text_input_v3::Event::Done { serial } => state.text_input_done_serials.push(serial),
            _ => {}
        }
    }
}

impl Dispatch<wp_cursor_shape_manager_v1::WpCursorShapeManagerV1, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
        _event: wp_cursor_shape_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wp_cursor_shape_device_v1::WpCursorShapeDeviceV1, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wp_cursor_shape_device_v1::WpCursorShapeDeviceV1,
        _event: wp_cursor_shape_device_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

// No-op dispatchers for bound globals
impl Dispatch<wl_compositor::WlCompositor, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_compositor::WlCompositor,
        _event: wl_compositor::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm::WlShm, ()> for TestClientState {
    fn event(
        state: &mut Self,
        _proxy: &wl_shm::WlShm,
        event: wl_shm::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let wl_shm::Event::Format {
            format: wayland_client::WEnum::Value(fmt),
        } = event
        {
            state.shm_formats.push(fmt);
        }
    }
}

impl Dispatch<wl_shm_pool::WlShmPool, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_shm_pool::WlShmPool,
        _event: wl_shm_pool::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_buffer::WlBuffer, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_buffer::WlBuffer,
        _event: wl_buffer::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for TestClientState {
    fn event(
        state: &mut Self,
        seat: &wl_seat::WlSeat,
        event: wl_seat::Event,
        _data: &(),
        _conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        // Take the keyboard as soon as the seat announces one, so tests can
        // observe what actually reaches the application.
        if let wl_seat::Event::Capabilities {
            capabilities: wayland_client::WEnum::Value(caps),
        } = event
        {
            if caps.contains(wl_seat::Capability::Keyboard) && state.wl_keyboard.is_none() {
                state.wl_keyboard = Some(seat.get_keyboard(qh, ()));
            }
            if caps.contains(wl_seat::Capability::Pointer) && state.wl_pointer.is_none() {
                state.wl_pointer = Some(seat.get_pointer(qh, ()));
            }
        }
    }
}

impl Dispatch<wl_keyboard::WlKeyboard, ()> for TestClientState {
    fn event(
        state: &mut Self,
        _proxy: &wl_keyboard::WlKeyboard,
        event: wl_keyboard::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            wl_keyboard::Event::Enter { .. } => state.keyboard_focused = true,
            wl_keyboard::Event::Leave { .. } => state.keyboard_focused = false,
            wl_keyboard::Event::Key { key, state: s, .. } => {
                let pressed = matches!(
                    s,
                    wayland_client::WEnum::Value(wl_keyboard::KeyState::Pressed)
                );
                state.keys.push((key, pressed));
            }
            wl_keyboard::Event::Keymap { fd, size, .. } => {
                // The keymap arrives as a file descriptor; read it out into
                // text so a test can compile it and decode the keys. At an
                // explicit offset: the compositor hands out the same file
                // every time, and a plain read would carry on from wherever
                // the last one stopped — at the end, so nothing.
                use std::os::unix::fs::FileExt;
                let file = std::fs::File::from(fd);
                let mut text = vec![0u8; size as usize];
                if file.read_exact_at(&mut text, 0).is_ok() {
                    // NUL-terminated, as wl_keyboard keymaps are.
                    let end = text.iter().position(|b| *b == 0).unwrap_or(text.len());
                    text.truncate(end);
                    state
                        .keymaps
                        .push(String::from_utf8_lossy(&text).into_owned());
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for TestClientState {
    fn event(
        state: &mut Self,
        _proxy: &wl_pointer::WlPointer,
        event: wl_pointer::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // Serials are the point: a press serial authorises a drag, an enter
        // serial authorises naming a cursor shape.
        match event {
            wl_pointer::Event::Button {
                serial,
                state: wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed),
                ..
            } => state.last_button_serial = Some(serial),
            wl_pointer::Event::Enter { serial, .. } => state.last_enter_serial = Some(serial),
            _ => {}
        }
    }
}

impl Dispatch<wl_data_device_manager::WlDataDeviceManager, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_data_device_manager::WlDataDeviceManager,
        _event: wl_data_device_manager::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_data_device::WlDataDevice, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_data_device::WlDataDevice,
        event: wl_data_device::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // A drag this client is the source of still gets its own offers back
        // when it passes over its own surfaces; nothing here needs them.
        if let wl_data_device::Event::DataOffer { id } = event {
            id.destroy();
        }
    }
}

impl Dispatch<wl_data_offer::WlDataOffer, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_data_offer::WlDataOffer,
        _event: wl_data_offer::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_data_source::WlDataSource, ()> for TestClientState {
    fn event(
        state: &mut Self,
        _proxy: &wl_data_source::WlDataSource,
        event: wl_data_source::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if matches!(event, wl_data_source::Event::Cancelled) {
            state.drag_cancelled = true;
        }
    }
}

impl Dispatch<wl_surface::WlSurface, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_surface::WlSurface,
        _event: wl_surface::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_subcompositor::WlSubcompositor, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_subcompositor::WlSubcompositor,
        _event: wl_subcompositor::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_subsurface::WlSubsurface, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_subsurface::WlSubsurface,
        _event: wl_subsurface::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<zwlr_layer_shell_v1::ZwlrLayerShellV1, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &zwlr_layer_shell_v1::ZwlrLayerShellV1,
        _event: zwlr_layer_shell_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, ()> for TestClientState {
    fn event(
        state: &mut Self,
        proxy: &zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        let Some(entry) = state
            .layer_surfaces
            .iter()
            .find(|s| s.lock().unwrap().layer_surface == *proxy)
            .cloned()
        else {
            return;
        };
        match event {
            zwlr_layer_surface_v1::Event::Configure {
                serial,
                width,
                height,
            } => {
                proxy.ack_configure(serial);
                let mut entry = entry.lock().unwrap();
                entry.configured = true;
                if width > 0 {
                    entry.width = width as i32;
                }
                if height > 0 {
                    entry.height = height as i32;
                }
            }
            zwlr_layer_surface_v1::Event::Closed => {
                entry.lock().unwrap().closed = true;
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_callback::WlCallback, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_callback::WlCallback,
        _event: wl_callback::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        wm_base: &xdg_wm_base::XdgWmBase,
        event: xdg_wm_base::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            wm_base.pong(serial);
        }
    }
}

impl Dispatch<otto_surface_style_manager_v1::OttoSurfaceStyleManagerV1, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &otto_surface_style_manager_v1::OttoSurfaceStyleManagerV1,
        _event: otto_surface_style_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<otto_surface_style_v1::OttoSurfaceStyleV1, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &otto_surface_style_v1::OttoSurfaceStyleV1,
        _event: otto_surface_style_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<otto_style_transaction_v1::OttoStyleTransactionV1, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &otto_style_transaction_v1::OttoStyleTransactionV1,
        _event: otto_style_transaction_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<otto_timing_function_v1::OttoTimingFunctionV1, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &otto_timing_function_v1::OttoTimingFunctionV1,
        _event: otto_timing_function_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_region::WlRegion, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_region::WlRegion,
        _event: wl_region::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ext_background_effect_manager_v1::ExtBackgroundEffectManagerV1, ()>
    for TestClientState
{
    fn event(
        state: &mut Self,
        _proxy: &ext_background_effect_manager_v1::ExtBackgroundEffectManagerV1,
        event: ext_background_effect_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let ext_background_effect_manager_v1::Event::Capabilities { flags } = event {
            state.background_effect_capabilities = Some(u32::from(flags));
        }
    }
}

impl Dispatch<ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1, ()>
    for TestClientState
{
    fn event(
        _state: &mut Self,
        _proxy: &ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1,
        _event: ext_background_effect_surface_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<xdg_surface::XdgSurface, Arc<Mutex<TestToplevel>>> for TestClientState {
    fn event(
        _state: &mut Self,
        xdg_surface: &xdg_surface::XdgSurface,
        event: xdg_surface::Event,
        data: &Arc<Mutex<TestToplevel>>,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            xdg_surface.ack_configure(serial);
            data.lock().unwrap().configured = true;
        }
    }
}

impl Dispatch<xdg_toplevel::XdgToplevel, Arc<Mutex<TestToplevel>>> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &xdg_toplevel::XdgToplevel,
        event: xdg_toplevel::Event,
        data: &Arc<Mutex<TestToplevel>>,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            xdg_toplevel::Event::Configure {
                width,
                height,
                states,
            } => {
                let mut tl = data.lock().unwrap();
                if width > 0 && height > 0 {
                    tl.width = width;
                    tl.height = height;
                }
                // States arrive as a flat array of little-endian u32 enum values.
                let has = |state: xdg_toplevel::State| {
                    states
                        .chunks_exact(4)
                        .map(|c| u32::from_ne_bytes([c[0], c[1], c[2], c[3]]))
                        .any(|s| s == u32::from(state))
                };
                tl.maximized = has(xdg_toplevel::State::Maximized);
                tl.activated = has(xdg_toplevel::State::Activated);
            }
            xdg_toplevel::Event::Close => {
                data.lock().unwrap().closed = true;
            }
            _ => {}
        }
    }
}

impl Dispatch<xdg_positioner::XdgPositioner, ()> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &xdg_positioner::XdgPositioner,
        _event: xdg_positioner::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<xdg_surface::XdgSurface, Arc<Mutex<TestPopup>>> for TestClientState {
    fn event(
        _state: &mut Self,
        xdg_surface: &xdg_surface::XdgSurface,
        event: xdg_surface::Event,
        data: &Arc<Mutex<TestPopup>>,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            xdg_surface.ack_configure(serial);
            data.lock().unwrap().configured = true;
        }
    }
}

impl Dispatch<xdg_popup::XdgPopup, Arc<Mutex<TestPopup>>> for TestClientState {
    fn event(
        _state: &mut Self,
        _proxy: &xdg_popup::XdgPopup,
        event: xdg_popup::Event,
        data: &Arc<Mutex<TestPopup>>,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            xdg_popup::Event::Configure { width, height, .. } => {
                let mut p = data.lock().unwrap();
                if width > 0 && height > 0 {
                    p.width = width;
                    p.height = height;
                }
            }
            xdg_popup::Event::PopupDone => {
                data.lock().unwrap().done = true;
            }
            _ => {}
        }
    }
}

/// Wait for `fd` to become readable, or for `timeout` to elapse.
///
/// Returns whether it became readable. `EINTR` is retried against the original
/// deadline so a signal cannot shorten the wait.
fn poll_readable(fd: std::os::unix::io::RawFd, timeout: Duration) -> std::io::Result<bool> {
    let deadline = Instant::now() + timeout;
    loop {
        let remaining = match deadline.checked_duration_since(Instant::now()) {
            Some(remaining) => remaining,
            None => return Ok(false),
        };
        let mut pollfd = libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: a single valid pollfd, and libc::poll only writes revents.
        let ret = unsafe {
            libc::poll(
                &mut pollfd,
                1,
                remaining.as_millis().min(i32::MAX as u128) as i32,
            )
        };
        match ret {
            -1 => {
                let err = std::io::Error::last_os_error();
                if err.kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(err);
            }
            0 => return Ok(false),
            _ => return Ok(true),
        }
    }
}
