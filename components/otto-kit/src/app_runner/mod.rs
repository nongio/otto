//! AppRunner - High-level application framework
//!
//! Hides all Wayland boilerplate and provides a simple trait-based API
//! for creating window-based applications.

pub mod context;
mod handlers;
mod key_repeat;
mod output_scale;
pub(crate) mod surface_scale;
mod wheel_steps;

pub use context::{AppContext, CursorImage, TimeoutId};
pub use smithay_client_toolkit::seat::keyboard::Modifiers;

use crate::protocols::{
    org_kde_kwin_appmenu, org_kde_kwin_appmenu_manager, otto_dock_item_v1, otto_dock_manager_v1,
    otto_style_transaction_v1, otto_surface_style_manager_v1, otto_surface_style_v1,
    otto_text_cursor_manager_v1, otto_text_cursor_v1, otto_timing_function_v1,
};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        keyboard::{KeyEvent, KeyboardHandler, Keysym},
        pointer::{PointerEvent, PointerHandler},
        Capability, SeatHandler, SeatState,
    },
    shell::xdg::{
        popup::{Popup, PopupConfigure, PopupHandler},
        window::{Window as StkWindow, WindowConfigure, WindowHandler},
        XdgShell,
    },
    shm::{Shm, ShmHandler},
};
use wayland_client::{
    globals::registry_queue_init,
    protocol::{wl_keyboard, wl_output, wl_pointer, wl_seat, wl_surface},
    Connection, Dispatch, QueueHandle,
};
use wayland_protocols::ext::session_lock::v1::client::{
    ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    ext_session_lock_surface_v1::{self, ExtSessionLockSurfaceV1},
    ext_session_lock_v1::{self, ExtSessionLockV1},
};
use wayland_protocols::wp::pointer_gestures::zv1::client::{
    zwp_pointer_gesture_hold_v1::{self, ZwpPointerGestureHoldV1},
    zwp_pointer_gesture_pinch_v1::{self, ZwpPointerGesturePinchV1},
    zwp_pointer_gestures_v1::ZwpPointerGesturesV1,
};
use wayland_protocols::xdg::activation::v1::client::{
    xdg_activation_token_v1::{self, XdgActivationTokenV1},
    xdg_activation_v1::XdgActivationV1,
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::ZwlrLayerShellV1, zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
};

// Re-export context items
use context::AppContextData;

/// The App trait - implement this to create a runnable application
///
/// This trait defines the lifecycle of your application:
/// - `on_app_ready()`: Called once when the app launches
/// - `on_configure()`: Called when a window configure event occurs
/// - `on_close()`: Called when the user tries to close the app
pub trait App {
    fn on_start(&mut self) {
        // Default implementation does nothing - override if you want a startup callback
    }
    /// Called when the app is ready to run
    /// This is where you create your window and setup your UI
    fn on_app_ready(&mut self, ctx: &AppContext) -> Result<(), Box<dyn std::error::Error>>;

    /// Called when a window configure event occurs
    /// Override this to handle window configuration
    fn on_configure(&mut self, _ctx: &AppContext, _configure: WindowConfigure, _serial: u32) {
        // Default: do nothing
    }

    /// Called when a layer shell surface configure event occurs
    /// Override this to handle layer surface configuration
    fn on_configure_layer(&mut self, _ctx: &AppContext, _width: i32, _height: i32, _serial: u32) {
        // Default: do nothing
    }

    /// Called when the compositor configures an `ext-session-lock-v1` surface.
    /// The surface itself acks the configure and resizes its canvas; this is
    /// only the app's chance to lay content out and paint.
    fn on_configure_lock_surface(
        &mut self,
        _ctx: &AppContext,
        _lock_surface: &wayland_protocols::ext::session_lock::v1::client::ext_session_lock_surface_v1::ExtSessionLockSurfaceV1,
        _width: i32,
        _height: i32,
        _serial: u32,
    ) {
        // Default: do nothing
    }

    /// The session is locked: nothing of it is visible on any output. Until
    /// this arrives a locker's surfaces may be drawn but the desktop behind
    /// them has not necessarily left the screen.
    fn on_session_locked(&mut self, _ctx: &AppContext) {
        // Default: do nothing
    }

    /// The lock request was refused, or the lock has ended. The session was
    /// never hidden, and the lock object must not be used again.
    fn on_session_lock_finished(&mut self, _ctx: &AppContext) {
        // Default: do nothing
    }

    /// Called when the user requests to close the app
    /// Return `true` to allow closing, `false` to prevent it
    fn on_close(&mut self) -> bool {
        true
    }

    /// Describes a surface for assistive technologies — a screen reader reads
    /// what this returns, and nothing else.
    ///
    /// Only asked for surfaces passed to `AppContext::enable_accessibility`,
    /// and only while an assistive technology is attached, so an application
    /// pays nothing for implementing it in a session with none. Build the tree
    /// from the same state the paint uses, so the two cannot disagree; the
    /// focused control is filled in from the surface's focus ring, and does not
    /// have to be set here.
    ///
    /// Returning `None` means "nothing to expose right now" — a window that is
    /// still loading, say. See [`crate::accessibility`].
    fn accessibility(
        &mut self,
        _ctx: &AppContext,
        _surface: &wayland_client::backend::ObjectId,
    ) -> Option<crate::accessibility::A11yTree> {
        None
    }

    /// An assistive technology asked for something: a control clicked, a value
    /// set, a focus moved. Act on it as though the user had done it by hand.
    fn on_accessibility_action(
        &mut self,
        _ctx: &AppContext,
        _surface: &wayland_client::backend::ObjectId,
        _request: &crate::accessibility::ActionRequest,
    ) {
        // Default: do nothing
    }

    /// Called when a keyboard event occurs
    /// Override this to handle keyboard input
    /// `serial` is the input serial from the Wayland compositor - save this to use for popup grabs!
    fn on_keyboard_event(
        &mut self,
        _ctx: &AppContext,
        _key: u32,
        _state: wl_keyboard::KeyState,
        _serial: u32,
    ) {
        // Default: do nothing
    }

    /// Called for the same events as [`App::on_keyboard_event`], but with the
    /// full `KeyEvent` — including `keysym` and the `utf8` text produced by the
    /// active keymap. Implement this instead when you need text entry rather
    /// than raw evdev codes.
    fn on_key_event(
        &mut self,
        _ctx: &AppContext,
        _event: &KeyEvent,
        _state: wl_keyboard::KeyState,
        _serial: u32,
    ) {
        // Default: do nothing
    }

    /// The modifier state changed. Sent by the compositor before the key
    /// event that the change belongs to, and again on focus, so an app that
    /// needs to know whether Ctrl is down should read it from here rather
    /// than tracking `Control_L`/`Control_R` presses — those miss a modifier
    /// held before the surface took focus, and any chord the compositor
    /// swallowed.
    fn on_modifiers(&mut self, _ctx: &AppContext, _modifiers: Modifiers) {
        // Default: do nothing
    }

    /// Called when keyboard focus is lost from a surface
    /// Override this to handle focus loss (e.g., close menus)
    fn on_keyboard_leave(&mut self, _ctx: &AppContext, _surface: &wl_surface::WlSurface) {
        // Default: do nothing
    }

    /// The theme changed underfoot: the user picked a different accent, colour
    /// scheme or icon theme and the portal said so.
    ///
    /// An app that paints from `AppContext::current_theme()` has to repaint the
    /// surfaces it caches — for a window that draws its own chrome, that means
    /// asking for a frame, which nothing else will do while the app is idle.
    fn on_theme_changed(&mut self, _ctx: &AppContext) {
        // Default: do nothing
    }

    /// The scale `surface` is drawn at moved: it went to an output of another
    /// scale, or its output's scale was changed. `scale` is the new one, as
    /// [`AppContext::surface_scale`] now reports it.
    ///
    /// The surface itself needs nothing: its next draw resizes the buffer to
    /// the new scale and repaints its layer tree, so every icon rasterised in
    /// it is rasterised again. What the app has to do is *make* that draw —
    /// nothing else will while it is idle — re-raster anything it cached
    /// itself at the old scale, and re-send geometry it gave the compositor in
    /// physical pixels.
    ///
    /// That is the work a theme change already asks for, so by default this
    /// is handled as one: an app that repaints on [`App::on_theme_changed`]
    /// follows a scale change without doing anything more.
    fn on_scale_changed(
        &mut self,
        ctx: &AppContext,
        _surface: &wl_surface::WlSurface,
        _scale: f64,
    ) {
        self.on_theme_changed(ctx);
    }

    /// Fingers came to rest on the touchpad without scrolling
    /// (`zwp_pointer_gesture_hold_v1`).
    ///
    /// This is how a user stops a view that is still gliding: laying a hand on
    /// the trackpad sends no motion and no button, so nothing else in the
    /// pointer stream reports it.
    fn on_pointer_hold_begin(&mut self, _ctx: &AppContext, _fingers: u32) {
        // Default: do nothing
    }

    /// The hold ended — the fingers lifted, or the gesture turned into a
    /// scroll or a swipe and was cancelled.
    fn on_pointer_hold_end(&mut self, _ctx: &AppContext, _cancelled: bool) {
        // Default: do nothing
    }

    /// Two fingers came down and the compositor read them as a pinch
    /// (`zwp_pointer_gesture_pinch_v1`).
    ///
    /// Nothing is known about where the pinch is: the protocol reports the
    /// focal point only as a delta from wherever it began, so an app that
    /// wants to zoom about it has to have kept the pointer's last position
    /// itself.
    fn on_pointer_pinch_begin(&mut self, _ctx: &AppContext, _fingers: u32) {
        // Default: do nothing
    }

    /// The pinch moved. `scale` is measured against the gesture's *start*,
    /// not the last update — 1.0 is "back where it began" — and `dx`/`dy` are
    /// how far the focal point has travelled since then, in surface
    /// coordinates. Both are absolute rather than incremental, so a dropped
    /// update costs nothing.
    fn on_pointer_pinch_update(
        &mut self,
        _ctx: &AppContext,
        _dx: f64,
        _dy: f64,
        _scale: f64,
        _rotation: f64,
    ) {
        // Default: do nothing
    }

