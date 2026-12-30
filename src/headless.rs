use std::{
    path::PathBuf,
    sync::{
        atomic::Ordering,
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use smithay::{
    backend::{allocator::dmabuf::Dmabuf, renderer::utils::RendererSurfaceState},
    input::pointer::CursorImageStatus,
    output::{Mode, Output, PhysicalProperties, Subpixel},
    reexports::{
        calloop::{
            ping::{make_ping, Ping},
            EventLoop,
        },
        wayland_server::{protocol::wl_surface, Display},
    },
    wayland::dmabuf::{DmabufGlobal, DmabufHandler, DmabufState, ImportNotifier},
};
use tracing::info;

use crate::{
    skia_renderer::SkiaTextureImage,
    state::{Backend, Otto},
};

/// The tiling tree's axis and direction types, re-exported so a test can
/// drive the tiling actions without reaching into the compositor's modules.
pub use crate::workspaces::tiling::{Axis, Direction};
/// The tiling zones a window can be snapped to, re-exported for tests and
/// external callers driving the headless compositor.
pub use crate::workspaces::TileZone;

const OUTPUT_NAME: &str = "headless";
const DEFAULT_WIDTH: i32 = 1920;
const DEFAULT_HEIGHT: i32 = 1080;

pub struct HeadlessData {
    dmabuf_state: DmabufState,
    #[allow(dead_code)]
    dmabuf_global: DmabufGlobal,
}

impl Backend for HeadlessData {
    fn seat_name(&self) -> String {
        "headless".into()
    }
    fn backend_name(&self) -> &'static str {
        "headless"
    }
    fn reset_buffers(&mut self, _output: &Output) {}
    fn early_import(&mut self, _surface: &wl_surface::WlSurface) {}
    fn texture_for_surface(&self, _surface: &RendererSurfaceState) -> Option<SkiaTextureImage> {
        None
    }
    /// No renderer, so no texture to hold; a token stands in for the buffer
    /// of a surface that has one, so a closing window fades out here the way
    /// it does on a real backend and tests can watch it.
    fn hold_surface_texture(
        &self,
        surface: &RendererSurfaceState,
    ) -> Option<Box<dyn std::any::Any + Send>> {
        surface
            .buffer()
            .map(|_| Box::new(()) as Box<dyn std::any::Any + Send>)
    }
    fn set_cursor(&mut self, _image: &CursorImageStatus) {}
    fn renderer_context(&mut self) -> Option<layers::skia::gpu::DirectContext> {
        None
    }
}

impl DmabufHandler for Otto<HeadlessData> {
    fn dmabuf_state(&mut self) -> &mut DmabufState {
        &mut self.backend_data.dmabuf_state
    }

    fn dmabuf_imported(
        &mut self,
        _global: &DmabufGlobal,
        _dmabuf: Dmabuf,
        notifier: ImportNotifier,
    ) {
        // No renderer available — always reject dmabuf imports
        notifier.failed();
    }
}

/// Configuration for the headless compositor instance.
pub struct HeadlessConfig {
    pub width: i32,
    pub height: i32,
    /// The output's scale, in place of the effective `screen_scale` setting.
    pub scale: Option<f64>,
}

impl Default for HeadlessConfig {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            scale: None,
        }
    }
}

/// Handle to a running headless compositor instance.
///
/// A closure sent to the compositor thread to run against live state. Boxed
/// because every query is a different closure, `Send` because it crosses a
/// channel, `FnOnce` because it runs once and is dropped.
type Query = Box<dyn FnOnce(&mut Otto<HeadlessData>) + Send>;

/// The compositor runs on a background thread. Use this handle to get the
/// Wayland socket name, run queries against compositor state, and stop it.
pub struct HeadlessHandle {
    pub socket_name: String,
    /// The throwaway `XDG_CONFIG_HOME` this session persists settings under.
    /// Nothing outside it is written, so a test that changes a persisted
    /// setting cannot touch the developer's own configuration.
    pub config_root: PathBuf,
    compositor_thread: Option<JoinHandle<()>>,
    running: Arc<std::sync::atomic::AtomicBool>,
    query_tx: Sender<Query>,
    /// Wakes the dispatch loop as soon as a query is queued. Without it a
    /// query waits out the loop's 16ms dispatch block, which makes `settle`
    /// — one query per simulated frame — run at wall-clock speed.
    query_ping: Ping,
    result_rx: Receiver<()>,
}

/// How long [`HeadlessHandle::start`] waits for the compositor to come up.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(30);

/// A fresh, empty directory to stand in for `$XDG_CONFIG_HOME`.
///
/// Rolled by hand rather than pulled from `tempfile`: that is a
/// dev-dependency, and this runs in the library, on the `--headless` path as
/// well as under `cargo test`.
fn isolated_config_root() -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let serial = NEXT.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!(
        "otto-headless-config-{}-{nanos}-{serial}",
        std::process::id()
    ));
    if let Err(err) = std::fs::create_dir_all(root.join("otto")) {
        tracing::warn!("Could not create the headless config directory: {err}");
    }
    root
}

/// How long [`HeadlessHandle::with_state`] waits for the dispatch loop to run
/// a closure.
const QUERY_TIMEOUT: Duration = Duration::from_secs(10);

/// How long [`HeadlessHandle::stop`] waits for the dispatch loop to wind down.
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);

impl HeadlessHandle {
    /// Start a headless compositor with the given configuration.
    ///
    /// Returns a handle once the compositor is ready to accept Wayland clients.
    pub fn start(config: HeadlessConfig) -> Self {
        // Before anything reads or writes configuration: a headless session
        // is a test session, and must not persist into `~/.config/otto`.
        let config_root = isolated_config_root();
        crate::config::use_isolated_config_root(config_root.clone());

        let (ready_tx, ready_rx) = mpsc::channel::<String>();
        let (query_tx, query_rx) = mpsc::channel::<Query>();
        let (result_tx, result_rx) = mpsc::channel::<()>();

        let running = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let running_clone = running.clone();

        let (query_ping, query_ping_source) = make_ping().expect("ping");

        let compositor_thread = thread::spawn(move || {
            run_headless_loop(
                config,
                ready_tx,
                query_rx,
                query_ping_source,
                result_tx,
                running_clone,
            );
        });

        let socket_name = match ready_rx.recv_timeout(STARTUP_TIMEOUT) {
            Ok(name) => name,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("Headless compositor did not become ready within {STARTUP_TIMEOUT:?}")
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                panic!("Compositor thread failed to start")
            }
        };