    /// The pinch ended — the fingers lifted, or the compositor decided the
    /// gesture was something else after all and cancelled it.
    fn on_pointer_pinch_end(&mut self, _ctx: &AppContext, _cancelled: bool) {
        // Default: do nothing
    }

    /// Called when a pointer event occurs
    fn on_pointer_event(&mut self, _ctx: &AppContext, _events: &[PointerEvent]) {
        // Default: do nothing
    }

    /// Called when the compositor requests to show a dock menu at coordinates (x, y)
    fn on_dock_menu_requested(&mut self, _ctx: &AppContext, _x: i32, _y: i32) {
        // Default: do nothing
    }

    /// Called when a drag and drop operation starts anywhere in the session,
    /// from Otto's side canvas (`otto-canvas-v1` version 4).
    ///
    /// `mime_types` is what the drag's data is offered as; empty when the
    /// source has not said, which means unknown rather than nothing. The
    /// canvas opens if the drag rests at the right edge of the screen, so
    /// an app with nothing in it may add a
    /// [`CanvasItemSurface`](crate::surfaces::CanvasItemSurface) now to take
    /// the drop.
    fn on_canvas_drag_started(&mut self, _ctx: &AppContext, _mime_types: &[String]) {
        // Default: do nothing
    }

    /// Called when the drag announced by
    /// [`App::on_canvas_drag_started`] ends, dropped or cancelled. An item
    /// the drop landed on has had it already.
    fn on_canvas_drag_ended(&mut self, _ctx: &AppContext) {
        // Default: do nothing
    }

    /// Called once per event loop iteration, after dispatching Wayland events.
    /// Use for periodic checks (timers, polling state changes) without frame callbacks.
    fn on_update(&mut self, _ctx: &AppContext) {
        // Default: do nothing
    }

    /// Maximum time to sleep between `on_update` calls.
    ///
    /// Return `Some(duration)` to ensure `on_update` fires at least every `duration`
    /// (e.g., for clock ticks). Return `None` to block indefinitely until a Wayland
    /// event or `AppContext::request_wakeup()` wakes the loop.
    fn idle_timeout(&self) -> Option<std::time::Duration> {
        None
    }

    /// File descriptors to watch alongside the Wayland connection.
    ///
    /// `on_update` runs whenever one of these becomes readable, so an app whose
    /// other input is a socket — an IPC connection, a pipe — can wait on it
    /// rather than polling it on a timer.
    fn poll_fds(&self) -> Vec<std::os::fd::RawFd> {
        Vec::new()
    }
}

/// DefaultApp - Wrapper for using App trait objects with AppRunner
///
/// This type allows AppRunner to work without generics by wrapping
/// any App implementation in a concrete type via `Box<dyn App>`.
pub struct DefaultApp {
    inner: Box<dyn App>,
}

impl DefaultApp {
    /// Create a new DefaultApp wrapping any App implementation
    pub fn new<A: App + 'static>(app: A) -> Self {
        Self {
            inner: Box::new(app),
        }
    }
}

// Implement App for DefaultApp by delegating to the inner trait object
impl App for DefaultApp {
    fn on_start(&mut self) {
        self.inner.on_start();
    }
    fn on_app_ready(&mut self, ctx: &AppContext) -> Result<(), Box<dyn std::error::Error>> {
        self.inner.on_app_ready(ctx)
    }

    fn on_configure(&mut self, ctx: &AppContext, configure: WindowConfigure, serial: u32) {
        self.inner.on_configure(ctx, configure, serial)
    }

    fn on_configure_layer(&mut self, ctx: &AppContext, width: i32, height: i32, serial: u32) {
        self.inner.on_configure_layer(ctx, width, height, serial)
    }

    fn on_configure_lock_surface(
        &mut self,
        ctx: &AppContext,
        lock_surface: &wayland_protocols::ext::session_lock::v1::client::ext_session_lock_surface_v1::ExtSessionLockSurfaceV1,
        width: i32,
        height: i32,
        serial: u32,
    ) {
        self.inner
            .on_configure_lock_surface(ctx, lock_surface, width, height, serial)
    }

    fn on_session_locked(&mut self, ctx: &AppContext) {
        self.inner.on_session_locked(ctx)
    }

    fn on_session_lock_finished(&mut self, ctx: &AppContext) {
        self.inner.on_session_lock_finished(ctx)
    }

    fn on_close(&mut self) -> bool {
        self.inner.on_close()
    }

    fn accessibility(
        &mut self,
        ctx: &AppContext,
        surface: &wayland_client::backend::ObjectId,
    ) -> Option<crate::accessibility::A11yTree> {
        self.inner.accessibility(ctx, surface)
    }

    fn on_accessibility_action(
        &mut self,
        ctx: &AppContext,
        surface: &wayland_client::backend::ObjectId,
        request: &crate::accessibility::ActionRequest,
    ) {
        self.inner.on_accessibility_action(ctx, surface, request)
    }

    fn on_keyboard_event(
        &mut self,
        ctx: &AppContext,
        key: u32,
        state: wl_keyboard::KeyState,
        serial: u32,
    ) {
        self.inner.on_keyboard_event(ctx, key, state, serial)
    }

    fn on_key_event(
        &mut self,
        ctx: &AppContext,
        event: &KeyEvent,
        state: wl_keyboard::KeyState,
        serial: u32,
    ) {
        self.inner.on_key_event(ctx, event, state, serial)
    }

    fn on_modifiers(&mut self, ctx: &AppContext, modifiers: Modifiers) {
        self.inner.on_modifiers(ctx, modifiers)
    }

    fn on_keyboard_leave(&mut self, ctx: &AppContext, surface: &wl_surface::WlSurface) {
        self.inner.on_keyboard_leave(ctx, surface)
    }

    fn on_dock_menu_requested(&mut self, ctx: &AppContext, x: i32, y: i32) {
        self.inner.on_dock_menu_requested(ctx, x, y)
    }
    fn on_canvas_drag_started(&mut self, ctx: &AppContext, mime_types: &[String]) {
        self.inner.on_canvas_drag_started(ctx, mime_types)
    }
    fn on_canvas_drag_ended(&mut self, ctx: &AppContext) {
        self.inner.on_canvas_drag_ended(ctx)
    }
    fn on_pointer_event(&mut self, ctx: &AppContext, events: &[PointerEvent]) {
        self.inner.on_pointer_event(ctx, events)
    }
    fn on_theme_changed(&mut self, ctx: &AppContext) {
        self.inner.on_theme_changed(ctx)
    }
    fn on_scale_changed(&mut self, ctx: &AppContext, surface: &wl_surface::WlSurface, scale: f64) {
        self.inner.on_scale_changed(ctx, surface, scale)
    }
    fn on_pointer_hold_begin(&mut self, ctx: &AppContext, fingers: u32) {
        self.inner.on_pointer_hold_begin(ctx, fingers)
    }
    fn on_pointer_hold_end(&mut self, ctx: &AppContext, cancelled: bool) {
        self.inner.on_pointer_hold_end(ctx, cancelled)
    }
    fn on_pointer_pinch_begin(&mut self, ctx: &AppContext, fingers: u32) {
        self.inner.on_pointer_pinch_begin(ctx, fingers)
    }
    fn on_pointer_pinch_update(
        &mut self,
        ctx: &AppContext,
        dx: f64,
        dy: f64,
        scale: f64,
        rotation: f64,
    ) {
        self.inner
            .on_pointer_pinch_update(ctx, dx, dy, scale, rotation)
    }
    fn on_pointer_pinch_end(&mut self, ctx: &AppContext, cancelled: bool) {
        self.inner.on_pointer_pinch_end(ctx, cancelled)
    }
    fn on_update(&mut self, ctx: &AppContext) {
        self.inner.on_update(ctx)
    }
    fn idle_timeout(&self) -> Option<std::time::Duration> {
        self.inner.idle_timeout()
    }
    fn poll_fds(&self) -> Vec<std::os::fd::RawFd> {
        self.inner.poll_fds()
    }
}

/// AppRunner - manages the Wayland event loop and application lifecycle (no generics version)
///
/// This is the recommended version for most use cases. It uses AppRunner<DefaultApp> internally
/// to avoid complex generic types in your code.
pub struct AppRunner {
    runner: AppRunnerWithType<DefaultApp>,
}

impl AppRunner {
    /// Create a new AppRunner with your App instance
    pub fn new<A: App + 'static>(app: A) -> Self {
        Self {
            runner: AppRunnerWithType::new(DefaultApp::new(app)),
        }
    }

    /// Initialize the application
    ///
    /// This method:
    /// 1. Connects to Wayland
    /// 2. Initializes all required protocols (compositor, xdg-shell, etc.)
    /// 3. Calls your app's `on_app_ready()` method
    ///
    /// Returns an initialized runner ready to start the event loop.
    pub fn init(self) -> Result<AppRunnerDefaultInitialized, Box<dyn std::error::Error>> {
        Ok(AppRunnerDefaultInitialized {
            runner: self.runner.init()?,
        })
    }

    /// Run the application (init + event loop)
    ///
    /// This is a convenience method that calls `init()` then `run()`.
    /// For more control, call `init()` and `run()` separately.
    pub fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        self.init()?.run()
    }
}

/// Initialized AppRunner ready to run the event loop
pub struct AppRunnerDefaultInitialized {
    runner: AppRunnerInitialized<DefaultApp>,
}

impl AppRunnerDefaultInitialized {
    /// Run the event loop until the app exits
    pub fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        self.runner.run()
    }
}

/// AppRunner - manages the Wayland event loop and application lifecycle (generic version)
///
/// This is the generic version that keeps your App type in the event queue type.
/// Most users should use `AppRunnerDefault` instead unless they need the generic version
/// for specific use cases.
pub struct AppRunnerWithType<A: App + 'static> {
    app: A,
}

impl<A: App + 'static> AppRunnerWithType<A> {
    /// Create a new AppRunner with your App instance
    pub fn new(app: A) -> Self {
        Self { app }
    }

    /// Initialize the application
    ///
    /// This method:
    /// 1. Connects to Wayland
    /// 2. Initializes all required protocols (compositor, xdg-shell, etc.)
    /// 3. Calls your app's `on_app_ready()` method
    ///
    /// Returns an initialized runner ready to start the event loop.
    pub fn init(self) -> Result<AppRunnerInitialized<A>, Box<dyn std::error::Error>> {
        // Answered here, before the connection, for every app built on the
        // kit: the packaging check probes each installed binary with
        // `--version` to prove it loads. An app that ignored the flag and
        // connected anyway joined whatever session the probe ran in — a
        // second bar, a second set of islands — and never came back.
        if std::env::args().nth(1).as_deref() == Some("--version") {
            println!("{}", env!("CARGO_PKG_VERSION"));
            std::process::exit(0);
        }
        // Connect to Wayland
        let conn = Connection::connect_to_env()?;
        let (globals, event_queue) = registry_queue_init::<AppData<A>>(&conn)?;
        let qh = event_queue.handle();

        // Initialize Wayland protocol states
        let compositor_state = CompositorState::bind(&globals, &qh)?;
        let xdg_shell_state = XdgShell::bind(&globals, &qh)?;
        let shm_state = Shm::bind(&globals, &qh)?;
        let seat_state = SeatState::new(&globals, &qh);
        let output_state = OutputState::new(&globals, &qh);
        let registry_state = RegistryState::new(&globals);
        // Version 2 added `set_clip_children`, which a scrolling view needs to
        // make a pane a fixed clipping window for the subsurface moving inside
        // it; version 3 the output frame; version 4 the desktop frame, without
        // which this application cannot say where its controls are on screen
        // and no assistive technology can find them by pointing. An older
        // compositor still binds at what it has and simply lacks the rest.
        // Version 5 added `set_beak`, which shapes a surface as a balloon so
        // the compositor's frost, border and shadow follow a pointer as well
        // as a rounded rectangle.
        let surface_style_manager = globals.bind(&qh, 1..=5, ()).ok();
        let wlr_layer_shell: Option<ZwlrLayerShellV1> = globals.bind(&qh, 1..=4, ()).ok();
        let otto_dock_manager = globals.bind(&qh, 1..=1, ()).ok();
        // The side canvas; Otto only, so optional like the dock.
        let otto_canvas_manager = globals.bind(&qh, 1..=5, ()).ok();
        // Where the desktop's text cursor is, for a panel that wants to sit
        // beside the text rather than in the middle of the screen. Absent on
        // any compositor but Otto, which is why it is optional.
        let otto_text_cursor_manager: Option<otto_text_cursor_manager_v1::OttoTextCursorManagerV1> =
            globals.bind(&qh, 1..=1, ()).ok();
        // Where a window's menu is served, for the top bar to show. Any
        // compositor with KDE's appmenu protocol; optional like the rest.
        let kde_appmenu_manager: Option<org_kde_kwin_appmenu_manager::OrgKdeKwinAppmenuManager> =
            globals.bind(&qh, 1..=2, ()).ok();
        // Where *our* caret is, which the compositor hands to input methods
        // and to anything watching `otto_text_cursor_manager_v1`. The object
        // itself needs a seat and is made in `new_capability`.
        let text_input_manager: Option<
            wayland_protocols::wp::text_input::zv3::client::zwp_text_input_manager_v3::ZwpTextInputManagerV3,
        > = globals.bind(&qh, 1..=1, ()).ok();
        // xdg-foreign, so a dialog served by another process can name the
        // window it belongs to as its parent, and xdg-dialog, so a window can
        // say it is one. Both are optional; see [`crate::foreign`].
        let xdg_importer: Option<
            wayland_protocols::xdg::foreign::zv2::client::zxdg_importer_v2::ZxdgImporterV2,
        > = globals.bind(&qh, 1..=1, ()).ok();
        let xdg_exporter: Option<
            wayland_protocols::xdg::foreign::zv2::client::zxdg_exporter_v2::ZxdgExporterV2,
        > = globals.bind(&qh, 1..=1, ()).ok();
        let xdg_wm_dialog: Option<
            wayland_protocols::xdg::dialog::v1::client::xdg_wm_dialog_v1::XdgWmDialogV1,
        > = globals.bind(&qh, 1..=1, ()).ok();
        let session_lock_manager = globals.bind(&qh, 1..=1, ()).ok();
        let subcompositor = globals.bind(&qh, 1..=1, ()).ok();
        let cursor_shape_manager: Option<wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1> =
            globals.bind(&qh, 1..=2, ()).ok();
        // xdg-activation, so a window can ask to be brought forward: a
        // single-instance app raising the window a second launch asked for.
        // Optional; without it the request is simply not made.
        let xdg_activation: Option<XdgActivationV1> = globals.bind(&qh, 1..=1, ()).ok();
        let fractional_scale_manager: Option<wayland_protocols::wp::fractional_scale::v1::client::wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1> =
            globals.bind(&qh, 1..=1, ()).ok();
        surface_scale::set_fractional_manager(fractional_scale_manager.is_some());
        // The crop a scroll pane clips its content with, the stretch a flat
        // fill takes its size from, and how a buffer drawn at a fractional
        // scale is shown at its surface's logical size.
        let viewporter: Option<
            wayland_protocols::wp::viewporter::client::wp_viewporter::WpViewporter,
        > = globals.bind(&qh, 1..=1, ()).ok();
        // Hold gestures arrived in version 3; pinch has been there since 1.
        // Binding at 3 is what the hold hooks need, and a compositor offering
        // less simply leaves both unbound rather than half-working.
        let pointer_gestures: Option<ZwpPointerGesturesV1> = globals.bind(&qh, 3..=3, ()).ok();
        // Which blur the materials can count on — Otto's surface style, the
        // standard background effect, or none — settled before any surface
        // or theme is made.
        let background_effect =
            crate::backdrop::init(&conn, &globals, surface_style_manager.is_some());
        crate::key_capture::init(&conn, &globals);
        // Before the app makes anything — see [`output_scale`].
        if let Some(scale_120) = output_scale::probe(&conn, &globals) {
            tracing::debug!("output scale at startup: {scale_120}/120");
            AppContext::seed_output_scale_120(scale_120);
        }

        // Get display pointer for creating surfaces
        let display_ptr = conn.backend().display_ptr() as *mut std::ffi::c_void;

        // Note: Layers renderer is now initialized via AppContext::enable_layer_engine()

        // Move states into the context data structure (box it to prevent movement)
        // Clipboard support. A compositor without `wl_data_device_manager` is
        // legal; the clipboard API then reports failure rather than panicking.
        let data_device_manager =
            smithay_client_toolkit::data_device_manager::DataDeviceManagerState::bind(
                &globals, &qh,
            )
            .ok();
        if data_device_manager.is_none() {
            tracing::debug!("no wl_data_device_manager; clipboard unavailable");
        }

        let context = Box::new(AppContextData {
            connection: conn.clone(),
            compositor_state,
            xdg_shell_state,
            shm_state,
            seat_state,
            output_state,
            surface_style_manager,
            otto_text_cursor_manager,
            kde_appmenu_manager,
            text_input_manager,
            text_input: None,
            wlr_layer_shell,
            xdg_importer,
            xdg_exporter,
            xdg_wm_dialog,
            subcompositor,
            otto_dock_manager,
            otto_canvas_manager,
            session_lock_manager,
            cursor_shape_manager,
            xdg_activation,
            fractional_scale_manager,
            viewporter,
            pointer_gestures,
            data_device_manager,
            data_device: None,
            background_effect,
            display_ptr,
        });

        // Create the internal app data
        let mut app_data = AppData {
            app: self.app,
            registry_state,
            context_data: context,
            hold_gestures: Vec::new(),
            pinch_gestures: Vec::new(),
            key_repeat: key_repeat::KeyRepeat::default(),
            wheel_steps: wheel_steps::WheelSteps::default(),
            canvas_drag_mime_types: Vec::new(),
            exit: false,
        };

        // Initialize AppContext with context data pointer and queue handle
        // Box ensures context_data won't move even when app_data is moved
        AppContext::init::<A>(&app_data.context_data, &qh);

        // Background watchers. They find their own home — an app with a plain
        // `fn main` follows the portal just like an async one does.
        //
        // The generation is read *before* they start: an answer that lands
        // while `on_app_ready` runs has to reach the app as a change, not be
        // folded into the first pass. What the app pushed to the compositor
        // during `on_app_ready` — a window's material, say — was built from
        // the default scheme, and only `on_theme_changed` replaces it. Seen
        // as the settings app keeping a light frost under dark content.
        let theme_generation_seen = crate::portal_runtime::theme_generation();
        crate::color_scheme::spawn_color_scheme_watcher();
        crate::accent::spawn_accent_watcher();
        crate::icon_theme::spawn_icon_theme_watcher();
        crate::desktop_appearance::spawn_desktop_appearance_watcher();
        crate::sound::spawn_theme_watcher();

        // Call the app's ready callback
        let ctx = AppContext::new(&app_data.context_data);
        app_data.app.on_app_ready(&ctx)?;

        Ok(AppRunnerInitialized {
            conn,
            event_queue,
            app_data,
            theme_generation_seen,
        })
    }

    /// Run the application (init + event loop)
    ///
    /// This is a convenience method that calls `init()` then `run()`.
    /// For more control, call `init()` and `run()` separately.
    pub fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        self.init()?.run()
    }
}

/// Initialized AppRunner ready to run the event loop
pub struct AppRunnerInitialized<A: App + 'static> {
    conn: Connection,
    event_queue: wayland_client::EventQueue<AppData<A>>,
    app_data: AppData<A>,
    /// The theme generation last delivered to the app — taken before the
    /// watchers were spawned, so nothing they answered during init is lost.
    theme_generation_seen: u64,
}