        Self {
            socket_name,
            config_root,
            compositor_thread: Some(compositor_thread),
            running,
            query_tx,
            query_ping,
            result_rx,
        }
    }

    /// Execute a closure on the compositor thread with access to the full
    /// `Otto<HeadlessData>` state. Blocks until the closure has run.
    pub fn with_state<F>(&self, f: F)
    where
        F: FnOnce(&mut Otto<HeadlessData>) + Send + 'static,
    {
        self.query_tx.send(Box::new(f)).ok();
        // Cut the dispatch block short so the query runs now rather than up
        // to 16ms from now.
        self.query_ping.ping();
        // Wait for the compositor loop to execute it. Bounded: a wait this
        // long means the loop has stopped turning and the test should fail
        // loudly rather than hang.
        if let Err(mpsc::RecvTimeoutError::Timeout) = self.result_rx.recv_timeout(QUERY_TIMEOUT) {
            panic!("Headless compositor did not run the query within {QUERY_TIMEOUT:?}");
        }
    }

    /// Whether the compositor is still running: false once something inside
    /// it (a logout, the `exit` command) has ended the session.
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Stop the compositor and join the background thread.
    pub fn stop(mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(thread) = self.compositor_thread.take() {
            // `join` has no deadline, so poll `is_finished` instead: a loop
            // that will not wind down must not take the test process with it.
            let deadline = std::time::Instant::now() + SHUTDOWN_TIMEOUT;
            while !thread.is_finished() {
                if std::time::Instant::now() >= deadline {
                    panic!("Headless compositor did not stop within {SHUTDOWN_TIMEOUT:?}");
                }
                thread::sleep(Duration::from_millis(5));
            }
            let _ = thread.join();
        }
        // The throwaway config directory goes with it. Anything a test wants
        // to read out of it must be read before `stop`.
        let _ = std::fs::remove_dir_all(&self.config_root);
    }

    /// Wait for the compositor to process events for the given duration.
    /// Useful after client operations to let the compositor catch up.
    pub fn wait(&self, duration: Duration) {
        std::thread::sleep(duration);
    }

    // ── Synthetic gesture input ──────────────────────────────────────────

    /// Simulate a 3-finger swipe begin gesture.
    pub fn swipe_begin(&self) {
        self.with_state(|state| {
            state.gesture_swipe_begin_3finger();
        });
    }

    /// Simulate a swipe gesture update with the given pixel deltas.
    pub fn swipe_update(&self, dx: f64, dy: f64) {
        self.with_state(move |state| {
            state.gesture_swipe_update(dx, dy);
        });
    }

    /// Simulate a swipe gesture ending.
    pub fn swipe_end(&self) {
        self.with_state(|state| {
            state.gesture_swipe_end(false);
        });
    }

    /// Simulate a complete swipe gesture with multiple update frames.
    /// Each element in `deltas` is a (dx, dy) frame.
    pub fn swipe(&self, deltas: &[(f64, f64)]) {
        let deltas = deltas.to_vec();
        self.with_state(move |state| {
            state.gesture_swipe_begin_3finger();
            for (dx, dy) in &deltas {
                state.gesture_swipe_update(*dx, *dy);
            }
            state.gesture_swipe_end(false);
        });
    }

    /// Simulate a 4-finger pinch begin gesture (show desktop).
    pub fn pinch_begin(&self) {
        self.with_state(|state| {
            state.gesture_pinch_begin_4finger();
        });
    }

    /// Simulate a pinch gesture update with the given scale.
    pub fn pinch_update(&self, scale: f64) {
        self.with_state(move |state| {
            state.gesture_pinch_update(scale);
        });
    }

    /// Simulate a pinch gesture ending.
    pub fn pinch_end(&self) {
        self.with_state(|state| {
            state.gesture_pinch_end();
        });
    }

    // ── State queries ────────────────────────────────────────────────────

    /// Query a value from compositor state. Returns the result synchronously.
    pub fn query<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&mut Otto<HeadlessData>) -> R + Send + 'static,
        R: Send + 'static,
    {
        let (tx, rx) = std::sync::mpsc::channel();
        self.with_state(move |state| {
            let result = f(state);
            let _ = tx.send(result);
        });
        rx.recv_timeout(QUERY_TIMEOUT)
            .expect("Failed to receive query result")
    }

    /// Get the current workspace index.
    pub fn current_workspace_index(&self) -> usize {
        self.query(|state| state.workspaces.get_current_workspace_index())
    }

    /// Check if expose mode (show all windows) is active.
    pub fn is_expose_active(&self) -> bool {
        self.query(|state| state.workspaces.get_show_all())
    }

    /// Check if expose mode is in the middle of a transition (animating).
    pub fn is_expose_transitioning(&self) -> bool {
        self.query(|state| state.workspaces.is_expose_transitioning())
    }

    /// Check if show-desktop mode is active.
    pub fn is_show_desktop_active(&self) -> bool {
        self.query(|state| state.workspaces.get_show_desktop())
    }

    /// Check if show-desktop is in the middle of a transition.
    pub fn is_show_desktop_transitioning(&self) -> bool {
        self.query(|state| state.workspaces.is_show_desktop_transitioning())
    }

    /// Get the current swipe gesture state name (for assertions).
    pub fn swipe_gesture_state(&self) -> String {
        self.query(|state| match &state.swipe_gesture {
            crate::state::SwipeGestureState::Idle => "idle".to_string(),
            crate::state::SwipeGestureState::Detecting { .. } => "detecting".to_string(),
            crate::state::SwipeGestureState::WorkspaceSwitching { .. } => {
                "workspace_switching".to_string()
            }
            crate::state::SwipeGestureState::Expose { .. } => "expose".to_string(),
        })
    }

    /// Get the number of windows across all workspaces.
    pub fn window_count(&self) -> usize {
        self.query(|state| state.workspaces.spaces_elements().count())
    }

    /// Programmatically switch to a workspace by index.
    pub fn set_workspace(&self, index: usize) {
        self.with_state(move |state| {
            state.workspaces.set_current_workspace_index(index, None);
        });
    }

    /// Point the desktop background at `path`, the way the settings app does:
    /// write the config, then apply it.
    pub fn set_background(&self, path: &str) {
        let path = path.to_string();
        crate::config::Config::update(|c| c.background_image = path);
        self.with_state(|state| {
            let _ = state.workspaces.reload_background();
        });
    }

    /// The wallpaper frame the background of workspace `position` on the
    /// first output shows, or `None` while it shows the gradient or waits
    /// for one.
    pub fn background_frame(&self, position: usize) -> Option<layers::skia::Image> {
        self.query(move |state| {
            let ows = state.workspaces.output_workspaces.values().next()?;
            match ows.workspace_views.get(position)?.background_view.content() {
                crate::workspaces::BackgroundContent::Frame(frame) => Some(frame),
                _ => None,
            }
        })
    }

    /// The configured `background_image`.
    pub fn background_image_setting(&self) -> String {
        crate::config::Config::with(|c| c.background_image.clone())
    }

    /// Output `name`'s wallpaper override as `(image, mode, color)`, if it
    /// has one.
    pub fn output_background_override(
        &self,
        name: &str,
    ) -> Option<(Option<String>, Option<String>, Option<String>)> {
        crate::config::Config::with(|c| {
            c.background_outputs
                .get(name)
                .map(|o| (o.image.clone(), o.mode.clone(), o.color.clone()))
        })
    }

    /// Toggle expose mode on/off.
    pub fn toggle_expose(&self) {
        self.with_state(|state| {
            let current = state.workspaces.get_show_all();
            if !current {
                state.canvas_enter_expose();
            }
            state.workspaces.expose_set_visible(!current);
        });
    }

    /// Get a snapshot of the scene tree (all nodes with keys, bounds, visibility).
    pub fn scene_snapshot(&self) -> layers::engine::scene::SceneSnapshot {
        self.query(|state| state.layers_engine.scene().snapshot())
    }

    /// Serialize the scene tree to pretty JSON (for debugging / golden tests).
    pub fn scene_json(&self) -> String {
        self.query(|state| {
            state
                .layers_engine
                .scene()
                .serialize_state_pretty()
                .unwrap_or_default()
        })
    }

    /// Find a layer by its key and return whether it is hidden.
    /// Returns `None` if no layer with that key exists.
    pub fn is_layer_hidden(&self, key: &str) -> Option<bool> {
        let key = key.to_string();
        self.query(move |state| {
            state
                .layers_engine
                .find_layer_by_key(&key)
                .map(|l| l.hidden())
        })
    }

    /// Find a layer by its key and return its opacity from the scene snapshot.
    /// Returns `None` if no layer with that key exists.
    pub fn layer_opacity(&self, key: &str) -> Option<f32> {
        let key = key.to_string();
        self.query(move |state| {
            let snapshot = state.layers_engine.scene().snapshot();
            find_node_by_key(&snapshot.nodes, &key).map(|n| n.opacity)
        })
    }

    // ── Drag and drop ────────────────────────────────────────────────────

    /// How many layers hang under the drag-icon view right now.
    ///
    /// One drag's icon is one layer (plus one per subsurface). Between drags
    /// there should be none: anything still here is a picture the next drag
    /// would show behind its own.
    pub fn dnd_icon_layer_count(&self) -> usize {
        self.query(|state| state.workspaces.dnd_view.content_layer.children().len())
    }

    /// How many drag-icon surfaces the compositor is still tracking for the
    /// sweep. Grows during a drag and is emptied by the next one.
    pub fn dnd_tracked_layer_count(&self) -> usize {
        self.query(|state| state.dnd_layer_ids.len())
    }

    /// How many surfaces the compositor is holding a scene layer for.
    ///
    /// The blunt instrument a leak hunt wants: it counts every surface layer
    /// in the compositor, so anything a drag creates and fails to take down
    /// shows up here whether or not the drag view is where it was left.
    pub fn surface_layer_count(&self) -> usize {
        self.query(|state| state.surface_layers.len())
    }

    /// How many nodes the scene graph holds, all told. Catches a layer that
    /// was dropped from the compositor's own map but never taken out of the
    /// scene — which looks like nothing until it is drawn again.
    pub fn scene_node_count(&self) -> usize {
        self.query(|state| state.layers_engine.scene().snapshot().nodes.len())
    }

    /// Whether a drag icon is currently being carried.
    pub fn dnd_icon_present(&self) -> bool {
        self.query(|state| state.dnd_icon.is_some())
    }

    /// Check whether any layer is currently animating (scene has pending damage).
    pub fn scene_has_damage(&self) -> bool {
        self.query(|state| state.scene_element.update())
    }

    /// Advance the scene graph by one frame with the given delta time (seconds).
    /// Returns true if the frame produced damage (i.e. animations are still running).
    pub fn tick(&self, dt: f32) -> bool {
        self.query(move |state| state.layers_engine.update(dt))
    }

    /// Run the scene graph at 60fps until it is at rest, or `max_frames` is
    /// reached. Returns the number of frames that had damage.
    ///
    /// Advances the engine by 16ms per frame. The compositor loop ticks the
    /// same engine on wall-clock time between these frames, so a frame here
    /// can find nothing left to do because the loop's own tick just finished
    /// the animation, while its follow-up (an `on_finish` that goes through
    /// the event loop, say) is still queued. At rest therefore means two
    /// frames in a row with no damage and no pending transaction, with a
    /// turn of the loop between them to dispatch whatever was queued.
    ///
    /// The dock and the app switcher follow the workspace model from a task
    /// that wakes on a wall-clock timer, so a window mapped just before this
    /// call reaches their scene up to half a second later. The scene is not
    /// at rest while either still owes a redraw; those frames wait a little
    /// real time for the task to run. A wallpaper still rendering on its
    /// thread holds the scene off rest the same way.
    pub fn settle(&self, max_frames: usize) -> usize {
        const DT: f32 = 1.0 / 60.0;
        let mut frames_with_damage = 0;
        let mut quiet_frames = 0;
        for _ in 0..max_frames {
            let (has_damage, busy, feeds_behind) = self.query(move |state| {
                let has_damage = state.layers_engine.update(DT);
                let workspaces = &state.workspaces;
                (
                    has_damage,
                    state.layers_engine.pending_transactions_count() > 0,
                    workspaces.dock.model_feed.is_behind()
                        || workspaces.app_switcher.model_feed.is_behind()
                        || workspaces.wallpapers_pending(),
                )
            });
            if has_damage {
                frames_with_damage += 1;
                quiet_frames = 0;
            } else if feeds_behind {
                quiet_frames = 0;
                thread::sleep(Duration::from_secs_f32(DT));
            } else if busy {
                quiet_frames = 0;
            } else {
                quiet_frames += 1;
                if quiet_frames == 2 {
                    break;
                }
            }
        }
        frames_with_damage
    }

    // ── Synthetic pointer input ──────────────────────────────────────────

    /// Move the pointer to an absolute position (logical pixels).
    pub fn pointer_move(&self, x: f64, y: f64) {
        self.with_state(move |state| {
            state.synthetic_pointer_move(x, y);
        });
    }

    /// Simulate a left-button click (press + release) at the current pointer position.
    pub fn pointer_click(&self) {
        self.with_state(|state| {
            state.synthetic_pointer_button(true);
            state.synthetic_pointer_button(false);
        });
    }

    /// Press (`pressed`) or release the key with evdev code `code` through
    /// the same path a real keyboard's key takes: shortcuts, the lock
    /// screen, modal layers, grabs.
    pub fn key(&self, code: u32, pressed: bool) {
        self.with_state(move |state| {
            let key_state = if pressed {
                smithay::backend::input::KeyState::Pressed
            } else {
                smithay::backend::input::KeyState::Released
            };
            // xkb keycodes are evdev codes plus 8.
            let _ = state.keycode_to_action(
                (code + 8).into(),
                key_state,
                smithay::backend::input::InputTime::from_millis(0),
            );
        });
    }

    /// Press or release the key with evdev code `code` as [`Self::key`]
    /// does, then run what Otto made of it, as the backends' keyboard
    /// dispatchers do.
    pub fn key_dispatched(&self, code: u32, pressed: bool) {
        self.with_state(move |state| {
            let key_state = if pressed {
                smithay::backend::input::KeyState::Pressed
            } else {
                smithay::backend::input::KeyState::Released
            };
            let action = state.keycode_to_action(
                (code + 8).into(),
                key_state,
                smithay::backend::input::InputTime::from_millis(0),
            );
            let _ = state.dispatch_key_action(action);
        });
    }

    /// Scroll vertically by `amount` (logical pixels, finger source) at the
    /// current pointer position, delivered to the pointer's focus.
    pub fn pointer_scroll(&self, amount: f64) {
        self.with_state(move |state| {
            use smithay::backend::input::{Axis, AxisSource};
            use smithay::input::pointer::AxisFrame;
            let frame = AxisFrame::new(smithay::backend::input::InputTime::from_millis(0))
                .source(AxisSource::Finger)
                .value(Axis::Vertical, amount);
            let pointer = state.pointer.clone();
            pointer.axis(state, frame);
            pointer.frame(state);
        });
    }

    /// Press the left button at the current pointer position.
    pub fn pointer_press(&self) {
        self.with_state(|state| {
            state.synthetic_pointer_button(true);
        });
    }

    /// Release the left button at the current pointer position.
    pub fn pointer_release(&self) {
        self.with_state(|state| {
            state.synthetic_pointer_button(false);
        });
    }

    /// Click, and report `(workspace content hidden, mirrors_active)` the
    /// instant the click has been handled — sampled inside the same state
    /// callback, so no frame can run in between.
    ///
    /// Clicking a window dismisses show desktop, and the mirrors fly back
    /// before the real windows take over again. Both must still hold here.
    /// `hidden` false means the scene swapped on the click frame; and since
    /// plane subtrees ignore ancestor visibility, `mirrors_active` false means
    /// the render paths push the real windows plane back regardless of what
    /// the scene says. Either way the windows snap home and the exit animation
    /// is never seen.
    pub fn click_and_sample_show_desktop_exit(&self) -> (bool, bool) {
        self.query(|state| {
            state.synthetic_pointer_button(true);
            state.synthetic_pointer_button(false);
            let hidden = state
                .workspaces
                .output_workspaces
                .values()
                .all(|ows| ows.workspaces_layer.hidden());
            (hidden, state.workspaces.mirrors_active())
        })
    }

    /// Return the title of the currently hovered window in expose, if any.
    pub fn expose_selected_title(&self) -> Option<String> {
        self.query(|state| {
            let ws_index = state.workspaces.get_current_workspace_index();
            let workspace = state.workspaces.get_workspace_at(ws_index)?;
            let selector_state = workspace.window_selector_view.view.get_state();
            let index = selector_state.current_selection?;
            Some(selector_state.rects.get(index)?.window_title.clone())
        })
    }

    /// Return the expose window rects for the current workspace: (title, x, y, w, h)
    /// in physical pixels (same coordinate space as the window selector).
    pub fn expose_window_rects(&self) -> Vec<(String, f32, f32, f32, f32)> {
        self.query(|state| {
            let ws_index = state.workspaces.get_current_workspace_index();
            let Some(workspace) = state.workspaces.get_workspace_at(ws_index) else {
                return Vec::new();
            };
            let selector_state = workspace.window_selector_view.view.get_state();
            selector_state
                .rects
                .iter()
                .map(|r| (r.window_title.clone(), r.x, r.y, r.w, r.h))
                .collect()
        })
    }

    /// Where the window with this title sits on screen, in logical pixels:
    /// `(x, y, width, height)`. `None` if no such window is mapped.
    pub fn window_logical_geometry(&self, title: &str) -> Option<(i32, i32, i32, i32)> {
        let title = title.to_string();
        self.query(move |state| {
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()?;
            let geometry = state.workspaces.element_geometry(&window)?;
            Some((
                geometry.loc.x,
                geometry.loc.y,
                geometry.size.w,
                geometry.size.h,
            ))
        })
    }

    /// Logical-pixel geometry of the mapped window with this title, as the
    /// space knows it. `None` if no such window is mapped.
    pub fn window_logical_size(&self, title: &str) -> Option<(i32, i32)> {
        let title = title.to_string();
        self.query(move |state| {
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)?;
            let size = smithay::desktop::space::SpaceElement::geometry(window).size;
            Some((size.w, size.h))
        })
    }

    // ── Windows, stacking and the switchers ──────────────────────────────

    /// Titles of the current workspace's windows, bottom of the stack first.
    pub fn window_stack_titles(&self) -> Vec<String> {
        self.query(|state| {
            let index = state.workspaces.get_current_workspace_index();
            let Some(workspace) = state.workspaces.get_workspace_at(index) else {
                return Vec::new();
            };
            let ids = workspace.windows_list.read().unwrap().clone();
            ids.iter()
                .filter_map(|id| state.workspaces.windows_map.get(id))
                .map(|w| w.xdg_title())
                .collect()
        })
    }

    /// Titles of the current workspace's windows in its smithay space, bottom
    /// first. The space is what the plane picker walks, so it has to agree
    /// with [`Self::window_stack_titles`], the order the scene draws in.
    pub fn space_stack_titles(&self) -> Vec<String> {
        self.query(|state| {
            let Some(ows) = state.workspaces.output_workspaces.get(OUTPUT_NAME) else {
                return Vec::new();
            };
            ows.spaces
                .get(ows.current_workspace)
                .map(|space| space.elements().map(|w| w.xdg_title()).collect())
                .unwrap_or_default()
        })
    }

    /// Index of the workspace holding the window with this title, on the
    /// headless output.
    pub fn window_workspace_index(&self, title: &str) -> Option<usize> {
        let title = title.to_string();
        self.query(move |state| {
            let ows = state.workspaces.output_workspaces.get(OUTPUT_NAME)?;
            ows.spaces
                .iter()
                .position(|space| space.elements().any(|w| w.xdg_title() == title))
        })
    }

    /// Whether a change to the dock's reserved band has yet to reach the
    /// windows: queued by the dock, or waiting for the dock to come to rest.
    pub fn dock_refit_pending(&self) -> bool {
        self.query(|state| {
            state.dock_refit_pending || state.workspaces.dock.reserved_change_queued()
        })
    }

    /// Title of the topmost non-minimized window on the current workspace.
    pub fn top_window_title(&self) -> Option<String> {
        self.query(|state| {
            let index = state.workspaces.get_current_workspace_index();
            let id = state.workspaces.get_top_window_of_workspace(index)?;
            state.workspaces.windows_map.get(&id).map(|w| w.xdg_title())
        })
    }

    /// Move the window with this title to another workspace on its own output.
    pub fn move_window_to_workspace(&self, title: &str, workspace_index: usize) {
        let title = title.to_string();
        self.with_state(move |state| {
            let Some(window) = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()
            else {
                return;
            };
            state
                .workspaces
                .move_window_to_workspace(&window, workspace_index, (0, 0));
        });
    }

    /// `(workspace index, window count)` behind each workspace-selector
    /// preview, for the output the selector belongs to.
    pub fn workspace_preview_window_counts(&self) -> Vec<(usize, usize)> {
        self.query(|state| {
            state
                .workspaces
                .output_selector(OUTPUT_NAME)
                .map(|selector| selector.preview_window_counts())
                .unwrap_or_default()
        })
    }

    // ── Tiling and maximize ──────────────────────────────────────────────

    /// Give keyboard focus to the window with this title, so the shortcut
    /// entry points (which act on the focused window) have a target.
    pub fn focus_window(&self, title: &str) {
        let title = title.to_string();
        self.with_state(move |state| {
            let Some(window) = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()
            else {
                return;
            };
            state.set_keyboard_focus_on_window(&window);
        });
    }

    /// Send `title` to the dock, as its minimize button would.
    pub fn minimize_window(&self, title: &str) {
        let title = title.to_string();
        self.with_state(move |state| {
            let Some(window) = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()
            else {
                return;
            };
            state.workspaces.minimize_window(&window);
        });
    }

    /// Bring `title` back from the dock, as clicking its dock icon would.
    pub fn unminimize_window(&self, title: &str) {
        let title = title.to_string();
        self.with_state(move |state| {
            let Some(id) = state
                .workspaces
                .windows_map
                .iter()
                .find(|(_, w)| w.xdg_title() == title)
                .map(|(id, _)| id.clone())
            else {
                return;
            };
            state.workspaces.unminimize_window(&id);
        });
    }

    /// Title of the window that currently holds the seat's keyboard focus.
    pub fn focused_window_title(&self) -> Option<String> {
        self.query(|state| {
            let keyboard = state.seat.get_keyboard()?;
            match keyboard.current_focus()? {
                crate::focus::KeyboardFocusTarget::Window(w) => Some(w.xdg_title()),
                _ => None,
            }
        })
    }

    /// Namespace of the layer-shell surface that currently holds the seat's
    /// keyboard focus, if a layer surface holds it at all.
    pub fn focused_layer_namespace(&self) -> Option<String> {
        self.query(|state| {
            let keyboard = state.seat.get_keyboard()?;
            match keyboard.current_focus()? {
                crate::focus::KeyboardFocusTarget::LayerSurface(layer) => {
                    use smithay::reexports::wayland_server::Resource;
                    state
                        .layer_surfaces
                        .get(&layer.wl_surface().id())
                        .map(|s| s.namespace().to_string())
                }
                _ => None,
            }
        })
    }

    /// Fullscreen the window with this title through the same xdg-shell entry
    /// point a client's `set_fullscreen` request lands on.
    pub fn fullscreen_window(&self, title: &str) {
        let title = title.to_string();
        self.with_state(move |state| {
            use smithay::wayland::shell::xdg::XdgShellHandler;
            let Some(toplevel) = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .and_then(|w| w.toplevel().cloned())
            else {
                return;
            };
            state.fullscreen_request(toplevel, None);
        });
    }

    /// Is the window with this title fullscreen?
    pub fn window_is_fullscreen(&self, title: &str) -> bool {
        let title = title.to_string();
        self.query(move |state| {
            state
                .workspaces
                .spaces_elements()
                .any(|w| w.xdg_title() == title && w.is_fullscreen())
        })
    }

    /// Fire the tile shortcut for `zone` at the focused window — the same
    /// entry point the `TileWindowLeft` / `TileWindowRight` bindings use,
    /// toggle semantics included.
    pub fn tile_focused(&self, zone: crate::workspaces::TileZone) {
        self.with_state(move |state| {
            state.tile_focused_window(zone);
        });
    }

    /// Fire the maximize toggle at the focused window.
    pub fn toggle_maximize_focused(&self) {
        self.with_state(|state| {
            state.toggle_maximize_focused_window();
        });
    }

    /// The zone this window is snapped to, if any.
    pub fn window_tiled_zone(&self, title: &str) -> Option<crate::workspaces::TileZone> {
        let title = title.to_string();
        self.query(move |state| {
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()?;
            state
                .workspaces
                .get_window_view(&window.id())
                .and_then(|view| view.tiled_zone)
        })
    }

    /// The floating rect this window would be restored to — what untiling
    /// and unmaximizing aim at. `(x, y, width, height)` in logical pixels.
    pub fn window_floating_rect(&self, title: &str) -> Option<(i32, i32, i32, i32)> {
        let title = title.to_string();
        self.query(move |state| {
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()?;
            let rect = state
                .workspaces
                .get_window_view(&window.id())?
                .unmaximised_rect;
            Some((rect.loc.x, rect.loc.y, rect.size.w, rect.size.h))
        })
    }

    /// The size the client of `title` was last configured with, in logical
    /// pixels — the cell minus whatever its titlebar takes.
    pub fn window_client_size(&self, title: &str) -> Option<(i32, i32)> {
        let title = title.to_string();
        self.query(move |state| {
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()?;
            let toplevel = window.toplevel()?.clone();
            let size = toplevel.with_pending_state(|state| state.size)?;
            Some((size.w, size.h))
        })
    }

    /// Height of the server-side titlebar `title` is wearing, in logical
    /// pixels: the floating bar, a tile's minimal one, or none.
    pub fn window_decoration_height(&self, title: &str) -> Option<i32> {
        let title = title.to_string();
        self.query(move |state| {
            state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .map(|w| w.decoration_height())
        })
    }

    /// Set one setting exactly the way the Settings app does: through the
    /// schema, the running configuration, `apply_live` and the persist step,
    /// with the same refusals.
    ///
    /// Everything a test could reach for instead — writing `Config` and
    /// calling the reconcile helper by hand — skips the very steps a live
    /// setting can fail in, so a setting that is marked live and does nothing
    /// still looks fine. Returns the error the app would have printed.
    pub fn set_setting(
        &self,
        id: &str,
        value: crate::settings::value::SettingValue,
    ) -> Result<(), String> {
        let id = id.to_string();
        self.query(move |state| {
            crate::settings::set(state, &id, value)
                .map(|_| ())
                .map_err(|err| err.to_string())
        })
    }

    /// What the running configuration holds for `id`, read back through the
    /// schema exactly as the Settings app reads it.
    pub fn setting_value(&self, id: &str) -> Option<crate::settings::value::SettingValue> {
        let id = id.to_string();
        self.query(move |_state| crate::settings::value_of(&id))
    }

    /// Change `[tiling] decoration` the way the settings app does, and let it
    /// reach the windows already on screen.
    pub fn set_tiling_decoration(&self, decoration: &str) {
        let decoration = decoration.to_string();
        self.with_state(move |state| {
            crate::config::Config::update(|config| {
                config.tiling.decoration = decoration.clone();
            });
            state.refresh_tiling_decorations();
        });
    }

    // ── The tiling tree ──────────────────────────────────────────────────

    /// Toggle the current workspace between floating and tiling — the
    /// `TilingToggle` shortcut's entry point.
    pub fn toggle_tiling(&self) {
        self.with_state(|state| {
            state.handle_tiling_toggle();
        });
    }

    /// Does the current workspace on the headless output tile?
    pub fn workspace_tiling_enabled(&self) -> bool {
        self.query(|state| {
            let Some(output) = headless_output(state) else {
                return false;
            };
            state.workspaces.output_tiles(&output)
        })
    }

    /// Titles of the windows in the current workspace's tree, in layout order
    /// (left to right, top to bottom).
    pub fn tiling_tree_leaves(&self) -> Vec<String> {
        self.query(|state| {
            let Some(output) = headless_output(state) else {
                return Vec::new();
            };
            let Some(workspace) = state.workspaces.current_tiling_workspace(&output) else {
                return Vec::new();
            };
            let leaves = workspace.tiling.read().unwrap().tree.leaves();
            leaves
                .iter()
                .filter_map(|id| state.workspaces.windows_map.get(id))
                .map(|w| w.xdg_title())
                .collect()
        })
    }

    /// The cells the current workspace's tree resolves to, in layout order:
    /// `(title, (x, y, width, height))` in logical pixels. This is the layout
    /// truth — what the clients are configured with — rather than what the
    /// windows have drawn so far.
    pub fn tiling_cell_rects(&self) -> Vec<(String, (i32, i32, i32, i32))> {
        self.query(|state| {
            let Some(output) = headless_output(state) else {
                return Vec::new();
            };
            let Some(workspace) = state.workspaces.current_tiling_workspace(&output) else {
                return Vec::new();
            };
            state.recalculate_exclusive_zones(&output);
            let zone = state.usable_zone(&output);
            let area = crate::workspaces::tiling::Rect::new(
                zone.loc.x,
                zone.loc.y,
                zone.size.w,
                zone.size.h,
            );
            let tree = workspace.tiling.read().unwrap();
            let gaps = crate::config::Config::with(|c| tree.effective_gaps(&c.tiling));
            crate::workspaces::tiling::layout::resolve(&tree.tree, area, gaps)
                .into_iter()
                .filter_map(|(id, rect)| {
                    let title = state.workspaces.windows_map.get(&id)?.xdg_title();
                    Some((title, (rect.x, rect.y, rect.w, rect.h)))
                })
                .collect()
        })
    }

    /// Move focus to the neighbouring tile in `direction`.
    pub fn tiling_focus(&self, direction: Direction) {
        self.with_state(move |state| {
            state.handle_tiling_focus(direction);
        });
    }

    /// Move the focused tile through the tree in `direction`.
    pub fn tiling_move(&self, direction: Direction) {
        self.with_state(move |state| {
            state.handle_tiling_move(direction);
        });
    }

    /// Arm the next insertion to split the focused cell along `axis`.
    pub fn tiling_split(&self, axis: Axis) {
        self.with_state(move |state| {
            state.handle_tiling_split(axis);
        });
    }

    /// Grow or shrink the focused cell along `axis` by one resize step.
    pub fn tiling_resize(&self, axis: Axis, grow: bool) {
        self.with_state(move |state| {
            state.handle_tiling_resize(axis, grow);
        });
    }

    // ── Pointer drags on a tile ──────────────────────────────────────────
    //
    // The grab entry points, called with logical pointer positions, rather
    // than synthesised input: a test then does not have to reason about
    // pointer focus or the drag threshold to exercise the tree edits.

    /// Detach this window from its tree, the way a titlebar drag past the
    /// threshold does.
    pub fn tiling_drag_begin(&self, title: &str) {
        let title = title.to_string();
        self.with_state(move |state| {
            let Some(window) = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()
            else {
                return;
            };
            state.tiling_drag_begin(&window);
        });
    }

    /// Move a detached window's drag to a logical point, arming the slot it
    /// would land in.
    pub fn tiling_drag_motion(&self, x: f64, y: f64) {
        self.with_state(move |state| {
            state.tiling_drag_motion(x, y);
        });
    }

    /// Let go at a logical point.
    pub fn tiling_drag_drop(&self, x: f64, y: f64) {
        self.with_state(move |state| {
            state.tiling_drag_drop(x, y);
        });
    }

    /// Escape mid-drag.
    pub fn tiling_drag_cancel(&self) {
        self.with_state(|state| {
            state.tiling_drag_cancel();
        });
    }

    /// Is a drag out of a tree in flight?
    pub fn tiling_drag_active(&self) -> bool {
        self.query(|state| state.tiling_drag_is_active())
    }

    /// The slot overlay's rectangle in logical pixels, or `None` while it is
    /// hidden.
    pub fn tiling_drag_preview(&self) -> Option<(i32, i32, i32, i32)> {
        self.query(|state| {
            if !state.workspaces.tiling_overlay.is_visible() {
                return None;
            }
            let output = headless_output(state)?;
            let scale = output.current_scale().fractional_scale() as f32;
            let layer = &state.workspaces.tiling_overlay.preview_layer;
            let position = layer.render_position();
            let size = layer.render_size();
            Some((
                (position.x / scale).round() as i32,
                (position.y / scale).round() as i32,
                (size.x / scale).round() as i32,
                (size.y / scale).round() as i32,
            ))
        })
    }

    /// Drag `title`'s `edge` — "left", "right", "top", "bottom" or a corner
    /// like "bottom-right" — to the logical point `(x, y)`.
    ///
    /// Returns false when the edge has no split under it, which is what an
    /// outer edge of the tree does.
    pub fn tiling_resize_drag(&self, title: &str, edge: &str, x: f64, y: f64) -> bool {
        let title = title.to_string();
        let edge = edge.to_string();
        let started = self.query(move |state| {
            let Some(window) = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()
            else {
                return false;
            };
            let Some(edges) = resize_edges_from_name(&edge) else {
                return false;
            };
            state.tiling_resize_begin(&window, edges) == crate::shell::TilingResizeStart::Started
        });
        if !started {
            return false;
        }
        self.with_state(move |state| {
            state.tiling_resize_to(x, y);
            state.tiling_resize_end();
        });
        self.settle(400);
        true
    }

    // ── The command language ─────────────────────────────────────────────

    /// Run an i3-syntax command string, exactly as the D-Bus `RunCommand`
    /// method and `otto-msg` do. One result per `;`-separated command:
    /// `Ok(())`, or the message a caller would be shown.
    pub fn run_command(&self, text: &str) -> Vec<Result<(), String>> {
        let text = text.to_string();
        self.query(move |state| state.run_command(&text))
    }

    /// `GetTree`: the whole tree in i3's node shape.
    pub fn tree_json(&self) -> serde_json::Value {
        self.query(|state| state.tree_json())
    }

    /// `GetWorkspaces`, in i3's shape.
    pub fn workspaces_json(&self) -> serde_json::Value {
        self.query(|state| state.workspaces_json())
    }

    /// `GetOutputs`, in i3's shape.
    pub fn outputs_json(&self) -> serde_json::Value {
        self.query(|state| state.outputs_json())
    }

    /// `org.otto.Compositor.DebugInfo`: version, backend, renderer, outputs.
    pub fn debug_info_json(&self) -> serde_json::Value {
        self.query(|state| state.debug_info_json())
    }

    /// `GetInputs`, in sway's shape: the keyboard and its layouts.
    pub fn inputs_json(&self) -> serde_json::Value {
        self.query(|state| state.inputs_json())
    }

    /// Plug in a second `width`×`height` output at `(x, y)` in the global
    /// layout, at the headless output's scale.
    pub fn add_output(&self, name: &str, width: i32, height: i32, x: i32, y: i32) {
        let name = name.to_string();
        self.with_state(move |state| {
            let mode = Mode {
                size: (width, height).into(),
                refresh: 60_000,
            };
            let output = Output::new(
                name,
                PhysicalProperties {
                    size: (0, 0).into(),
                    subpixel: Subpixel::Unknown,
                    make: "Otto".into(),
                    model: "Headless".into(),
                    serial_number: "1".into(),
                },
            );
            let _global = output.create_global::<Otto<HeadlessData>>(&state.display_handle);
            let scale = crate::config::Config::with(|c| c.screen_scale);
            output.change_current_state(
                Some(mode),
                None,
                Some(smithay::output::Scale::Fractional(scale)),
                Some((x, y).into()),
            );
            output.set_preferred(mode);
            state.workspaces.map_output(&output, (x, y));
        });
    }

    /// Namespace of the layer-shell surface the pointer would hit at the
    /// global logical point `(x, y)`, if it would hit one.
    pub fn layer_namespace_under(&self, x: f64, y: f64) -> Option<String> {
        self.query(move |state| {
            use smithay::reexports::wayland_server::Resource;
            let (target, _) = state.surface_under((x, y).into())?;
            let crate::focus::PointerFocusTarget::WlSurface(surface) = target else {
                return None;
            };
            let root = smithay::wayland::compositor::get_parent(&surface).unwrap_or(surface);
            state
                .layer_surfaces
                .get(&root.id())
                .map(|s| s.namespace().to_string())
        })
    }

    /// The gap override on the current workspace, if it has one:
    /// `(inner, outer)`.
    pub fn workspace_gap_override(&self) -> Option<(i32, i32)> {
        self.query(|state| {
            let output = headless_output(state)?;
            let workspace = state.workspaces.current_tiling_workspace(&output)?;
            let gaps = workspace.tiling.read().ok()?.gaps?;
            Some((gaps.inner, gaps.outer))
        })
    }

    /// The area a maximized window fills on the headless output — output
    /// geometry minus exclusive zones and the dock. `(x, y, width, height)`.
    pub fn usable_zone(&self) -> (i32, i32, i32, i32) {
        self.query(|state| {
            let output = state
                .workspaces
                .outputs()
                .find(|o| o.name() == OUTPUT_NAME)
                .cloned()
                .expect("headless output");
            state.recalculate_exclusive_zones(&output);
            let zone = state.usable_zone(&output);
            (zone.loc.x, zone.loc.y, zone.size.w, zone.size.h)
        })
    }

    /// Park the window with this title at a known spot, so a test has a
    /// floating position that no tiling zone would land on by accident.
    pub fn move_window(&self, title: &str, x: i32, y: i32) {
        let title = title.to_string();
        self.with_state(move |state| {
            let Some(window) = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()
            else {
                return;
            };
            state.workspaces.map_window(&window, (x, y), true, None);
        });
    }

    /// Give this window Otto's server-side titlebar, as a client binding
    /// `xdg-decoration` and asking for `ServerSide` would. `TestClient` does
    /// not speak the protocol, and a window with no bar has nothing to
    /// double-click.
    pub fn decorate_window(&self, title: &str) {
        let title = title.to_string();
        self.with_state(move |state| {
            let Some(surface) = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .and_then(|w| w.toplevel())
                .map(|t| t.wl_surface().clone())
            else {
                return;
            };
            state.set_surface_decorated(&surface, true);
        });
    }

    /// Double-click the middle of this window's titlebar, the gesture that
    /// zooms a window. Drives the real decoration hit-testing.
    pub fn double_click_titlebar(&self, title: &str) {
        let Some((x, y, w, _)) = self.window_logical_geometry(title) else {
            return;
        };
        let title_owned = title.to_string();
        let decoration_height = self.query(move |state| {
            state
                .workspaces
                .spaces_elements()
                .find(|win| win.xdg_title() == title_owned)
                .map(|win| win.decoration_height())
                .unwrap_or(0)
        });
        // Middle of the bar, clear of the window controls on the left.
        assert!(
            decoration_height > 0,
            "window {title} has no titlebar to double-click"
        );
        let point = ((x + w / 2) as f64, (y + decoration_height / 2) as f64);
        // Both clicks in ONE visit to the compositor thread: a round-trip
        // through this channel costs ~250ms, and two of them would push the
        // second press past the 400ms double-click window.
        self.with_state(move |state| {
            state.synthetic_pointer_move(point.0, point.1);
            for _ in 0..2 {
                state.synthetic_pointer_button_inner(true, false);
                state.synthetic_pointer_button_inner(false, false);
            }
        });
    }

    /// Mark this window as direct-scanned-out, the way the DRM backend does
    /// when it promotes a window's buffer to a KMS plane. The commit path
    /// takes a different branch for a promoted window — no scene import — and
    /// this is the only way a headless test can reach it.
    pub fn set_window_scanned_out(&self, title: &str, scanned_out: bool) {
        let title = title.to_string();
        self.with_state(move |state| {
            if let Some(window) = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
            {
                window.set_scanned_out(scanned_out);
            }
        });
    }

    /// The reverse: `xdg_toplevel.unset_fullscreen`.
    pub fn unfullscreen_window(&self, title: &str) {
        let title = title.to_string();
        self.with_state(move |state| {
            use smithay::wayland::shell::xdg::XdgShellHandler;
            let Some(toplevel) = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .and_then(|w| w.toplevel())
                .cloned()
            else {
                return;
            };
            state.unfullscreen_request(toplevel);
        });
    }

    /// The cursor Otto would draw right now, as
    /// `(kind, width_px, height_px, centre_pixel_rgba)`.
    ///
    /// `kind` is `"named:<icon>"` for a cursor Otto draws from the theme —
    /// what a client using the cursor-shape protocol gets — `"surface"` for a
    /// bitmap the client uploaded itself, and `"hidden"` for no cursor. The
    /// size is in physical pixels, so it compares directly against
    /// `cursor_size * scale`. The centre pixel says which theme the art came
    /// out of, which size alone cannot: rescaled art from the wrong theme is
    /// the right size and still the wrong cursor.
    pub fn cursor_render_state(&self) -> (String, u32, u32, [u8; 4]) {
        self.query(move |state| {
            let scale = state
                .workspaces
                .outputs()
                .next()
                .map(|o| o.current_scale().integer_scale())
                .unwrap_or(1);

            match state.cursor_manager.get_render_cursor(scale) {
                crate::cursor::RenderCursor::Hidden => ("hidden".to_string(), 0, 0, [0; 4]),
                crate::cursor::RenderCursor::Surface { .. } => {
                    ("surface".to_string(), 0, 0, [0; 4])
                }
                crate::cursor::RenderCursor::Named { icon, cursor, .. } => {
                    let (_, image) = cursor.frame(0);
                    let centre = ((image.height / 2) * image.width + image.width / 2) as usize * 4;
                    let pixel = image
                        .pixels_rgba
                        .get(centre..centre + 4)
                        .map(|p| [p[0], p[1], p[2], p[3]])
                        .unwrap_or([0; 4]);
                    (
                        format!("named:{}", icon.name()),
                        image.width,
                        image.height,
                        pixel,
                    )
                }
            }
        })
    }

    /// Switch the compositor to `theme` at `size` logical pixels, the way the
    /// settings app does at runtime, and return the physical size every cursor
    /// it draws should then come out at.
    ///
    /// Tests use this to run against a theme they planted themselves, rather
    /// than whichever one the machine happens to have installed.
    pub fn use_cursor_theme(&self, theme: &str, size: u32) -> u32 {
        let theme = theme.to_string();
        self.query(move |state| {
            state
                .cursor_manager
                .reload(&theme, size.clamp(1, 255) as u8);
            state.cursor_texture_cache.clear();
            let scale = state
                .workspaces
                .outputs()
                .next()
                .map(|o| o.current_scale().integer_scale())
                .unwrap_or(1);
            size * scale as u32
        })
    }

    /// Whether Otto currently draws a titlebar for this window — the window
    /// state, not the scene.
    pub fn window_is_decorated(&self, title: &str) -> bool {
        let title = title.to_string();
        self.query(move |state| {
            state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .map(|w| w.is_decorated())
                .unwrap_or(false)
        })
    }

    /// Whether the window's chrome layers are visible in the scene:
    /// `(titlebar, shadow)`. `None` when the window has no view.
    pub fn window_chrome_visible(&self, title: &str) -> Option<(bool, bool)> {
        let title = title.to_string();
        self.query(move |state| {
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()?;
            state
                .workspaces
                .get_window_view(&window.id())
                .map(|view| (!view.decoration_layer.hidden(), !view.shadow_layer.hidden()))
        })
    }

    /// Width of the server-side titlebar as the scene has it, in logical
    /// points — what the bar is actually drawn at, not what the window
    /// geometry says it should be.
    pub fn window_decoration_width(&self, title: &str) -> Option<f32> {
        let title = title.to_string();
        self.query(move |state| {
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()?;
            state
                .workspaces
                .get_window_view(&window.id())
                .map(|view| view.decoration_state().width)
        })
    }

    /// Whether the server-side titlebar is drawn in its focused look — the
    /// state the bar's view was last given, which is what it is painted and
    /// its material chosen from. `None` when the window has no view.
    pub fn window_decoration_active(&self, title: &str) -> Option<bool> {
        let title = title.to_string();
        self.query(move |state| {
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()?;
            state
                .workspaces
                .get_window_view(&window.id())
                .map(|view| view.decoration_state().active)
        })
    }

    /// The headless output's fractional scale. Comes from the effective
    /// `screen_scale` setting, so a test whose expectation depends on the
    /// physical pixel grid has to derive it rather than assume 1.0.
    pub fn output_scale(&self) -> f64 {
        self.query(|state| {
            state
                .workspaces
                .outputs()
                .find(|o| o.name() == OUTPUT_NAME)
                .map(|o| o.current_scale().fractional_scale())
                .unwrap_or(1.0)
        })
    }

    /// Where the visible popups are drawn, in logical points, as
    /// `(x, y, width, height)`.
    pub fn popup_logical_rects(&self) -> Vec<(f32, f32, f32, f32)> {
        self.query(|state| {
            let scale = state
                .workspaces
                .outputs()
                .find(|o| o.name() == OUTPUT_NAME)
                .map(|o| o.current_scale().fractional_scale() as f32)
                .unwrap_or(1.0);
            state
                .workspaces
                .popup_overlay
                .visible_popup_rects()
                .into_iter()
                .map(|(x, y, w, h)| (x / scale, y / scale, w / scale, h / scale))
                .collect()
        })
    }

    /// Whether a click at this logical point would land on a popup surface —
    /// the pointer focus Otto resolves, run through the real hit test.
    pub fn point_hits_popup(&self, x: f64, y: f64) -> bool {
        self.query(move |state| {
            let Some((focus, _)) = state.surface_under((x, y).into()) else {
                return false;
            };
            let crate::focus::PointerFocusTarget::WlSurface(surface) = focus else {
                return false;
            };
            let mut root = surface;
            while let Some(parent) = smithay::wayland::compositor::get_parent(&root) {
                root = parent;
            }
            use smithay::reexports::wayland_server::Resource;
            state.workspaces.popup_overlay.has_popup(&root.id())
        })
    }

    /// Where this window's toplevel `wl_surface` is drawn, in logical points:
    /// the scene position of its surface layer.
    pub fn window_surface_logical_origin(&self, title: &str) -> Option<(f64, f64)> {
        let title = title.to_string();
        self.query(move |state| {
            use smithay::reexports::wayland_server::Resource;
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()?;
            let surface = window.wl_surface()?;
            let layer = state.surface_layers.get(&surface.id())?;
            let scale = state
                .workspaces
                .outputs()
                .find(|o| o.name() == OUTPUT_NAME)
                .map(|o| o.current_scale().fractional_scale())
                .unwrap_or(1.0);
            let pos = layer.render_position();
            Some((pos.x as f64 / scale, pos.y as f64 / scale))
        })
    }

    /// Where the hit test puts the origin of the `wl_surface` under this
    /// logical point, in logical points — the offset Smithay subtracts to
    /// give the client surface-local coordinates.
    pub fn surface_origin_under(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        self.query(move |state| {
            let (focus, origin) = state.surface_under((x, y).into())?;
            matches!(focus, crate::focus::PointerFocusTarget::WlSurface(_))
                .then_some((origin.x, origin.y))
        })
    }

    /// Whether this window is currently maximized.
    pub fn window_is_maximized(&self, title: &str) -> bool {
        let title = title.to_string();
        self.query(move |state| {
            state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .map(|w| w.is_maximized())
                .unwrap_or(false)
        })
    }

    /// Start an interactive resize on this window, without dragging it: the
    /// part the tiling state cares about is that a hand-resize un-tiles.
    pub fn begin_window_resize(&self, title: &str) {
        let title = title.to_string();
        self.with_state(move |state| {
            let Some(window) = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == title)
                .cloned()
            else {
                return;
            };
            state.clear_tiled_marker(&window);
        });
    }

    // ── App switcher ─────────────────────────────────────────────────────
    //
    // The panel's app list is rebuilt off the workspace model by a background
    // task, so tests poll it (see `app_switcher_apps`) rather than assuming it
    // has caught up.

    /// App identifiers as the switcher lists them, left to right.
    pub fn app_switcher_apps(&self) -> Vec<String> {
        self.query(|state| {
            state
                .workspaces
                .app_switcher
                .view
                .get_state()
                .apps
                .iter()
                .map(|app| app.identifier.clone())
                .collect()
        })
    }

    /// The app the switcher's selection is on.
    pub fn app_switcher_selection(&self) -> Option<String> {
        self.query(|state| state.workspaces.app_switcher.get_current_app_id())
    }

    /// One alt-tab step: open the switcher if needed and advance.
    pub fn app_switcher_next(&self) {
        self.with_state(|state| state.handle_app_switcher_next());
    }

    /// One shift-alt-tab step.
    pub fn app_switcher_previous(&self) {
        self.with_state(|state| state.handle_app_switcher_prev());
    }

    /// Whether the switcher panel is up.
    pub fn app_switcher_is_open(&self) -> bool {
        self.query(|state| smithay::utils::IsAlive::alive(state.workspaces.app_switcher.as_ref()))
    }

    /// Release the modifier: hide the panel and focus the selected app.
    pub fn app_switcher_commit(&self) {
        self.with_state(|state| state.dismiss_app_switcher());
    }

    // ── Screencast control plane ─────────────────────────────────────────
    //
    // The D-Bus service (`org.otto.ScreenCast`) is not started headlessly —
    // it needs a session bus, and a stream needs a PipeWire daemon and a GPU.
    // What these helpers drive is everything below that: the same
    // `CompositorCommand`s the D-Bus thread posts, handled by the same
    // compositor-side handler, against real client windows.

    /// Run one screencast command against compositor state, as the D-Bus
    /// thread's calloop channel would.
    fn screencast_command(&self, cmd: crate::screenshare::CompositorCommand) {
        self.with_state(move |state| {
            crate::screenshare::handle_screenshare_command(state, cmd);
        });
    }

    /// `org.otto.ScreenCast.ListOutputs` — the connectors a session may record.
    pub fn screencast_list_outputs(&self) -> Vec<crate::screenshare::OutputInfo> {
        self.query(|state| {
            let (tx, mut rx) = tokio::sync::oneshot::channel();
            crate::screenshare::handle_screenshare_command(
                state,
                crate::screenshare::CompositorCommand::ListOutputs { response_tx: tx },
            );
            rx.try_recv().expect("ListOutputs answered synchronously")
        })
    }

    /// `org.otto.ScreenCast.ListWindows` — the capturable toplevels, each named
    /// by its `ext-foreign-toplevel-list-v1` identifier.
    pub fn screencast_list_windows(&self) -> Vec<crate::screenshare::WindowInfo> {
        self.query(|state| {
            let (tx, mut rx) = tokio::sync::oneshot::channel();
            crate::screenshare::handle_screenshare_command(
                state,
                crate::screenshare::CompositorCommand::ListWindows { response_tx: tx },
            );
            rx.try_recv().expect("ListWindows answered synchronously")
        })
    }

    /// `org.otto.ScreenCast.CreateSession`. `session_id` is the D-Bus object
    /// path the service would have minted.
    pub fn screencast_create_session(&self, session_id: &str, cursor_mode: u32) {
        self.screencast_command(crate::screenshare::CompositorCommand::CreateSession {
            session_id: session_id.to_string(),
            cursor_mode,
        });
    }

    /// `org.otto.ScreenCast.Session.Stop` / session destruction.
    pub fn screencast_destroy_session(&self, session_id: &str) {
        self.screencast_command(crate::screenshare::CompositorCommand::DestroySession {
            session_id: session_id.to_string(),
        });
    }

    /// `RecordMonitor` / `RecordWindow`, up to and including PipeWire.
    ///
    /// Only the rejection paths (unknown target, unknown session, already
    /// recording) are reachable without a PipeWire daemon — a target that
    /// resolves goes on to open a real stream.
    pub fn screencast_start_recording(
        &self,
        session_id: &str,
        target: crate::screenshare::StreamTarget,
    ) -> Result<u32, String> {
        let session_id = session_id.to_string();
        self.query(move |state| {
            let (tx, mut rx) = tokio::sync::oneshot::channel();
            crate::screenshare::handle_screenshare_command(
                state,
                crate::screenshare::CompositorCommand::StartRecording {
                    session_id,
                    target,
                    cursor_mode: crate::screenshare::CURSOR_MODE_EMBEDDED,
                    response_tx: tx,
                },
            );
            rx.try_recv()
                .expect("StartRecording answered synchronously")
        })
    }

    /// Record a target with the PipeWire connection left out.
    ///
    /// Produces exactly the compositor-side state a successful
    /// `RecordMonitor`/`RecordWindow` leaves behind — a session stream keyed by
    /// [`crate::screenshare::StreamTarget::key`], sized as that call would size
    /// it — but with an unstarted [`crate::screenshare::PipeWireStream`], so
    /// everything downstream of "this target is being cast" (throttling, forced
    /// repaint, teardown) is exercisable without a PipeWire daemon or a GPU.
    ///
    /// Returns the capture size the real call would have negotiated.
    pub fn screencast_attach_stream(
        &self,
        session_id: &str,
        target: crate::screenshare::StreamTarget,
    ) -> Result<(u32, u32), String> {
        let session_id = session_id.to_string();
        self.query(move |state| {
            use crate::screenshare::{ActiveStream, PipeWireStream, StreamConfig, StreamTarget};

            let (width, height, refresh) = match &target {
                StreamTarget::Output(connector) => state
                    .workspaces
                    .outputs()
                    .find(|o| o.name() == *connector)
                    .and_then(|o| o.current_mode())
                    .map(|m| (m.size.w as u32, m.size.h as u32, m.refresh as u32))
                    .ok_or_else(|| format!("Output not found: {connector}"))?,
                StreamTarget::Window(id) => crate::screenshare::window_capture_size(
                    &state.workspaces,
                    &state.foreign_toplevels,
                    id,
                )?,
            };

            let session = state
                .screenshare_sessions
                .get_mut(&session_id)
                .ok_or_else(|| format!("Session not found: {session_id}"))?;

            session.streams.insert(
                target.key(),
                ActiveStream {
                    target,
                    pipewire_stream: PipeWireStream::new(StreamConfig {
                        width,
                        height,
                        framerate_num: (refresh / 1000).min(60),
                        framerate_denom: 1,
                        gbm_device: None,
                        capabilities: Default::default(),
                        label: None,
                    }),
                    pending_frame: None,
                },
            );

            Ok((width, height))
        })
    }

    /// Stream keys (`output:<connector>` / `window:<identifier>`) currently
    /// active in a session. `None` if the session does not exist.
    pub fn screencast_stream_keys(&self, session_id: &str) -> Option<Vec<String>> {
        let session_id = session_id.to_string();
        self.query(move |state| {
            let session = state.screenshare_sessions.get(&session_id)?;
            let mut keys: Vec<String> = session.streams.keys().cloned().collect();
            keys.sort();
            Some(keys)
        })
    }

    /// The capture size `RecordWindow` would fix a window's stream at:
    /// `(width_px, height_px, refresh_millihz)`.
    pub fn screencast_window_capture_size(
        &self,
        identifier: &str,
    ) -> Result<(u32, u32, u32), String> {
        let identifier = identifier.to_string();
        self.query(move |state| {
            crate::screenshare::window_capture_size(
                &state.workspaces,
                &state.foreign_toplevels,
                &identifier,
            )
        })
    }

    /// Frame-callback throttle state of every mapped window, keyed by title.
    ///
    /// Classified with the same window rules as the udev render loop,
    /// screencast streams included — a captured window is `Captured` no
    /// matter what covers it. Unlike `FramePacing::classify`, there is no
    /// occlusion pass (no window is ever `Occluded` here) and only an open
    /// expose, not a transition or show-desktop, counts as expose.
    pub fn window_throttle_states(
        &self,
    ) -> std::collections::HashMap<String, crate::state::window_throttle::WindowThrottleState> {
        self.query(|state| {
            let captured_ids = crate::screenshare::screencast_window_ids(
                &state.screenshare_sessions,
                &state.workspaces,
                &state.foreign_toplevels,
            );
            let windows: Vec<crate::shell::WindowElement> =
                state.workspaces.spaces_elements().cloned().collect();
            let refs: Vec<&crate::shell::WindowElement> = windows.iter().collect();
            let interacting_ids =
                crate::state::window_throttle::interacting_ids(&state.pointer_interaction);
            let states = crate::state::window_throttle::classify_windows(
                &state.workspaces,
                &refs,
                &Default::default(),
                state.workspaces.get_show_all(),
                &captured_ids,
                &interacting_ids,
            );
            windows
                .iter()
                .filter_map(|w| states.get(&w.id()).map(|s| (w.xdg_title(), *s)))
                .collect()
        })
    }
}