impl<A: App + 'static> AppRunnerInitialized<A> {
    /// Run the event loop until the app exits
    ///
    /// Uses `prepare_read` + `poll` so the loop can be woken by:
    /// - Wayland events (compositor, input, frame callbacks)
    /// - `AppContext::request_wakeup()` from background threads / tokio tasks
    /// - `App::idle_timeout()` expiry (e.g., clock ticks)
    pub fn run(mut self) -> Result<(), Box<dyn std::error::Error>> {
        use std::os::fd::AsRawFd;

        // Ensure wakeup pipe exists before entering the loop.
        let wake_fd = AppContext::wakeup_read_fd();
        let mut theme_generation_seen = self.theme_generation_seen;

        // Shut down however the loop ends — an error from the connection or a
        // panic in the app included. Left to thread-local destructors at exit,
        // the EGL surfaces are destroyed over a connection already gone, which
        // crashes and hides the error that ended the loop.
        struct Shutdown;
        impl Drop for Shutdown {
            fn drop(&mut self) {
                AppContext::clear();
            }
        }
        let _shutdown = Shutdown;

        while !self.app_data.exit {
            // 1. Drain any events already queued (no I/O).
            self.event_queue.dispatch_pending(&mut self.app_data)?;
            self.app_data.deliver_key_repeat();
            AppContext::run_due_timeouts(std::time::Instant::now());
            self.conn.flush()?;

            let ctx = AppContext::new(&self.app_data.context_data);
            // A watcher may have changed the theme since the last pass. It
            // runs off this thread, so this is where the app hears about it.
            let generation = crate::portal_runtime::theme_generation();
            if generation != theme_generation_seen {
                theme_generation_seen = generation;
                // Before the app hears about it: the corner radius and the
                // hairline live on the compositor's side of the surface, and
                // an application that only repaints its own content would
                // leave both at the values it started with.
                AppContext::refresh_window_styles();
                self.app_data.app.on_theme_changed(&ctx);
            }
            self.app_data.app.on_update(&ctx);

            if self.app_data.exit {
                break;
            }

            // After `on_update`: that is where an application paints its
            // subsurfaces and sets its materials, and a window's first buffer
            // is what maps it. Painted before, the window appears empty for
            // as long as the first pass of `on_update` takes, then fills in.
            AppContext::update_windows();

            // After `on_update`, so a tree describes the state the application
            // has just settled on rather than the previous pass's.
            pump_accessibility(&mut self.app_data);

            // An app that asked to stop has usually just sent something it
            // needs delivered — a locker's unlock request — so flush before
            // dropping the connection.
            if AppContext::exit_requested() {
                self.conn.flush()?;
                break;
            }

            // 2. Prepare to block for the next batch of events.
            let guard = loop {
                match self.event_queue.prepare_read() {
                    Some(guard) => break guard,
                    None => {
                        // Internal queue still has pending events — drain first.
                        self.event_queue.dispatch_pending(&mut self.app_data)?;
                    }
                }
            };

            let wl_fd = guard.connection_fd().as_raw_fd();
            let now = std::time::Instant::now();
            let repeat_timeout = self.app_data.key_repeat.timeout(now);
            let next_timeout =
                AppContext::next_timeout().map(|at| at.saturating_duration_since(now));
            let timeout_ms = [
                self.app_data.app.idle_timeout(),
                repeat_timeout,
                next_timeout,
            ]
            .into_iter()
            .flatten()
            .min()
            // Rounded up: waking a millisecond early would find nothing due
            // and spin until it is.
            .map(|d| d.as_micros().div_ceil(1000).min(i32::MAX as u128) as i32)
            .unwrap_or(-1); // -1 = block forever

            let mut fds = vec![
                libc::pollfd {
                    fd: wl_fd,
                    events: libc::POLLIN,
                    revents: 0,
                },
                libc::pollfd {
                    fd: wake_fd,
                    events: libc::POLLIN,
                    revents: 0,
                },
            ];
            // Whatever else the app wants woken for. Their readiness is not
            // reported back: `on_update` runs on every iteration anyway, which
            // is where an app reads its own descriptors.
            fds.extend(
                self.app_data
                    .app
                    .poll_fds()
                    .into_iter()
                    .map(|fd| libc::pollfd {
                        fd,
                        events: libc::POLLIN,
                        revents: 0,
                    }),
            );

            let n = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, timeout_ms) };

            if n < 0 {
                let err = std::io::Error::last_os_error();
                if err.raw_os_error() == Some(libc::EINTR) {
                    continue;
                }
                tracing::error!("poll error: {err}");
                break;
            }

            if n > 0 && fds[1].revents & libc::POLLIN != 0 {
                AppContext::drain_wakeup();
            }

            if n > 0 && fds[0].revents & libc::POLLIN != 0 {
                // Data arrived on the Wayland fd — read & enqueue.
                if let Err(e) = guard.read() {
                    tracing::error!("wayland read error: {e}");
                    break;
                }
            }
            // Otherwise (timeout or only wakeup), guard drops and cancels the read.
        }

        // The windows go before the connection does, so the compositor can
        // fade them out showing their last frame.
        AppContext::close_windows();
        self.conn.flush()?;

        Ok(())
    }
}

/// Internal app data that wraps the user's App and handles Wayland protocols
pub struct AppData<A: App + 'static> {
    app: A,
    registry_state: RegistryState,
    pub(super) context_data: Box<AppContextData>, // Box prevents movement after pointer is stored
    /// One per seat pointer. Held only to keep the protocol objects alive —
    /// destroying them would silently end the hold events.
    hold_gestures: Vec<ZwpPointerGestureHoldV1>,
    /// The same, for pinch. Kept apart from the holds because the two are
    /// separate protocol objects with separate lifetimes, not because either
    /// list is ever read.
    pinch_gestures: Vec<ZwpPointerGesturePinchV1>,
    /// The key being held, repeated at the compositor's rate.
    key_repeat: key_repeat::KeyRepeat,
    /// Wheel fractions short of a step (`wl_pointer` v8+ sends no steps).
    wheel_steps: wheel_steps::WheelSteps,
    /// The mime types of the drag the side canvas is announcing, gathered
    /// until its `drag_started`.
    canvas_drag_mime_types: Vec<String>,
    exit: bool,
}

// Wayland protocol handler implementations
impl<A: App + 'static> CompositorHandler for AppData<A> {
    fn scale_factor_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        new_factor: i32,
    ) {
        use wayland_client::Proxy;
        tracing::debug!("scale_factor_changed: {new_factor}");
        // Moves the surface only while it has no preferred fractional scale:
        // once that has arrived, this integer is a rounded-up copy of it.
        if let Some(scale_120) = AppContext::note_integer_scale(&surface.id(), new_factor) {
            self.scale_changed(surface, scale_120);
        }
    }
    fn frame(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        _time: u32,
    ) {
        use wayland_client::Proxy;

        // The last committed frame is on screen, so a client throttling itself
        // to the compositor may paint the next one.
        AppContext::clear_frame_in_flight(&surface.id());

        // A frame loop runs every frame whether or not the surface painted;
        // any other callback runs once for each frame the surface commits.
        if AppContext::has_frame_loop(&surface.id()) {
            AppContext::request_loop_frame(surface);
        }

        AppContext::dispatch_frame_callback(&surface.id());
    }

    fn transform_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_transform: wl_output::Transform,
    ) {
    }

    fn surface_enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        output: &wl_output::WlOutput,
    ) {
        use wayland_client::Proxy;
        AppContext::note_surface_enter(&surface.id(), output);
    }

    fn surface_leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        output: &wl_output::WlOutput,
    ) {
        use wayland_client::Proxy;
        AppContext::note_surface_leave(&surface.id(), output);
    }
}

impl<A: App + 'static> OutputHandler for AppData<A> {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.context_data.output_state
    }

    fn new_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
    }

    fn update_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
    }

    fn output_destroyed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
    }
}

impl<A: App + 'static> WindowHandler for AppData<A> {
    fn request_close(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, window: &StkWindow) {
        use smithay_client_toolkit::shell::WaylandSurface;
        use wayland_client::Proxy;

        // An application with more than one window is asked about each of
        // them separately. A secondary window that has claimed its own close
        // takes it here; only a close nobody claimed is the application's,
        // and only that one can end the process.
        if AppContext::dispatch_close_request(&window.wl_surface().id()) {
            return;
        }
        if self.app.on_close() {
            self.exit = true;
        }
    }

    fn configure(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        window: &StkWindow,
        configure: WindowConfigure,
        serial: u32,
    ) {
        use smithay_client_toolkit::shell::WaylandSurface;
        use wayland_client::Proxy;

        // Named, not null. Every registered handler is called for every
        // configure, so the id is the only thing that tells a window its own
        // configure from another window's — and an application with two of
        // them was otherwise resizing both to whatever the last one was told.
        AppContext::set_current_configure(window.wl_surface().id(), configure.clone(), serial);
        AppContext::dispatch_configure_handlers();

        let ctx = AppContext::new(&self.context_data);
        self.app.on_configure(&ctx, configure, serial);

        AppContext::clear_current_configure();
    }
}

impl<A: App + 'static> SeatHandler for AppData<A> {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.context_data.seat_state
    }

    fn new_seat(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _seat: wl_seat::WlSeat) {}

    fn new_capability(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Keyboard {
            if self
                .context_data
                .seat_state
                .get_keyboard(qh, &seat, None)
                .is_err()
            {
                eprintln!("Failed to create keyboard");
            }
            // A text input goes with the keyboard, and only with the first
            // one: the caret is the application's, not the seat's, and a
            // second seat reporting the same rectangle would only overwrite
            // it. Kept alive for the run — destroying the object drops the
            // compositor's record of where our text is.
            if self.context_data.text_input.is_none() {
                if let Some(manager) = &self.context_data.text_input_manager {
                    self.context_data.text_input = Some(manager.get_text_input(&seat, qh, ()));
                }
            }
        }

        if capability == Capability::Pointer {
            match self.context_data.seat_state.get_pointer(qh, &seat) {
                Ok(pointer) => {
                    // One hold object per pointer, kept alive for the seat's
                    // lifetime: dropping it destroys the protocol object and
                    // the events stop.
                    if let Some(gestures) = &self.context_data.pointer_gestures {
                        self.hold_gestures
                            .push(gestures.get_hold_gesture(&pointer, qh, ()));
                        self.pinch_gestures
                            .push(gestures.get_pinch_gesture(&pointer, qh, ()));
                    }
                }
                Err(_) => eprintln!("Failed to create pointer"),
            }
        }

        // The clipboard lives on a seat, so the data device cannot be created
        // until one exists. Created once, on the first seat.
        if self.context_data.data_device.is_none() {
            if let Some(manager) = &self.context_data.data_device_manager {
                self.context_data.data_device = Some(manager.get_data_device(qh, &seat));
            }
        }
    }

    fn remove_capability(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _seat: wl_seat::WlSeat,
        _capability: Capability,
    ) {
    }

    fn remove_seat(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _seat: wl_seat::WlSeat) {
    }
}

impl<A: App + 'static> ShmHandler for AppData<A> {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.context_data.shm_state
    }
}

/// Runs the accessibility side of one pass of the run loop: delivers whatever
/// assistive technologies asked for, then re-describes the surfaces one is
/// listening to.
///
/// Everything here is skipped when no assistive technology is attached — the
/// mailbox is empty and nothing is wanted — so the cost in an ordinary session
/// is one map lookup per accessible surface.
fn pump_accessibility<A: App + 'static>(data: &mut AppData<A>) {
    let surfaces = AppContext::accessible_surfaces();
    if surfaces.is_empty() {
        return;
    }

    let keyboard_focus = AppContext::keyboard_focus();

    for surface in surfaces {
        let (wanted, actions) = AppContext::accessibility_pending(&surface);

        for request in &actions {
            let ctx = AppContext::new(&data.context_data);
            data.app.on_accessibility_action(&ctx, &surface, request);
        }

        AppContext::set_accessibility_window_focus(
            &surface,
            keyboard_focus.as_ref() == Some(&surface),
        );
        // Before the tree, not after: the bounds are what the coordinates in it
        // are read against, and a tree published against the wrong origin is
        // read against the wrong origin for as long as it stands.
        AppContext::sync_accessibility_desktop_frame(&surface);

        if !wanted {
            continue;
        }

        let ctx = AppContext::new(&data.context_data);
        let Some(mut tree) = data.app.accessibility(&ctx, &surface) else {
            continue;
        };

        // The focus ring is the default answer for what has the keyboard: it is
        // what Tab moved, and what the application drew a ring around. An
        // application that named a node itself keeps it — a list that is one
        // keyboard stop still has to report *which* row is current.
        if let Some(focused) = AppContext::focused_control(&surface) {
            tree.set_default_focus(focused);
        }

        AppContext::push_accessibility_tree(&surface, tree.finish());
    }
}

/// Tab and Shift+Tab walk the focused window's controls.
///
/// Returns whether the key was consumed. A window that declared no focusables
/// consumes nothing, so this is invisible to an application that does its own
/// keyboard handling — the toolkit only takes Tab once there is somewhere for
/// it to go.
fn move_focus_for_key(event: &KeyEvent) -> bool {
    use crate::focus::FocusMove;

    let Some(surface) = AppContext::keyboard_focus() else {
        return false;
    };

    let modifiers = AppContext::current_modifiers();
    // Ctrl+Tab and friends belong to the application (or the compositor).
    if modifiers.ctrl || modifiers.alt || modifiers.logo {
        return false;
    }

    let direction = match event.keysym {
        Keysym::Tab if modifiers.shift => FocusMove::Previous,
        Keysym::Tab => FocusMove::Next,
        // What most keymaps produce for Shift+Tab.
        Keysym::ISO_Left_Tab => FocusMove::Previous,
        _ => return false,
    };

    let moved = AppContext::with_focus_ring(&surface, |ring| {
        if ring.entries().is_empty() {
            None
        } else {
            ring.move_focus(direction)
        }
    });

    if moved.is_none() {
        return false;
    }

    AppContext::update_windows();
    // The ring moved, so the window looks different and has to paint: waking
    // the loop alone only gets the application asked whether anything changed,
    // and as far as it knows nothing has.
    AppContext::request_window_frame(&surface);
    AppContext::request_wakeup();
    true
}

/// Whether Cmd is down.
///
/// Cmd reaches a client as `logo`, or as `ctrl` where the session remaps the
/// Cmd keys (`altwin:ctrl_win`, Otto's default). A client cannot tell that
/// apart from the real Ctrl key, so either counts.
pub fn cmd_held(modifiers: Modifiers) -> bool {
    modifiers.ctrl || modifiers.logo
}

/// Whether a key press is the close-window shortcut: Cmd+W.
fn is_close_window_key(keysym: Keysym, modifiers: Modifiers) -> bool {
    keysym == Keysym::w && cmd_held(modifiers) && !modifiers.alt && !modifiers.shift
}

impl<A: App + 'static> AppData<A> {
    /// Cmd+W closes the focused window, as it does across the rest of the
    /// desktop.
    ///
    /// Cmd reaches a client as `logo`, or as `ctrl` when the session remaps
    /// the Cmd keys (`altwin:ctrl_win`, Otto's default), so either counts.
    /// Only a toplevel window takes it: a layer surface — a bar, an island —
    /// has no close, and quitting it on Cmd+W would be a surprise.
    ///
    /// The close runs through the same path as a compositor close request, so
    /// a window with its own close handler keeps it, and an application that
    /// refuses `on_close` keeps its veto.
    fn close_focused_window_for_key(&mut self, event: &KeyEvent) -> bool {
        if !is_close_window_key(event.keysym, AppContext::current_modifiers()) {
            return false;
        }
        let Some(surface) = AppContext::keyboard_focus() else {
            return false;
        };
        if !AppContext::is_toplevel_surface(&surface) {
            return false;
        }
        if AppContext::dispatch_close_request(&surface) {
            return true;
        }
        if self.app.on_close() {
            self.exit = true;
        }
        true
    }

    /// Sends the held key again if its repeat is due. Only the interpreted
    /// key event repeats: the raw stream stays one press per release, and the
    /// close-window shortcut is never repeated into closing a second window.
    fn deliver_key_repeat(&mut self) {
        let Some((event, serial)) = self.key_repeat.due(std::time::Instant::now()) else {
            return;
        };
        if move_focus_for_key(&event) {
            return;
        }
        crate::components::context_menu::ContextMenu::route_key(event.raw_code);
        let ctx = AppContext::new(&self.context_data);
        self.app
            .on_key_event(&ctx, &event, wl_keyboard::KeyState::Pressed, serial);
        crate::components::context_menu::ContextMenu::end_routed_key();
    }
}

impl<A: App + 'static> KeyboardHandler for AppData<A> {
    fn enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        surface: &wl_surface::WlSurface,
        _serial: u32,
        _raw: &[u32],
        _keysyms: &[Keysym],
    ) {
        use wayland_client::Proxy;
        AppContext::set_keyboard_focus(Some(surface.id()));
    }

    fn leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        surface: &wl_surface::WlSurface,
        _serial: u32,
    ) {
        use wayland_client::Proxy;
        self.key_repeat.cancel();
        // The window keeps its focus ring — it will still be focused where it
        // was when the keyboard comes back — but no surface of ours holds the
        // keyboard now.
        if AppContext::keyboard_focus().as_ref() == Some(&surface.id()) {
            AppContext::set_keyboard_focus(None);
        }
        AppContext::dispatch_keyboard_leave(&surface.id());
        // The compositor keeps our caret against the surface that had the
        // keyboard; once it moves on, whatever we report next has to go out
        // again even if the caret itself never moved.
        AppContext::forget_reported_text_cursor();
        let ctx = AppContext::new(&self.context_data);
        self.app.on_keyboard_leave(&ctx, surface);
    }

    fn press_key(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        serial: u32,
        event: smithay_client_toolkit::seat::keyboard::KeyEvent,
    ) {
        if is_close_window_key(event.keysym, AppContext::current_modifiers()) {
            self.key_repeat.cancel();
        } else {
            self.key_repeat
                .press(&event, serial, std::time::Instant::now());
        }

        // Tab moves the focus between the window's own controls before the
        // application sees the key — but only in a window that declared any,
        // so an application that handles Tab itself is unaffected.
        // A key capture wants the key itself, whatever it is — see
        // [`crate::key_capture`].
        let capturing = crate::key_capture::is_capturing();
        if !capturing && move_focus_for_key(&event) {
            return;
        }

        if !capturing && self.close_focused_window_for_key(&event) {
            return;
        }

        AppContext::note_input_serial(serial);
        crate::components::context_menu::ContextMenu::route_key(event.raw_code);
        let ctx = AppContext::new(&self.context_data);
        self.app
            .on_keyboard_event(&ctx, event.raw_code, wl_keyboard::KeyState::Pressed, serial);
        self.app
            .on_key_event(&ctx, &event, wl_keyboard::KeyState::Pressed, serial);
        crate::components::context_menu::ContextMenu::end_routed_key();
    }

    /// `wl_keyboard` v10 lets the compositor send repeats itself. Key repeat
    /// here is ours ([`Self::press_key`] arms it from the compositor's repeat
    /// info), and Otto advertises `wl_seat` v9, so a compositor repeat is
    /// ignored rather than delivered twice.
    fn repeat_key(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        _serial: u32,
        _event: smithay_client_toolkit::seat::keyboard::KeyEvent,
    ) {
    }

    fn release_key(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        serial: u32,
        event: smithay_client_toolkit::seat::keyboard::KeyEvent,
    ) {
        self.key_repeat.release(event.raw_code);
        let ctx = AppContext::new(&self.context_data);
        self.app.on_keyboard_event(
            &ctx,
            event.raw_code,
            wl_keyboard::KeyState::Released,
            serial,
        );
        self.app
            .on_key_event(&ctx, &event, wl_keyboard::KeyState::Released, serial);
    }

    fn update_repeat_info(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        info: smithay_client_toolkit::seat::keyboard::RepeatInfo,
    ) {
        self.key_repeat.set_info(info);
    }

    fn update_modifiers(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        _serial: u32,
        modifiers: Modifiers,
        _raw_modifiers: smithay_client_toolkit::seat::keyboard::RawModifiers,
        _layout: u32,
    ) {
        AppContext::set_current_modifiers(modifiers);
        AppContext::dispatch_modifiers(modifiers);
        let ctx = AppContext::new(&self.context_data);
        self.app.on_modifiers(&ctx, modifiers);
    }
}