impl Otto<HeadlessData> {
    /// Move pointer to (x, y) in logical pixels, updating focus and layers engine.
    fn synthetic_pointer_move(&mut self, x: f64, y: f64) {
        use smithay::{
            input::pointer::MotionEvent,
            utils::{Logical, Point, SERIAL_COUNTER},
        };

        let pos: Point<f64, Logical> = (x, y).into();
        let serial = SERIAL_COUNTER.next_serial();

        let under = self.surface_under(pos);
        let pointer = self.pointer.clone();
        self.last_pointer_location = (pos.x, pos.y);

        {
            let focused = self.workspaces.output_under(pos).next().cloned();
            self.workspaces.set_focused_output(focused.as_ref());
        }

        pointer.motion(
            self,
            under,
            &MotionEvent {
                location: pos,
                serial,
                time: smithay::backend::input::InputTime::from_millis(0),
            },
        );
        pointer.frame(self);

        // Also update the layers engine in physical pixels.
        let scale = self
            .workspaces
            .outputs()
            .next()
            .map(|o| o.current_scale().fractional_scale())
            .unwrap_or(1.0);
        let phys = pos.to_physical(scale);
        self.cursor_physical_position = (phys.x, phys.y);
        self.layers_engine
            .pointer_move(&(phys.x as f32, phys.y as f32).into(), None);
    }