impl<A: App + 'static> PointerHandler for AppData<A> {
    fn pointer_frame(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        pointer: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        use smithay_client_toolkit::seat::pointer::PointerEventKind;

        let filled = self.wheel_steps.fill(events);
        let events = filled.as_deref().unwrap_or(events);

        // Track enter serial and lazily create cursor shape device.
        for event in events {
            // A press's serial is what a popup's grab, a move or a resize
            // asked for after it must name.
            if let PointerEventKind::Press { serial, .. } = event.kind {
                AppContext::note_input_serial(serial);
            }
            if let PointerEventKind::Enter { serial, .. } = event.kind {
                AppContext::set_last_pointer_enter_serial(serial);

                // Create cursor shape device if we have the manager but no device yet.
                AppContext::ensure_cursor_shape_device(&self.context_data, pointer, qh);
            }
        }

        AppContext::dispatch_pointer_callbacks(events);
        let ctx = AppContext::new(&self.context_data);
        self.app.on_pointer_event(&ctx, events);
        AppContext::apply_cursor_image(&self.context_data, pointer, qh);
        // Everything that had a claim on this batch has now had it, which is
        // when a popup can tell an outside press from a press on the control
        // that owns it.
        AppContext::dispatch_pointer_batch_end();
    }
}

impl<A: App + 'static> PopupHandler for AppData<A> {
    fn configure(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        popup: &Popup,
        config: PopupConfigure,
    ) {
        use wayland_client::Proxy;
        AppContext::dispatch_popup_configure(&popup.wl_surface().id(), config.serial);
    }

    fn done(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, popup: &Popup) {
        use wayland_client::Proxy;
        AppContext::dispatch_popup_done(&popup.wl_surface().id());
    }
}

impl<A: App + 'static> ProvidesRegistryState for AppData<A> {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState];
}

impl<A: App + 'static> wayland_client::Dispatch<wl_keyboard::WlKeyboard, ()> for AppData<A> {
    fn event(
        state: &mut Self,
        _proxy: &wl_keyboard::WlKeyboard,
        event: wl_keyboard::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let wl_keyboard::Event::Key {
            key,
            state: wayland_client::WEnum::Value(state_val),
            ..
        } = event
        {
            let ctx = AppContext::new(&state.context_data);
            state.app.on_keyboard_event(&ctx, key, state_val, 0);
        }
    }
}

impl<A: App + 'static> wayland_client::Dispatch<ZwlrLayerSurfaceV1, ()> for AppData<A> {
    fn event(
        state: &mut Self,
        proxy: &ZwlrLayerSurfaceV1,
        event: wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use wayland_client::Proxy;
        use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::Event;

        match event {
            Event::Configure {
                serial,
                width,
                height,
            } => {
                tracing::debug!("Layer surface configure: {}x{}", width, height);
                AppContext::dispatch_layer_configure(
                    &proxy.id(),
                    width as i32,
                    height as i32,
                    serial,
                );

                let ctx = AppContext::new(&state.context_data);
                state
                    .app
                    .on_configure_layer(&ctx, width as i32, height as i32, serial);
            }
            Event::Closed => {
                tracing::debug!("Layer surface closed");
            }
            _ => {}
        }
    }
}

// ext-session-lock-v1: a screen locker's side of the protocol.
//
// The lock object outlives its surfaces and is what "locked" is attached to,
// so both events reach the app rather than being handled here — only the app
// knows whether a `finished` means "refused, give up" or "we just unlocked".
impl<A: App + 'static> Dispatch<ExtSessionLockV1, ()> for AppData<A> {
    fn event(
        state: &mut Self,
        _proxy: &ExtSessionLockV1,
        event: ext_session_lock_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        let ctx = AppContext::new(&state.context_data);
        match event {
            ext_session_lock_v1::Event::Locked => {
                tracing::info!("session locked");
                state.app.on_session_locked(&ctx);
            }
            ext_session_lock_v1::Event::Finished => {
                tracing::info!("session lock finished");
                state.app.on_session_lock_finished(&ctx);
            }
            _ => {}
        }
    }
}

impl<A: App + 'static> Dispatch<ExtSessionLockSurfaceV1, ()> for AppData<A> {
    fn event(
        state: &mut Self,
        proxy: &ExtSessionLockSurfaceV1,
        event: ext_session_lock_surface_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use wayland_client::Proxy;

        if let ext_session_lock_surface_v1::Event::Configure {
            serial,
            width,
            height,
        } = event
        {
            tracing::debug!("Lock surface configure: {width}x{height}");
            // The surface acks and resizes its canvas first, so the app is
            // called with somewhere to draw.
            AppContext::dispatch_lock_surface_configure(
                &proxy.id(),
                width as i32,
                height as i32,
                serial,
            );

            let ctx = AppContext::new(&state.context_data);
            state
                .app
                .on_configure_lock_surface(&ctx, proxy, width as i32, height as i32, serial);
        }
    }
}

wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore ExtSessionLockManagerV1);

// sctk's handler traits (compositor, output, shm, seat, keyboard, pointer,
// xdg shell, data device) all dispatch through this one blanket impl.
smithay_client_toolkit::delegate_dispatch2!(@<A: App + 'static> AppData<A>);
smithay_client_toolkit::delegate_registry!(@<A: App + 'static> AppData<A>);

// -- Clipboard and drag and drop -------------------------------------------
//
// Three traits, because `wl_data_device` carries both on the same object. The
// clipboard half lives in [`crate::clipboard`] and the drag half in
// [`crate::dnd`]; what follows is only the dispatch between them, which turns
// on one question — is this our own drag source, or the clipboard's?

impl<A: App + 'static> smithay_client_toolkit::data_device_manager::data_device::DataDeviceHandler
    for AppData<A>
{
    /// A drag came over one of our surfaces. The offered types are recorded
    /// here, once, because the application asks for them at every position.
    fn enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        data_device: &wayland_client::protocol::wl_data_device::WlDataDevice,
        x: f64,
        y: f64,
        surface: &wl_surface::WlSurface,
    ) {
        use smithay_client_toolkit::data_device_manager::data_device::DataDevice;
        use wayland_client::Proxy;

        let Some(device) = self.context_data.data_device.as_ref() else {
            return;
        };
        if device.inner() != data_device {
            return;
        }

        let mimes = DataDevice::data(device)
            .drag_offer()
            .map_or_else(Vec::new, |offer| offer.with_mime_types(<[String]>::to_vec));
        crate::dnd::set_offered_mime_types(mimes);
        crate::dnd::dispatch(crate::dnd::DragEvent::Enter {
            surface: surface.id(),
            x,
            y,
        });
    }

    /// The drag left, or was cancelled over us. Either way no drop is coming,
    /// and anything the application highlighted should stop being highlighted.
    fn leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _data_device: &wayland_client::protocol::wl_data_device::WlDataDevice,
    ) {
        crate::dnd::set_offered_mime_types(Vec::new());
        crate::dnd::dispatch(crate::dnd::DragEvent::Leave);
    }

    fn motion(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _data_device: &wayland_client::protocol::wl_data_device::WlDataDevice,
        x: f64,
        y: f64,
    ) {
        crate::dnd::dispatch(crate::dnd::DragEvent::Motion { x, y });
    }

    /// Dropped on us. The position is the offer's own — the drop event does not
    /// carry one, and the last motion is where the pointer was released.
    fn drop_performed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        data_device: &wayland_client::protocol::wl_data_device::WlDataDevice,
    ) {
        use smithay_client_toolkit::data_device_manager::data_device::DataDevice;

        let Some(device) = self.context_data.data_device.as_ref() else {
            return;
        };
        if device.inner() != data_device {
            return;
        }

        let (x, y) = DataDevice::data(device)
            .drag_offer()
            .map_or((0.0, 0.0), |offer| (offer.x, offer.y));
        crate::dnd::dispatch(crate::dnd::DragEvent::Drop { x, y });
    }

    /// The clipboard changed. Record what it offers so a later paste knows
    /// which types it can ask for.
    fn selection(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        data_device: &wayland_client::protocol::wl_data_device::WlDataDevice,
    ) {
        use smithay_client_toolkit::data_device_manager::data_device::DataDevice;

        let Some(device) = self.context_data.data_device.as_ref() else {
            return;
        };
        if device.inner() != data_device {
            return;
        }

        match DataDevice::data(device).selection_offer() {
            Some(offer) => {
                let mimes = offer.with_mime_types(<[String]>::to_vec);
                crate::clipboard::set_available(mimes);
                crate::app_runner::context::set_current_offer(Some(offer.inner().clone()));
            }
            None => {
                crate::clipboard::set_available(Vec::new());
                crate::app_runner::context::set_current_offer(None);
            }
        }
    }
}

impl<A: App + 'static> smithay_client_toolkit::data_device_manager::data_source::DataSourceHandler
    for AppData<A>
{
    fn accept_mime(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _source: &wayland_client::protocol::wl_data_source::WlDataSource,
        _mime: Option<String>,
    ) {
    }

    /// Somebody pasted. Write the payload and close the pipe — the reader waits
    /// on EOF, so failing to close would hang it until its own timeout.
    fn send_request(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _source: &wayland_client::protocol::wl_data_source::WlDataSource,
        mime: String,
        fd: smithay_client_toolkit::data_device_manager::WritePipe,
    ) {
        use std::io::Write;

        // A drag and the clipboard can both be live at once, and they keep
        // their payloads apart, so the source says which store to answer from.
        let payload = if crate::app_runner::context::is_drag_source(_source) {
            crate::dnd::payload_for(&mime)
        } else {
            crate::clipboard::offered_bytes(&mime)
        };
        let Some(bytes) = payload else {
            tracing::debug!(%mime, "asked for a type we do not offer");
            return;
        };
        let mut file = std::fs::File::from(std::os::fd::OwnedFd::from(fd));
        if let Err(err) = file.write_all(&bytes) {
            tracing::warn!(%err, %mime, "could not write the clipboard payload");
        }
        // `file` closes here, which is the EOF the reader is waiting for.
    }

    /// Our source is dead: someone else claimed the clipboard, or a drag ended
    /// over a target that refused it. Either way the payload goes.
    fn cancelled(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        source: &wayland_client::protocol::wl_data_source::WlDataSource,
    ) {
        if crate::app_runner::context::is_drag_source(source) {
            crate::app_runner::context::drop_drag_source();
        } else {
            crate::app_runner::context::drop_current_source();
        }
    }

    /// The button came up over a target that accepted. The data has *not*
    /// necessarily been read yet — the target may ask after the drop — so the
    /// source stays alive until `dnd_finished`.
    fn dnd_dropped(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _source: &wayland_client::protocol::wl_data_source::WlDataSource,
    ) {
    }

    /// The target is done with the transfer. Nothing more can be asked for.
    ///
    /// A move is not acted on here: the target performs it. See the module
    /// documentation on [`crate::dnd`] for why the source does not delete.
    fn dnd_finished(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        source: &wayland_client::protocol::wl_data_source::WlDataSource,
    ) {
        if crate::app_runner::context::is_drag_source(source) {
            crate::app_runner::context::drop_drag_source();
        }
    }

    fn action(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _source: &wayland_client::protocol::wl_data_source::WlDataSource,
        _action: wayland_client::protocol::wl_data_device_manager::DndAction,
    ) {
    }
}

/// The negotiated action is read from the offer itself, at the moment it
/// matters — see [`crate::dnd::selected_action`]. These two only announce
/// changes SCTK has already recorded on the offer, so there is nothing to keep.
impl<A: App + 'static> smithay_client_toolkit::data_device_manager::data_offer::DataOfferHandler
    for AppData<A>
{
    fn source_actions(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _offer: &mut smithay_client_toolkit::data_device_manager::data_offer::DragOffer,
        _actions: wayland_client::protocol::wl_data_device_manager::DndAction,
    ) {
    }

    fn selected_action(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _offer: &mut smithay_client_toolkit::data_device_manager::data_offer::DragOffer,
        _action: wayland_client::protocol::wl_data_device_manager::DndAction,
    ) {
    }
}

// ============================================================================
// Otto Protocol Handlers (merged from wayland_handlers.rs)
// ============================================================================