    /// Press or release the left pointer button.
    fn synthetic_pointer_button(&mut self, pressed: bool) {
        self.synthetic_pointer_button_inner(pressed, true)
    }

    /// `refocus` drives Otto's click-to-focus. Skipping it keeps a synthetic
    /// multi-click inside the double-click interval: raising and refocusing a
    /// window rebuilds the workspace model, which costs far more than 400ms in
    /// a debug build, and an already-focused window gains nothing from it.
    fn synthetic_pointer_button_inner(&mut self, pressed: bool, refocus: bool) {
        use smithay::{
            backend::input::ButtonState, input::pointer::ButtonEvent, utils::SERIAL_COUNTER,
        };

        let serial = SERIAL_COUNTER.next_serial();
        let button_state = if pressed {
            ButtonState::Pressed
        } else {
            ButtonState::Released
        };

        // BTN_LEFT = 0x110
        let canvas = self.canvas_pointer_button(0x110, pressed);
        if canvas == crate::otto_canvas::CanvasButton::Consumed {
            return;
        }
        if refocus
            && canvas != crate::otto_canvas::CanvasButton::Item
            && !self.workspaces.get_show_all()
            && pressed
        {
            self.focus_window_under_cursor(serial, crate::input::pointer::RaiseTiming::Release);
        }
        if !pressed {
            self.apply_pending_raise();
        }
        let pointer = self.pointer.clone();
        pointer.button(
            self,
            &ButtonEvent {
                button: 0x110,
                state: button_state,
                serial,
                time: smithay::backend::input::InputTime::from_millis(0),
            },
        );
        pointer.frame(self);
        match button_state {
            ButtonState::Pressed => self.layers_engine.pointer_button_down(),
            ButtonState::Released => self.layers_engine.pointer_button_up(),
        }
    }
}