// xdg-foreign and xdg-dialog. Neither the importer nor the dialog manager
// sends events; an imported handle sends `destroyed` when the exporting
// window goes away, which is the compositor dropping the parent link for us.
impl<A: App + 'static>
    Dispatch<wayland_protocols::xdg::foreign::zv2::client::zxdg_importer_v2::ZxdgImporterV2, ()>
    for AppData<A>
{
    fn event(
        _state: &mut Self,
        _proxy: &wayland_protocols::xdg::foreign::zv2::client::zxdg_importer_v2::ZxdgImporterV2,
        _event: wayland_protocols::xdg::foreign::zv2::client::zxdg_importer_v2::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl<A: App + 'static>
    Dispatch<wayland_protocols::xdg::foreign::zv2::client::zxdg_imported_v2::ZxdgImportedV2, ()>
    for AppData<A>
{
    fn event(
        _state: &mut Self,
        proxy: &wayland_protocols::xdg::foreign::zv2::client::zxdg_imported_v2::ZxdgImportedV2,
        event: wayland_protocols::xdg::foreign::zv2::client::zxdg_imported_v2::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use wayland_protocols::xdg::foreign::zv2::client::zxdg_imported_v2::Event;
        if matches!(event, Event::Destroyed) {
            crate::foreign::forget_imported(proxy);
        }
    }
}

impl<A: App + 'static>
    Dispatch<wayland_protocols::xdg::foreign::zv2::client::zxdg_exporter_v2::ZxdgExporterV2, ()>
    for AppData<A>
{
    fn event(
        _state: &mut Self,
        _proxy: &wayland_protocols::xdg::foreign::zv2::client::zxdg_exporter_v2::ZxdgExporterV2,
        _event: wayland_protocols::xdg::foreign::zv2::client::zxdg_exporter_v2::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

// An exported window's handle arrives once, after the export; it is kept
// where the application reads it — see [`crate::foreign::Exported`].
impl<A: App + 'static>
    Dispatch<
        wayland_protocols::xdg::foreign::zv2::client::zxdg_exported_v2::ZxdgExportedV2,
        crate::foreign::HandleSlot,
    > for AppData<A>
{
    fn event(
        _state: &mut Self,
        _proxy: &wayland_protocols::xdg::foreign::zv2::client::zxdg_exported_v2::ZxdgExportedV2,
        event: wayland_protocols::xdg::foreign::zv2::client::zxdg_exported_v2::Event,
        slot: &crate::foreign::HandleSlot,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use wayland_protocols::xdg::foreign::zv2::client::zxdg_exported_v2::Event;
        if let Event::Handle { handle } = event {
            *slot.lock().unwrap() = Some(handle);
        }
    }
}

impl<A: App + 'static>
    Dispatch<wayland_protocols::xdg::dialog::v1::client::xdg_wm_dialog_v1::XdgWmDialogV1, ()>
    for AppData<A>
{
    fn event(
        _state: &mut Self,
        _proxy: &wayland_protocols::xdg::dialog::v1::client::xdg_wm_dialog_v1::XdgWmDialogV1,
        _event: wayland_protocols::xdg::dialog::v1::client::xdg_wm_dialog_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl<A: App + 'static>
    Dispatch<wayland_protocols::xdg::dialog::v1::client::xdg_dialog_v1::XdgDialogV1, ()>
    for AppData<A>
{
    fn event(
        _state: &mut Self,
        _proxy: &wayland_protocols::xdg::dialog::v1::client::xdg_dialog_v1::XdgDialogV1,
        _event: wayland_protocols::xdg::dialog::v1::client::xdg_dialog_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

// SC Layer protocol handlers - must be generic over A: App to match AppData<A>
impl<A: App + 'static> Dispatch<otto_surface_style_manager_v1::OttoSurfaceStyleManagerV1, ()>
    for AppData<A>
{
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

impl<A: App + 'static> Dispatch<otto_surface_style_v1::OttoSurfaceStyleV1, ()> for AppData<A> {
    fn event(
        _state: &mut Self,
        proxy: &otto_surface_style_v1::OttoSurfaceStyleV1,
        event: otto_surface_style_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use wayland_client::Proxy;

        match event {
            otto_surface_style_v1::Event::OutputFrame {
                x,
                y,
                width,
                height,
            } => AppContext::set_output_frame(
                &proxy.id(),
                (x as f32, y as f32, width as f32, height as f32),
            ),
            // Where this window is on the desktop. Only accessibility uses it,
            // and only for a surface that is a window in its own right — see
            // `AppContext::desktop_frame`.
            otto_surface_style_v1::Event::DesktopFrame {
                x,
                y,
                width,
                height,
            } => AppContext::set_desktop_frame(
                &proxy.id(),
                (x as f32, y as f32, width as f32, height as f32),
            ),
        }
    }
}

impl<A: App + 'static> Dispatch<otto_style_transaction_v1::OttoStyleTransactionV1, ()>
    for AppData<A>
{
    fn event(
        _state: &mut Self,
        proxy: &otto_style_transaction_v1::OttoStyleTransactionV1,
        event: otto_style_transaction_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use wayland_client::Proxy;

        match event {
            otto_style_transaction_v1::Event::Completed => {
                tracing::debug!("Transaction completed event received");
                AppContext::dispatch_transaction_completed(&proxy.id());
            }
        }
    }
}

impl<A: App + 'static> Dispatch<otto_timing_function_v1::OttoTimingFunctionV1, ()> for AppData<A> {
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

impl<A: App + 'static> Dispatch<crate::protocols::otto_canvas_manager_v1::OttoCanvasManagerV1, ()>
    for AppData<A>
{
    fn event(
        state: &mut Self,
        _proxy: &crate::protocols::otto_canvas_manager_v1::OttoCanvasManagerV1,
        event: crate::protocols::otto_canvas_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use crate::protocols::otto_canvas_manager_v1::Event;
        match event {
            Event::DragMimeType { mime_type } => state.canvas_drag_mime_types.push(mime_type),
            Event::DragStarted => {
                let mime_types = std::mem::take(&mut state.canvas_drag_mime_types);
                let ctx = AppContext::new(&state.context_data);
                state.app.on_canvas_drag_started(&ctx, &mime_types);
            }
            Event::DragEnded => {
                state.canvas_drag_mime_types.clear();
                let ctx = AppContext::new(&state.context_data);
                state.app.on_canvas_drag_ended(&ctx);
            }
        }
    }
}

impl<A: App + 'static> Dispatch<crate::protocols::otto_canvas_item_v1::OttoCanvasItemV1, ()>
    for AppData<A>
{
    fn event(
        _state: &mut Self,
        proxy: &crate::protocols::otto_canvas_item_v1::OttoCanvasItemV1,
        event: crate::protocols::otto_canvas_item_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use crate::protocols::otto_canvas_item_v1::Event;
        use crate::surfaces::CanvasItemEvent;
        use wayland_client::Proxy;
        let event = match event {
            Event::Configure { serial, width } => CanvasItemEvent::Configure {
                serial,
                width: i32::try_from(width).unwrap_or(i32::MAX),
            },
            Event::Shown => CanvasItemEvent::Shown,
            Event::Hidden => CanvasItemEvent::Hidden,
            Event::MaxHeight { height } => CanvasItemEvent::MaxHeight {
                height: i32::try_from(height).unwrap_or(i32::MAX),
            },
        };
        AppContext::dispatch_canvas_item_event(&proxy.id(), event);
    }
}

impl<A: App + 'static> Dispatch<otto_dock_manager_v1::OttoDockManagerV1, ()> for AppData<A> {
    fn event(
        _state: &mut Self,
        _proxy: &otto_dock_manager_v1::OttoDockManagerV1,
        _event: otto_dock_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl<A: App + 'static>
    Dispatch<
        wayland_protocols::wp::text_input::zv3::client::zwp_text_input_manager_v3::ZwpTextInputManagerV3,
        (),
    > for AppData<A>
{
    fn event(
        _state: &mut Self,
        _proxy: &wayland_protocols::wp::text_input::zv3::client::zwp_text_input_manager_v3::ZwpTextInputManagerV3,
        _event: wayland_protocols::wp::text_input::zv3::client::zwp_text_input_manager_v3::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // The manager has no events.
    }
}

impl<A: App + 'static>
    Dispatch<wayland_protocols::wp::text_input::zv3::client::zwp_text_input_v3::ZwpTextInputV3, ()>
    for AppData<A>
{
    fn event(
        _state: &mut Self,
        _proxy: &wayland_protocols::wp::text_input::zv3::client::zwp_text_input_v3::ZwpTextInputV3,
        _event: wayland_protocols::wp::text_input::zv3::client::zwp_text_input_v3::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // Nothing to do with any of them yet. `enter`, `leave` and `done` are
        // bookkeeping this side does not keep — the toolkit follows its own
        // keyboard focus — and `preedit_string` and `commit_string` only
        // arrive for an *enabled* text input, which
        // [`AppContext::report_text_cursor`] deliberately never sends. When
        // the toolkit grows preedit, this is where the input method's text
        // comes in.
    }
}

impl<A: App + 'static> Dispatch<org_kde_kwin_appmenu_manager::OrgKdeKwinAppmenuManager, ()>
    for AppData<A>
{
    fn event(
        _state: &mut Self,
        _proxy: &org_kde_kwin_appmenu_manager::OrgKdeKwinAppmenuManager,
        _event: org_kde_kwin_appmenu_manager::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl<A: App + 'static> Dispatch<org_kde_kwin_appmenu::OrgKdeKwinAppmenu, ()> for AppData<A> {
    fn event(
        _state: &mut Self,
        _proxy: &org_kde_kwin_appmenu::OrgKdeKwinAppmenu,
        _event: org_kde_kwin_appmenu::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl<A: App + 'static> Dispatch<otto_text_cursor_manager_v1::OttoTextCursorManagerV1, ()>
    for AppData<A>
{
    fn event(
        _state: &mut Self,
        _proxy: &otto_text_cursor_manager_v1::OttoTextCursorManagerV1,
        _event: otto_text_cursor_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl<A: App + 'static> Dispatch<otto_text_cursor_v1::OttoTextCursorV1, ()> for AppData<A> {
    fn event(
        _state: &mut Self,
        _proxy: &otto_text_cursor_v1::OttoTextCursorV1,
        event: otto_text_cursor_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // Kept in the context rather than handed to the app: a panel asks
        // where the caret is when it is deciding where to put itself, which is
        // not when the event happens to arrive.
        let caret = match event {
            otto_text_cursor_v1::Event::Position {
                x,
                y,
                width,
                height,
            } => Some((x, y, width, height)),
            otto_text_cursor_v1::Event::Unavailable => None,
        };
        AppContext::set_text_cursor(caret);
    }
}

impl<A: App + 'static> Dispatch<otto_dock_item_v1::OttoDockItemV1, ()> for AppData<A> {
    fn event(
        _state: &mut Self,
        _proxy: &otto_dock_item_v1::OttoDockItemV1,
        _event: otto_dock_item_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

/// Each surface's `wp_fractional_scale_v1` carries the surface it is about, so
/// a preferred scale lands on that surface alone.
impl<A: App + 'static>
    Dispatch<
        wayland_protocols::wp::fractional_scale::v1::client::wp_fractional_scale_v1::WpFractionalScaleV1,
        wl_surface::WlSurface,
    > for AppData<A>
{
    fn event(
        state: &mut Self,
        _proxy: &wayland_protocols::wp::fractional_scale::v1::client::wp_fractional_scale_v1::WpFractionalScaleV1,
        event: wayland_protocols::wp::fractional_scale::v1::client::wp_fractional_scale_v1::Event,
        surface: &wl_surface::WlSurface,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use wayland_client::Proxy;
        use wayland_protocols::wp::fractional_scale::v1::client::wp_fractional_scale_v1::Event;
        if let Event::PreferredScale { scale } = event {
            if let Some(scale_120) = AppContext::note_preferred_scale_120(&surface.id(), scale) {
                tracing::debug!(
                    "surface {} preferred scale: {}",
                    surface.id(),
                    scale_120 as f64 / 120.0
                );
                state.scale_changed(surface, scale_120);
            }
        }
    }
}

impl<A: App + 'static> AppData<A> {
    /// `surface`'s scale moved to `scale_120`. The surface catches up in its
    /// next draw; the app is told so that it makes one.
    fn scale_changed(&mut self, surface: &wl_surface::WlSurface, scale_120: u32) {
        let ctx = AppContext::new(&self.context_data);
        self.app
            .on_scale_changed(&ctx, surface, scale_120 as f64 / 120.0);
    }
}

// Delegate noop for protocols we don't handle
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore wayland_client::protocol::wl_subcompositor::WlSubcompositor);
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore wayland_client::protocol::wl_subsurface::WlSubsurface);
// Regions are write-only: a client builds one, hands it to `set_input_region`
// or `set_opaque_region`, and never hears from it again.
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore wayland_client::protocol::wl_region::WlRegion);
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore ZwlrLayerShellV1);
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1);
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore XdgActivationV1);

/// A token asked for by [`AppContext::activate`]: once the compositor has
/// issued it, it is spent on the surface it was asked for.
impl<A: App + 'static> Dispatch<XdgActivationTokenV1, wl_surface::WlSurface> for AppData<A> {
    fn event(
        state: &mut Self,
        token: &XdgActivationTokenV1,
        event: xdg_activation_token_v1::Event,
        surface: &wl_surface::WlSurface,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        let xdg_activation_token_v1::Event::Done { token: issued } = event else {
            return;
        };
        if let Some(activation) = &state.context_data.xdg_activation {
            activation.activate(issued, surface);
        }
        token.destroy();
    }
}
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1);
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore wayland_protocols::wp::fractional_scale::v1::client::wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1);
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore wayland_protocols::wp::viewporter::client::wp_viewporter::WpViewporter);
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore wayland_protocols::wp::viewporter::client::wp_viewport::WpViewport);
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore ZwpPointerGesturesV1);
wayland_client::delegate_noop!(@<A: App + 'static> AppData<A>: ignore wayland_protocols::ext::background_effect::v1::client::ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1);

impl<A: App + 'static> Dispatch<ZwpPointerGesturePinchV1, ()> for AppData<A> {
    fn event(
        state: &mut Self,
        _pinch: &ZwpPointerGesturePinchV1,
        event: zwp_pointer_gesture_pinch_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        let ctx = AppContext::new(&state.context_data);
        match event {
            zwp_pointer_gesture_pinch_v1::Event::Begin { fingers, .. } => {
                state.app.on_pointer_pinch_begin(&ctx, fingers);
            }
            zwp_pointer_gesture_pinch_v1::Event::Update {
                dx,
                dy,
                scale,
                rotation,
                ..
            } => {
                state
                    .app
                    .on_pointer_pinch_update(&ctx, dx, dy, scale, rotation);
            }
            zwp_pointer_gesture_pinch_v1::Event::End { cancelled, .. } => {
                state.app.on_pointer_pinch_end(&ctx, cancelled != 0);
            }
            _ => {}
        }
    }
}

impl<A: App + 'static> Dispatch<ZwpPointerGestureHoldV1, ()> for AppData<A> {
    fn event(
        state: &mut Self,
        _hold: &ZwpPointerGestureHoldV1,
        event: zwp_pointer_gesture_hold_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        let ctx = AppContext::new(&state.context_data);
        match event {
            zwp_pointer_gesture_hold_v1::Event::Begin { fingers, .. } => {
                state.app.on_pointer_hold_begin(&ctx, fingers);
            }
            zwp_pointer_gesture_hold_v1::Event::End { cancelled, .. } => {
                state.app.on_pointer_hold_end(&ctx, cancelled != 0);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{is_close_window_key, Keysym, Modifiers};

    #[test]
    fn cmd_w_closes_however_cmd_reaches_the_client() {
        // Remapped Cmd keys arrive as Control...
        let ctrl = Modifiers {
            ctrl: true,
            ..Default::default()
        };
        assert!(is_close_window_key(Keysym::w, ctrl));

        // ...and a stock layout raises logo instead.
        let logo = Modifiers {
            logo: true,
            ..Default::default()
        };
        assert!(is_close_window_key(Keysym::w, logo));
    }

    #[test]
    fn a_bare_w_is_text() {
        assert!(!is_close_window_key(Keysym::w, Modifiers::default()));
    }

    #[test]
    fn another_modifier_is_another_shortcut() {
        let ctrl_shift = Modifiers {
            ctrl: true,
            shift: true,
            ..Default::default()
        };
        assert!(!is_close_window_key(Keysym::w, ctrl_shift));

        let ctrl_alt = Modifiers {
            ctrl: true,
            alt: true,
            ..Default::default()
        };
        assert!(!is_close_window_key(Keysym::w, ctrl_alt));
    }

    #[test]
    fn only_w() {
        let ctrl = Modifiers {
            ctrl: true,
            ..Default::default()
        };
        assert!(!is_close_window_key(Keysym::q, ctrl));
    }
}