impl Drop for HeadlessHandle {
    fn drop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(thread) = self.compositor_thread.take() {
            // Bounded, exactly as `stop` is. This runs while a panic unwinds —
            // a failed assertion, a roundtrip that timed out — so a `join`
            // with no deadline turns a test failure into a test binary that
            // hangs until CI's own timeout kills it, and the panic that would
            // have named the problem is never printed.
            let deadline = std::time::Instant::now() + SHUTDOWN_TIMEOUT;
            while !thread.is_finished() {
                if std::time::Instant::now() >= deadline {
                    // Already unwinding, most likely: leak the thread rather
                    // than panic again and abort the process.
                    return;
                }
                thread::sleep(Duration::from_millis(5));
            }
            let _ = thread.join();
        }
    }
}

fn run_headless_loop(
    config: HeadlessConfig,
    ready_tx: Sender<String>,
    query_rx: Receiver<Query>,
    query_ping_source: smithay::reexports::calloop::ping::PingSource,
    result_tx: Sender<()>,
    running: Arc<std::sync::atomic::AtomicBool>,
) {
    // A tokio runtime is needed because some compositor subsystems (e.g. dock)
    // spawn async tasks internally.
    let rt = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
    let _guard = rt.enter();

    let mut event_loop = EventLoop::try_new().unwrap();
    // Nothing to do on the wake itself: the queries are drained at the top of
    // the loop. The point is only that `dispatch` returns immediately.
    event_loop
        .handle()
        .insert_source(query_ping_source, |_, _, _| {})
        .expect("the query wake-up source");
    let display = Display::new().unwrap();
    let mut display_handle = display.handle();

    let mut dmabuf_state = DmabufState::new();
    let dmabuf_global = dmabuf_state.create_global::<Otto<HeadlessData>>(&display.handle(), vec![]);

    let data = HeadlessData {
        dmabuf_state,
        dmabuf_global,
    };

    let mut state = Otto::init(display, event_loop.handle(), data, true);
    state.running = running;

    // Create a virtual output
    let mode = Mode {
        size: (config.width, config.height).into(),
        refresh: 60_000,
    };
    let output = Output::new(
        OUTPUT_NAME.to_string(),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "Otto".into(),
            model: "Headless".into(),
            serial_number: "0".into(),
        },
    );
    let _global = output.create_global::<Otto<HeadlessData>>(&state.display_handle);

    if let Some(scale) = config.scale {
        crate::config::Config::update(|c| c.screen_scale = scale);
    }
    let config_screen_scale = crate::config::Config::with(|c| c.screen_scale);
    output.change_current_state(
        Some(mode),
        Some(smithay::utils::Transform::Flipped180),
        Some(smithay::output::Scale::Fractional(config_screen_scale)),
        Some((0, 0).into()),
    );
    output.set_preferred(mode);

    // Set up scene dimensions and map output
    let root = state.scene_element.root_layer().unwrap();
    state
        .layers_engine
        .scene_set_size(config.width as f32, config.height as f32);
    root.set_size(
        layers::types::Size::points(config.width as f32, config.height as f32),
        None,
    );

    state
        .workspaces
        .set_screen_dimension(config.width, config.height);
    state.workspaces.map_output(&output, (0, 0));

    let socket_name = state
        .socket_name
        .clone()
        .expect("Headless compositor must have a socket");
    info!(name = %socket_name, "Headless compositor ready");

    // Commit the scene once before anyone can look at it: layer keys, sizes
    // and the tree reach the render side only on an engine tick, so a query
    // that ran before the loop's first turn would see a half-built scene.
    state.scene_element.update();

    // Signal readiness
    ready_tx.send(socket_name).unwrap();

    // Main dispatch loop — no rendering, just protocol dispatch and scene updates
    while state.running.load(Ordering::SeqCst) {
        // Process any pending state queries from the test thread
        while let Ok(query) = query_rx.try_recv() {
            query(&mut state);
            let _ = result_tx.send(());
        }

        // Both real backends do this once per frame from their render path:
        // the drag icon follows the cursor, and the layers its surface tree
        // needs are built (and, between drags, swept) here. Headless draws
        // nothing, but that bookkeeping is exactly what tests want to watch.
        state.update_dnd();

        // Update the scene graph (layout computation, no GPU)
        state.scene_element.update();

        // Headless has no screen, so the blank a lock waits on is trivially
        // "presented" — confirming here is what makes the lock lifecycle
        // exercisable without a GPU.
        if state.is_session_locked() {
            let outputs: Vec<_> = state.workspaces.outputs().cloned().collect();
            state.lock_surfaces_pruned();
            for output in outputs {
                state.lock_frame_presented(&output);
            }
        }

        // Dispatch Wayland clients and calloop sources
        let result = event_loop.dispatch(Some(Duration::from_millis(16)), &mut state);
        if result.is_err() {
            state.running.store(false, Ordering::SeqCst);
        } else {
            state.workspaces.refresh_space();
            state.reap_closed_windows();
            // Pick up any tiling tree a close, minimize or workspace move
            // left dirty; a no-op flag read when nothing changed.
            state.flush_tiling_relayout();
            state.flush_dock_reserved_change();
            state.log_session_summary_if_changed();
            state.popups.cleanup();
            send_frames(&mut state);
            display_handle.flush_clients().unwrap();
        }
    }

    info!("Headless compositor stopped");
}

/// Tell every mapped surface that its last frame has been shown.
///
/// There is no screen here and nothing is rendered, but a client that paces
/// itself by frame callbacks — the correct way to animate — would otherwise
/// draw one frame and wait for a callback that never comes. The dispatch loop
/// runs at 16ms, so that is the rate they are given.
fn send_frames(state: &mut Otto<HeadlessData>) {
    use smithay::desktop::layer_map_for_output;

    let time = state.clock.now();
    let outputs: Vec<Output> = state.workspaces.outputs().cloned().collect();
    let windows: Vec<_> = state.workspaces.spaces_elements().cloned().collect();

    for output in outputs {
        for window in &windows {
            window.send_frame(&output, time, Some(Duration::ZERO), |_, _| {
                Some(output.clone())
            });
        }
        for layer_surface in layer_map_for_output(&output).layers() {
            layer_surface.send_frame(&output, time, Some(Duration::ZERO), |_, _| {
                Some(output.clone())
            });
        }
        // The canvas items, while the canvas is on this output; this also
        // finishes a slide out that has reached its end.
        state.canvas_frame_presented(&output);
    }
}

/// Convenience entry point for running headless from the CLI (mainly for
/// manual testing). Blocks until the compositor is stopped.
pub fn run_headless() {
    let handle = HeadlessHandle::start(HeadlessConfig::default());
    info!(
        socket = %handle.socket_name,
        "Headless compositor running. Set WAYLAND_DISPLAY={} to connect clients.",
        handle.socket_name
    );

    // Block until interrupted
    loop {
        std::thread::sleep(Duration::from_secs(1));
        if !handle.running.load(Ordering::SeqCst) {
            break;
        }
    }
}

/// Recursively search for a node by key in the scene snapshot tree.
fn find_node_by_key(
    nodes: &[layers::engine::scene::SceneNodeSnapshot],
    key: &str,
) -> Option<layers::engine::scene::SceneNodeSnapshot> {
    for node in nodes {
        if node.key == key {
            return Some(node.clone());
        }
        if let Some(found) = find_node_by_key(&node.children, key) {
            return Some(found);
        }
    }
    None
}

/// The headless output, or `None` before it has been created.
/// The resize edges a test names in words.
fn resize_edges_from_name(name: &str) -> Option<crate::shell::ResizeEdge> {
    use crate::shell::ResizeEdge;
    Some(match name {
        "left" => ResizeEdge::LEFT,
        "right" => ResizeEdge::RIGHT,
        "top" => ResizeEdge::TOP,
        "bottom" => ResizeEdge::BOTTOM,
        "top-left" => ResizeEdge::TOP_LEFT,
        "top-right" => ResizeEdge::TOP_RIGHT,
        "bottom-left" => ResizeEdge::BOTTOM_LEFT,
        "bottom-right" => ResizeEdge::BOTTOM_RIGHT,
        _ => return None,
    })
}

fn headless_output<B: Backend>(state: &Otto<B>) -> Option<Output> {
    state
        .workspaces
        .outputs()
        .find(|o| o.name() == OUTPUT_NAME)
        .cloned()
}
