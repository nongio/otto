//! Application context - manages global state and Wayland protocol access

use super::{App, AppData};
use crate::protocols::otto_surface_style_manager_v1;
use smithay_client_toolkit::{
    compositor::{CompositorState, FrameCallbackData},
    output::{OutputInfo, OutputState},
    seat::SeatState,
    shell::xdg::{window::WindowConfigure, XdgShell},
    shm::Shm,
};

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, RwLock};
use wayland_client::backend::ObjectId;
use wayland_client::{
    protocol::{wl_output, wl_surface},
    QueueHandle,
};
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_shell_v1::ZwlrLayerShellV1;

// ============================================================================
// Thread-local storage (private — accessed only through AppContext methods)
// ============================================================================

// -- Core state --

thread_local! {
    static APP_CONTEXT_PTR: RefCell<Option<*const AppContextData>> = const { RefCell::new(None) };
    static TYPED_QUEUE_HANDLE: RefCell<Option<Box<dyn std::any::Any>>> = const { RefCell::new(None) };
    #[allow(clippy::type_complexity)]
    static FRAME_REQUEST_FN: RefCell<Option<Box<dyn Fn(&wl_surface::WlSurface)>>> = const { RefCell::new(None) };
    /// Makes a window's `org_kde_kwin_appmenu` on the app's own queue, which
    /// only the runner knows the type of. See [`AppContext::appmenu_for`].
    #[allow(clippy::type_complexity)]
    static APPMENU_FN: RefCell<Option<Box<dyn Fn(&wl_surface::WlSurface) -> Option<crate::protocols::org_kde_kwin_appmenu::OrgKdeKwinAppmenu>>>> = const { RefCell::new(None) };
    static CURRENT_CONFIGURE: RefCell<Option<(ObjectId, WindowConfigure, u32)>> = const { RefCell::new(None) };
    static WINDOWS: RefCell<Vec<crate::components::window::Window>> = const { RefCell::new(Vec::new()) };
    /// Per-window handlers for the compositor's "please close" request, keyed
    /// by the window's own surface. A window that registers one owns its
    /// close: the application is not asked, and the process does not exit.
    #[allow(clippy::type_complexity)]
    static CLOSE_HANDLERS: RefCell<HashMap<ObjectId, Box<dyn FnMut()>>> = RefCell::new(HashMap::new());

    /// Keyboard focus below the window: which control in each surface has it,
    /// and in what order Tab visits them. See [`crate::focus`].
    static FOCUS_RINGS: RefCell<HashMap<ObjectId, crate::focus::FocusRing>> = RefCell::new(HashMap::new());
    /// The surface the compositor last gave the keyboard to, if it is ours.
    static KEYBOARD_FOCUS: RefCell<Option<ObjectId>> = const { RefCell::new(None) };
    /// Where the desktop's text cursor was last reported, in layout
    /// coordinates. `None` means no application has said.
    static TEXT_CURSOR: RefCell<Option<(i32, i32, i32, i32)>> = const { RefCell::new(None) };

    /// The last caret rectangle actually sent to the compositor, so a redraw
    /// that moved nothing sends nothing. `None` means the compositor's idea of
    /// our caret is stale or absent — after a keyboard leave, say — and the
    /// next report goes out whatever it says.
    static REPORTED_TEXT_CURSOR: RefCell<Option<(i32, i32, i32, i32)>> = const { RefCell::new(None) };
    /// Modifier state from the last `wl_keyboard.modifiers`. Kept because a key
    /// event does not carry it, and Shift+Tab has to be told from Tab.
    static CURRENT_MODIFIERS: RefCell<super::Modifiers> = RefCell::new(super::Modifiers::default());

    /// One AT-SPI adapter per surface the application made accessible. See
    /// [`crate::accessibility`].
    static A11Y_ADAPTERS: RefCell<HashMap<ObjectId, crate::accessibility::SurfaceAdapter>> = RefCell::new(HashMap::new());
}

/// The data source backing our claim on the clipboard, and the offer backing
/// the current selection.
///
/// `Mutex` rather than `thread_local!` only because they are read from the
/// clipboard module's plain functions; every write still happens on the UI
/// thread through the dispatch handlers.
static CURRENT_SOURCE: std::sync::Mutex<
    Option<smithay_client_toolkit::data_device_manager::data_source::CopyPasteSource>,
> = std::sync::Mutex::new(None);
static CURRENT_OFFER: std::sync::Mutex<
    Option<wayland_client::protocol::wl_data_offer::WlDataOffer>,
> = std::sync::Mutex::new(None);

/// The source backing a drag *this* application started. Held for the same
/// reason as `CURRENT_SOURCE` — dropping it destroys the `wl_data_source`, and
/// with it the drag, mid-gesture.
static CURRENT_DRAG_SOURCE: std::sync::Mutex<
    Option<smithay_client_toolkit::data_device_manager::data_source::DragSource>,
> = std::sync::Mutex::new(None);

/// Whether `source` is the one backing our current drag, so the send handler
/// knows which payload store to answer from.
pub(crate) fn is_drag_source(
    source: &wayland_client::protocol::wl_data_source::WlDataSource,
) -> bool {
    CURRENT_DRAG_SOURCE
        .lock()
        .unwrap()
        .as_ref()
        .is_some_and(|drag| drag.inner() == source)
}

/// The drag we started is over — dropped, cancelled or refused.
pub(crate) fn drop_drag_source() {
    *CURRENT_DRAG_SOURCE.lock().unwrap() = None;
    crate::dnd::clear_payload();
}

/// Release our claim on the clipboard. Called when the compositor cancels the
/// source, which is how it says someone else copied.
pub(crate) fn drop_current_source() {
    *CURRENT_SOURCE.lock().unwrap() = None;
    crate::clipboard::clear_offered();
}

/// Record the offer that now owns the selection.
pub(crate) fn set_current_offer(
    offer: Option<wayland_client::protocol::wl_data_offer::WlDataOffer>,
) {
    *CURRENT_OFFER.lock().unwrap() = offer;
}

/// A pipe for receiving a selection: `(read, write)`.
fn rustix_pipe() -> Option<(std::fs::File, std::fs::File)> {
    use std::os::fd::FromRawFd;
    let mut fds = [0 as libc::c_int; 2];
    // SAFETY: `pipe2` fills both entries or returns an error; the descriptors
    // are immediately owned by `File`, which closes them.
    let rc = unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) };
    if rc != 0 {
        tracing::warn!("could not create a pipe for the clipboard");
        return None;
    }
    unsafe {
        Some((
            std::fs::File::from_raw_fd(fds[0]),
            std::fs::File::from_raw_fd(fds[1]),
        ))
    }
}

// -- Callback registries --

thread_local! {
    static CONFIGURE_HANDLERS: RefCell<Vec<Box<dyn FnMut()>>> = const { RefCell::new(Vec::new()) };
    #[allow(clippy::type_complexity)]
    static POINTER_CALLBACKS: RefCell<Vec<Box<dyn FnMut(&[smithay_client_toolkit::seat::pointer::PointerEvent])>>> = const { RefCell::new(Vec::new()) };
    /// Run after every pointer callback *and* the app's own `on_pointer_event`
    /// for a batch. See [`AppContext::register_pointer_batch_end_callback`].
    static POINTER_BATCH_END_CALLBACKS: RefCell<Vec<Box<dyn FnMut()>>> = const { RefCell::new(Vec::new()) };
    static FRAME_CALLBACKS: RefCell<HashMap<ObjectId, Box<dyn FnMut()>>> = RefCell::new(HashMap::new());
    /// Surfaces whose frame callback runs every frame rather than once per
    /// frame the surface paints. See [`AppContext::register_frame_loop`].
    static FRAME_LOOPS: RefCell<HashSet<ObjectId>> = RefCell::new(HashSet::new());
    /// Surfaces with a `wl_surface.frame` request the compositor has not yet
    /// answered, so a second request is not sent for the same frame. A request
    /// only takes effect with the next commit: this says nothing about whether
    /// one has been made.
    static FRAMES_REQUESTED: RefCell<HashSet<ObjectId>> = RefCell::new(HashSet::new());
    /// Surfaces that have committed a painted frame the compositor has not yet
    /// said it presented, and when. See [`AppContext::frame_in_flight`].
    static FRAMES_IN_FLIGHT: RefCell<HashMap<ObjectId, std::time::Instant>> = RefCell::new(HashMap::new());
    /// The last `output_frame` a style surface was told, keyed by the style
    /// object. See [`AppContext::output_frame`].
    static OUTPUT_FRAMES: RefCell<HashMap<ObjectId, (f32, f32, f32, f32)>> = RefCell::new(HashMap::new());
    /// Surfaces whose opaque region covers all of them. See
    /// [`AppContext::surface_is_opaque`].
    static OPAQUE_SURFACES: RefCell<HashSet<ObjectId>> = RefCell::new(HashSet::new());
    /// The outputs each surface is on, the most recently entered last, keyed
    /// by the surface.
    /// See [`AppContext::surface_output`].
    static SURFACE_OUTPUTS: RefCell<HashMap<ObjectId, Vec<wl_output::WlOutput>>> = RefCell::new(HashMap::new());
    /// Which `wl_surface` a style object augments, for the style objects on a
    /// window's own surface. Only those: the compositor reports a desktop
    /// position for a surface that is a window in its own right, never for a
    /// popup or a subsurface, which move with their parent.
    static STYLE_SURFACES: RefCell<HashMap<ObjectId, ObjectId>> = RefCell::new(HashMap::new());
    /// Where the compositor is drawing each window, keyed by `wl_surface`, in
    /// physical pixels. See [`AppContext::desktop_frame`].
    static DESKTOP_FRAMES: RefCell<HashMap<ObjectId, (f32, f32, f32, f32)>> = RefCell::new(HashMap::new());
    /// The serial of the most recent input event. See
    /// [`AppContext::last_input_serial`].
    static LAST_INPUT_SERIAL: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    #[allow(clippy::type_complexity)]
    static POPUP_CONFIGURE_CALLBACKS: RefCell<HashMap<ObjectId, Box<dyn FnOnce(u32)>>> = RefCell::new(HashMap::new());
    static POPUP_DONE_CALLBACKS: RefCell<HashMap<ObjectId, Box<dyn FnOnce()>>> = RefCell::new(HashMap::new());
    #[allow(clippy::type_complexity)]
    static LAYER_SHELL_CONFIGURE_CALLBACKS: RefCell<HashMap<ObjectId, Box<dyn FnMut(i32, i32, u32)>>> = RefCell::new(HashMap::new());
    /// Keyed by `ext_session_lock_surface_v1` object, not by the `wl_surface`:
    /// the configure arrives on the lock surface, and the callback acks it.
    #[allow(clippy::type_complexity)]
    static LOCK_SURFACE_CONFIGURE_CALLBACKS: RefCell<HashMap<ObjectId, Box<dyn FnMut(i32, i32, u32)>>> = RefCell::new(HashMap::new());
    /// Keyed by `otto_canvas_item_v1` object: every event the compositor
    /// sends a side canvas item.
    #[allow(clippy::type_complexity)]
    static CANVAS_ITEM_CALLBACKS: RefCell<HashMap<ObjectId, Box<dyn FnMut(crate::surfaces::CanvasItemEvent)>>> = RefCell::new(HashMap::new());
    static TRANSACTION_COMPLETION_CALLBACKS: RefCell<HashMap<ObjectId, Box<dyn FnOnce()>>> = RefCell::new(HashMap::new());
    /// Called with the `wl_surface` that just lost keyboard focus. Components
    /// that must not outlive the focus (menus, popovers) subscribe here.
    #[allow(clippy::type_complexity)]
    static KEYBOARD_LEAVE_CALLBACKS: RefCell<Vec<Box<dyn FnMut(&ObjectId)>>> = const { RefCell::new(Vec::new()) };

    /// Called with the keyboard's modifiers whenever they change. A callback
    /// returns whether it still wants them; `false` unsubscribes it.
    #[allow(clippy::type_complexity)]
    static MODIFIERS_CALLBACKS: RefCell<Vec<Box<dyn FnMut(super::Modifiers) -> bool>>> = const { RefCell::new(Vec::new()) };
}

// -- One-shot timeouts --

/// A callback the run loop calls once, at or after its time.
struct Timeout {
    id: TimeoutId,
    at: std::time::Instant,
    callback: Box<dyn FnOnce()>,
}

thread_local! {
    /// Waiting timeouts, in no particular order. See [`AppContext::add_timeout`].
    static TIMEOUTS: RefCell<Vec<Timeout>> = const { RefCell::new(Vec::new()) };
    static NEXT_TIMEOUT_ID: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Names a timeout from [`AppContext::add_timeout`], to cancel it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimeoutId(u64);

// -- Cursor shape state --

thread_local! {
    static CURSOR_SHAPE_DEVICE: RefCell<Option<wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1>> = const { RefCell::new(None) };
    static LAST_POINTER_ENTER_SERIAL: RefCell<u32> = const { RefCell::new(0) };
    /// A drawn cursor asked for during the pointer batch, set once it ends.
    static PENDING_CURSOR_IMAGE: RefCell<Option<CursorImage>> = const { RefCell::new(None) };
    /// The drawn cursor showing now, its surface, and the memory behind it.
    static CURSOR_IMAGE: RefCell<Option<CursorImageState>> = const { RefCell::new(None) };
}

/// A cursor drawn by the app rather than named from the theme: a pen over a
/// canvas, a bin over something that a click deletes.
#[derive(Debug, Clone, PartialEq)]
pub struct CursorImage {
    /// Tells one picture from another, so the same one is not sent again.
    pub key: String,
    /// Premultiplied pixels, B, G, R, A in memory (`wl_shm` ARGB8888 on a
    /// little-endian machine, Skia's N32), `width * 4` bytes a row.
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// How many pixels make a point: the picture is drawn this much larger.
    pub scale: u32,
    /// The point that is the cursor's position, in points from the top left.
    pub hotspot: (i32, i32),
}

struct CursorImageState {
    key: String,
    surface: wayland_client::protocol::wl_surface::WlSurface,
    pool: smithay_client_toolkit::shm::slot::SlotPool,
    _buffer: smithay_client_toolkit::shm::slot::Buffer,
}

// -- Rendering state --

thread_local! {
    static SHARED_SKIA_CONTEXT: RefCell<Option<crate::rendering::SkiaContext>> = const { RefCell::new(None) };
    // pub(crate) because rendering/surface.rs Drop accesses it directly via try_with
    pub(crate) static EGL_DISPLAY: RefCell<Option<khronos_egl::Display>> = const { RefCell::new(None) };
    static EGL_RESOURCES: RefCell<HashMap<ObjectId, crate::rendering::EglSurfaceResources>> = RefCell::new(HashMap::new());
}

// -- Cross-thread statics (renderer thread) --

static LAYERS_RENDERER: LazyLock<RwLock<Option<crate::rendering::LayersRenderer>>> =
    LazyLock::new(|| RwLock::new(None));
static RENDERER_THREAD: LazyLock<std::sync::Mutex<Option<std::thread::JoinHandle<()>>>> =
    LazyLock::new(|| std::sync::Mutex::new(None));
static RENDERER_EXIT_FLAG: LazyLock<std::sync::atomic::AtomicBool> =
    LazyLock::new(|| std::sync::atomic::AtomicBool::new(false));

/// Set by [`AppContext::request_exit`]; the run loop stops at the next
/// iteration, after flushing whatever the app asked for last.
static EXIT_REQUESTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// -- Wakeup pipe (cross-thread) --

use std::sync::OnceLock;

/// Wakeup pipe: (read_fd, write_fd). Created once, lives for process lifetime.
static WAKEUP_PIPE: OnceLock<(std::os::fd::OwnedFd, std::os::fd::OwnedFd)> = OnceLock::new();

fn init_wakeup_pipe() -> &'static (std::os::fd::OwnedFd, std::os::fd::OwnedFd) {
    WAKEUP_PIPE.get_or_init(|| {
        use std::os::fd::FromRawFd;
        let mut fds = [0i32; 2];
        let ret = unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_NONBLOCK | libc::O_CLOEXEC) };
        if ret != 0 {
            let err = std::io::Error::last_os_error();
            tracing::error!("failed to create wakeup pipe: {err}");
        }
        unsafe {
            (
                std::os::fd::OwnedFd::from_raw_fd(fds[0]),
                std::os::fd::OwnedFd::from_raw_fd(fds[1]),
            )
        }
    })
}

// ============================================================================
// Context data structures
// ============================================================================

/// Internal storage for app context - owns the Wayland states
/// This is owned by AppRunner and accessed via AppContext references
pub struct AppContextData {
    /// The connection itself, so a request that must not wait for the run
    /// loop's next flush can be pushed out where it is made.
    pub connection: wayland_client::Connection,
    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShell,
    pub shm_state: Shm,
    pub seat_state: SeatState,
    pub output_state: OutputState,
    pub surface_style_manager: Option<otto_surface_style_manager_v1::OttoSurfaceStyleManagerV1>,
    pub wlr_layer_shell: Option<ZwlrLayerShellV1>,
    pub subcompositor: Option<wayland_client::protocol::wl_subcompositor::WlSubcompositor>,
    pub otto_dock_manager: Option<crate::protocols::otto_dock_manager_v1::OttoDockManagerV1>,
    /// `otto_canvas_manager_v1`: places surfaces in the side canvas. `None`
    /// on any compositor but Otto. See [`crate::surfaces::CanvasItemSurface`].
    pub otto_canvas_manager:
        Option<crate::protocols::otto_canvas_manager_v1::OttoCanvasManagerV1>,
    pub otto_text_cursor_manager:
        Option<crate::protocols::otto_text_cursor_manager_v1::OttoTextCursorManagerV1>,
    /// `org_kde_kwin_appmenu_manager`: tells the compositor where a window's
    /// menu is served, for the top bar. See [`crate::app_menu`].
    pub kde_appmenu_manager:
        Option<crate::protocols::org_kde_kwin_appmenu_manager::OrgKdeKwinAppmenuManager>,
    /// The other side of the caret: `otto_text_cursor_manager_v1` says where
    /// *someone else's* caret is, this says where ours is. `None` on a
    /// compositor without `zwp_text_input_v3`.
    pub text_input_manager: Option<
        wayland_protocols::wp::text_input::zv3::client::zwp_text_input_manager_v3::ZwpTextInputManagerV3,
    >,
    /// One per application rather than one per surface: the protocol object
    /// hangs off the seat, and the compositor pairs whatever caret we report
    /// with whichever of our surfaces currently holds the keyboard. `None`
    /// until a seat with a keyboard turns up.
    pub text_input:
        Option<wayland_protocols::wp::text_input::zv3::client::zwp_text_input_v3::ZwpTextInputV3>,
    /// `zxdg_importer_v2`: turns a handle another process exported into a
    /// surface this one can name as its toplevel's parent. `None` on a
    /// compositor without xdg-foreign — see [`crate::foreign`].
    pub xdg_importer: Option<
        wayland_protocols::xdg::foreign::zv2::client::zxdg_importer_v2::ZxdgImporterV2,
    >,
    /// `zxdg_exporter_v2`: names one of this process's windows with a handle
    /// another process can import as its dialog's parent. `None` on a
    /// compositor without xdg-foreign — see [`crate::foreign`].
    pub xdg_exporter: Option<
        wayland_protocols::xdg::foreign::zv2::client::zxdg_exporter_v2::ZxdgExporterV2,
    >,
    /// `xdg_wm_dialog_v1`: how a window says it is a dialog, and modal. The
    /// compositor uses the hint to float it rather than tile it.
    pub xdg_wm_dialog: Option<
        wayland_protocols::xdg::dialog::v1::client::xdg_wm_dialog_v1::XdgWmDialogV1,
    >,
    pub session_lock_manager: Option<wayland_protocols::ext::session_lock::v1::client::ext_session_lock_manager_v1::ExtSessionLockManagerV1>,
    pub cursor_shape_manager: Option<wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1>,
    /// `xdg_activation_v1`, how a window asks to be brought forward. `None`
    /// on a compositor without it — see [`AppContext::activate`].
    pub xdg_activation:
        Option<wayland_protocols::xdg::activation::v1::client::xdg_activation_v1::XdgActivationV1>,
    pub fractional_scale_manager: Option<wayland_protocols::wp::fractional_scale::v1::client::wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1>,
    /// `wp_viewporter`: crops and scales a surface's buffer. How scroll panes
    /// clip their content and flat fills take their size, on every
    /// compositor.
    pub viewporter: Option<wayland_protocols::wp::viewporter::client::wp_viewporter::WpViewporter>,
    /// `None` on a compositor without pointer gestures at version 3, where a
    /// touchpad hold is simply not reported.
    pub pointer_gestures: Option<wayland_protocols::wp::pointer_gestures::zv1::client::zwp_pointer_gestures_v1::ZwpPointerGesturesV1>,
    /// Clipboard and drag-and-drop. `None` on a compositor without
    /// `wl_data_device_manager`, which is legal — clipboard calls then fail
    /// cleanly rather than panicking.
    pub data_device_manager:
        Option<smithay_client_toolkit::data_device_manager::DataDeviceManagerState>,
    pub data_device: Option<smithay_client_toolkit::data_device_manager::data_device::DataDevice>,
    /// `ext_background_effect_manager_v1`, the blur a compositor without
    /// Otto's surface style may still offer. See [`crate::backdrop`].
    pub(crate) background_effect: Option<crate::backdrop::Binding>,
    pub display_ptr: *mut std::ffi::c_void,
}

// ============================================================================
// AppContext - public API
// ============================================================================

/// Application context - provides access to Wayland states
///
/// Passed to `App` trait callbacks. Also accessible via static methods
/// for use inside component implementations.
pub struct AppContext<'a> {
    data: &'a AppContextData,
}

impl<'a> AppContext<'a> {
    /// Create a new AppContext borrowing from AppContextData
    pub(crate) fn new(data: &'a AppContextData) -> Self {
        Self { data }
    }

    // ========================================================================
    // Static accessors (for component internals that lack a context reference)
    // ========================================================================

    fn with_global<R, F>(f: F) -> R
    where
        F: FnOnce(&AppContext) -> R,
    {
        APP_CONTEXT_PTR.with(|ptr| {
            let ptr_opt = ptr.borrow();
            let data_ptr = ptr_opt.expect("AppContext not initialized");
            let data = unsafe { &*data_ptr };
            let ctx = AppContext::new(data);
            f(&ctx)
        })
    }

    /// Everything the compositor has said about the outputs it is driving:
    /// connector name, make and model, position, and the full mode list with
    /// which one is current and which is preferred.
    ///
    /// This is a client's display probe. A settings app offering a resolution
    /// or a refresh rate has to know what the hardware actually supports, and
    /// `wl_output` already carries it — no DRM access, no second session, and
    /// it follows hotplug because the compositor keeps sending events.
    /// Empty before the context exists, and again before the compositor has
    /// announced anything — a caller has to be able to ask again rather than
    /// keep the first answer, since outputs arrive after the app starts and
    /// come and go with hotplug.
    pub fn outputs() -> Vec<OutputInfo> {
        APP_CONTEXT_PTR.with(|ptr| {
            let Some(data_ptr) = *ptr.borrow() else {
                return Vec::new();
            };
            let state = &unsafe { &*data_ptr }.output_state;
            // An output is listed as soon as its global is bound but has no
            // `OutputInfo` until its `done` event lands a few dispatches
            // later, so this is empty for the app's first frames even though
            // the compositor is driving a display.
            state.outputs().filter_map(|o| state.info(&o)).collect()
        })
    }

    /// What the compositor has said about `output`, once its first `done`
    /// has landed.
    pub fn output_info(output: &wl_output::WlOutput) -> Option<OutputInfo> {
        APP_CONTEXT_PTR.with(|ptr| {
            let data_ptr = (*ptr.borrow())?;
            unsafe { &*data_ptr }.output_state.info(output)
        })
    }

    pub fn compositor_state() -> &'static CompositorState {
        Self::with_global(|ctx| unsafe { &*(ctx.compositor_state_ref() as *const CompositorState) })
    }

    /// How many pixels a point is worth when rasterising an icon or image —
    /// a whole number, rounded up so a 1.5x surface gets 2x pixels to shrink
    /// rather than 1x ones to stretch.
    ///
    /// A hint for code that has a canvas but no surface: inside a surface's
    /// draw it is that surface's scale, elsewhere the app-wide
    /// [`Self::fractional_scale`]. Code that knows its surface should round
    /// [`Self::surface_scale`] up itself. A process with no connection at
    /// all — the compositor drawing kit components for its own chrome, an
    /// offscreen render — gets 2, which oversamples on a 1x output rather than
    /// blurring on a 2x one.
    pub fn scale_factor() -> i32 {
        match super::surface_scale::global_scale_120() {
            Some(scale_120) => scale_120.div_ceil(120).max(1) as i32,
            None => 2,
        }
    }

    /// Record SCTK's integer scale for `surface` (from `CompositorHandler`).
    /// Returns the surface's new scale, in 120ths, if it moved.
    pub(crate) fn note_integer_scale(surface: &ObjectId, factor: i32) -> Option<u32> {
        super::surface_scale::note_integer(surface, factor)
    }

    /// The output scale as a fraction (physical pixels per logical point), for
    /// code that has no surface in hand.
    ///
    /// Each surface has a scale of its own — see [`Self::surface_scale`], which
    /// is what anything that knows its surface should ask. This answers for
    /// the surface being drawn when called from inside a draw, and otherwise
    /// with the scale the compositor most recently moved one of the app's
    /// surfaces to. On a single display, or several at one scale, that is
    /// every surface's scale; on a mixed-scale setup it is a guess.
    ///
    /// It follows live changes. Geometry handed to the compositor in physical
    /// pixels — surface-style sizes and positions — has to be re-applied when
    /// it moves; [`App::on_scale_changed`](super::App::on_scale_changed) says
    /// when.
    ///
    /// The preferred scale only lands once a surface exists, so until then
    /// this is the scale of the first output the compositor advertised, read
    /// at startup — before the app made anything, so code that sizes a
    /// surface or rasterises an atlas up front gets the real value. With no
    /// output scale either, it is the integer scale if there is one, else 1.
    pub fn fractional_scale() -> f64 {
        super::surface_scale::global_scale_120().unwrap_or(120) as f64 / 120.0
    }

    /// The scale `surface` is drawn at (physical pixels per logical point):
    /// the compositor's preferred scale for that surface, which follows it
    /// from output to output.
    ///
    /// Until the preferred scale arrives, a stand-in: the startup output
    /// scale, else the surface's integer scale, else 1. The surface's buffer
    /// is sized from this — `round(logical × scale)` pixels — so it is also
    /// the factor between the surface's points and its buffer's pixels, and
    /// between its points and the physical pixels of surface-style geometry.
    pub fn surface_scale(surface: &ObjectId) -> f64 {
        super::surface_scale::surface_scale_120(surface) as f64 / 120.0
    }

    /// Record the output scale read at startup (in 120ths). A stand-in until
    /// each surface's own `preferred_scale` arrives — see
    /// [`Self::surface_scale`].
    pub(crate) fn seed_output_scale_120(scale_120: u32) {
        super::surface_scale::seed_output_scale_120(scale_120);
    }

    /// Record the preferred scale `wp_fractional_scale_v1` sent for `surface`
    /// (in 120ths). Returns the surface's new scale if it moved; the
    /// compositor resends an unchanged one every frame.
    pub(crate) fn note_preferred_scale_120(surface: &ObjectId, scale_120: u32) -> Option<u32> {
        super::surface_scale::note_preferred_120(surface, scale_120)
    }

    pub fn xdg_shell_state() -> &'static XdgShell {
        Self::with_global(|ctx| unsafe { &*(ctx.xdg_shell_state_ref() as *const XdgShell) })
    }

    pub fn surface_style_manager(
    ) -> Option<&'static otto_surface_style_manager_v1::OttoSurfaceStyleManagerV1> {
        Self::with_global(|ctx| unsafe {
            ctx.surface_style_manager_ref()
                .map(|r| &*(r as *const otto_surface_style_manager_v1::OttoSurfaceStyleManagerV1))
        })
    }

    /// The xdg-foreign importer, when the compositor offers one.
    pub fn xdg_importer() -> Option<
        &'static wayland_protocols::xdg::foreign::zv2::client::zxdg_importer_v2::ZxdgImporterV2,
    > {
        use wayland_protocols::xdg::foreign::zv2::client::zxdg_importer_v2::ZxdgImporterV2;
        Self::with_global(|ctx| unsafe {
            ctx.data
                .xdg_importer
                .as_ref()
                .map(|r| &*(r as *const ZxdgImporterV2))
        })
    }

    /// The xdg-foreign exporter, when the compositor offers one.
    pub fn xdg_exporter() -> Option<
        &'static wayland_protocols::xdg::foreign::zv2::client::zxdg_exporter_v2::ZxdgExporterV2,
    > {
        use wayland_protocols::xdg::foreign::zv2::client::zxdg_exporter_v2::ZxdgExporterV2;
        Self::with_global(|ctx| unsafe {
            ctx.data
                .xdg_exporter
                .as_ref()
                .map(|r| &*(r as *const ZxdgExporterV2))
        })
    }

    /// The xdg-dialog manager, when the compositor offers one.
    pub fn xdg_wm_dialog(
    ) -> Option<&'static wayland_protocols::xdg::dialog::v1::client::xdg_wm_dialog_v1::XdgWmDialogV1>
    {
        use wayland_protocols::xdg::dialog::v1::client::xdg_wm_dialog_v1::XdgWmDialogV1;
        Self::with_global(|ctx| unsafe {
            ctx.data
                .xdg_wm_dialog
                .as_ref()
                .map(|r| &*(r as *const XdgWmDialogV1))
        })
    }

    pub fn fractional_scale_manager() -> Option<&'static wayland_protocols::wp::fractional_scale::v1::client::wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1>{
        use wayland_protocols::wp::fractional_scale::v1::client::wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1;
        Self::with_global(|ctx| unsafe {
            ctx.data
                .fractional_scale_manager
                .as_ref()
                .map(|r| &*(r as *const WpFractionalScaleManagerV1))
        })
    }

    pub fn viewporter(
    ) -> Option<&'static wayland_protocols::wp::viewporter::client::wp_viewporter::WpViewporter>
    {
        use wayland_protocols::wp::viewporter::client::wp_viewporter::WpViewporter;
        Self::with_global(|ctx| unsafe {
            ctx.data
                .viewporter
                .as_ref()
                .map(|r| &*(r as *const WpViewporter))
        })
    }

    pub fn background_effect_manager() -> Option<&'static wayland_protocols::ext::background_effect::v1::client::ext_background_effect_manager_v1::ExtBackgroundEffectManagerV1>{
        use wayland_protocols::ext::background_effect::v1::client::ext_background_effect_manager_v1::ExtBackgroundEffectManagerV1;
        Self::with_global(|ctx| unsafe {
            ctx.data
                .background_effect
                .as_ref()
                .map(|binding| &*(&binding.manager as *const ExtBackgroundEffectManagerV1))
        })
    }

    pub fn wlr_layer_shell() -> Option<&'static ZwlrLayerShellV1> {
        Self::with_global(|ctx| unsafe {
            ctx.wlr_layer_shell_ref()
                .map(|r| &*(r as *const ZwlrLayerShellV1))
        })
    }

    pub fn subcompositor(
    ) -> Option<&'static wayland_client::protocol::wl_subcompositor::WlSubcompositor> {
        Self::with_global(|ctx| unsafe {
            ctx.subcompositor_ref().map(|r| {
                &*(r as *const wayland_client::protocol::wl_subcompositor::WlSubcompositor)
            })
        })
    }

    pub fn otto_dock_manager(
    ) -> Option<&'static crate::protocols::otto_dock_manager_v1::OttoDockManagerV1> {
        Self::with_global(|ctx| unsafe {
            ctx.otto_dock_manager_ref()
                .map(|r| &*(r as *const crate::protocols::otto_dock_manager_v1::OttoDockManagerV1))
        })
    }

    /// The side canvas manager, when the compositor offers one.
    pub fn otto_canvas_manager(
    ) -> Option<&'static crate::protocols::otto_canvas_manager_v1::OttoCanvasManagerV1> {
        Self::with_global(|ctx| unsafe {
            ctx.data.otto_canvas_manager.as_ref().map(|r| {
                &*(r as *const crate::protocols::otto_canvas_manager_v1::OttoCanvasManagerV1)
            })
        })
    }

    pub fn session_lock_manager() -> Option<
        &'static wayland_protocols::ext::session_lock::v1::client::ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    >{
        Self::with_global(|ctx| unsafe {
            ctx.session_lock_manager_ref().map(|r| &*(r as *const _))
        })
    }

    /// Push everything queued out to the compositor now.
    ///
    /// The run loop flushes once per iteration, which is right for anything
    /// whose effect the client will still be around to see. A request the
    /// client is about to exit on — a locker handing the session back — has to
    /// go out where it is made.
    /// Claim the clipboard, offering `mime_types`.
    ///
    /// The payload itself lives in [`crate::clipboard`]; this only creates the
    /// source and hands it to the compositor. Returns `false` when there is no
    /// data device — no seat, or a compositor without the protocol.
    pub fn set_selection(mime_types: Vec<String>, serial: u32) -> bool {
        Self::with_global(|ctx| {
            let (Some(manager), Some(device)) =
                (&ctx.data.data_device_manager, &ctx.data.data_device)
            else {
                tracing::debug!("no data device; cannot claim the selection");
                return false;
            };

            let qh = Self::queue_handle();
            let types: Vec<&str> = mime_types.iter().map(String::as_str).collect();
            let source = manager.create_copy_paste_source(qh, types);
            source.set_selection(device, serial);

            // Hold the source alive: dropping it destroys the wl_data_source
            // and the selection with it. It is released when the compositor
            // cancels it, which is what `cancelled` does.
            *CURRENT_SOURCE.lock().unwrap() = Some(source);

            // Push it out now. Waiting for the run loop's next flush would
            // leave the clipboard unclaimed for a frame, and a paste in that
            // window would see the previous owner's data.
            if let Err(err) = ctx.data.connection.flush() {
                tracing::warn!(%err, "could not flush after claiming the selection");
            }
            true
        })
    }

    /// Ask the current selection's owner for `mime`, returning the read end of
    /// the pipe. The caller reads it — see [`crate::clipboard::read`].
    pub fn receive_selection(mime: &str) -> Option<std::fs::File> {
        use std::os::fd::AsFd;
        Self::with_global(|ctx| {
            let offer = CURRENT_OFFER.lock().unwrap();
            let offer = offer.as_ref()?;

            // A pipe, one end to the compositor, the other read here.
            let (read_fd, write_fd) = match rustix_pipe() {
                Some(pair) => pair,
                None => return None,
            };

            offer.receive(mime.to_string(), write_fd.as_fd());
            // The write end must be closed here or the read never sees EOF:
            // the source client holds the only other copy.
            drop(write_fd);

            // The request has to reach the compositor before we block reading.
            if let Err(err) = ctx.data.connection.flush() {
                tracing::warn!(%err, "could not flush before reading the selection");
            }
            Some(read_fd)
        })
    }

    // ------------------------------------------------------------------
    // Drag and drop. The application-facing API is [`crate::dnd`]; these are
    // the protocol calls behind it.
    // ------------------------------------------------------------------

    /// Start a drag from `origin`, offering `mime_types` and `actions`.
    ///
    /// See [`crate::dnd::start`] for what the arguments mean.
    pub(crate) fn start_drag(
        mime_types: Vec<String>,
        actions: wayland_client::protocol::wl_data_device_manager::DndAction,
        origin: &wl_surface::WlSurface,
        icon: Option<&wl_surface::WlSurface>,
        serial: u32,
    ) -> bool {
        Self::with_global(|ctx| {
            let (Some(manager), Some(device)) =
                (&ctx.data.data_device_manager, &ctx.data.data_device)
            else {
                tracing::debug!("no data device; cannot start a drag");
                return false;
            };

            let qh = Self::queue_handle();
            let types: Vec<&str> = mime_types.iter().map(String::as_str).collect();
            // This already sends `set_actions`. `DragSource::set_actions` must
            // not be called afterwards: a second one on the same source is a
            // protocol error, and it issues the request twice besides.
            let source = manager.create_drag_and_drop_source(qh, types, actions);
            source.start_drag(device, origin, icon, serial);
            *CURRENT_DRAG_SOURCE.lock().unwrap() = Some(source);

            // The grab has to reach the compositor now. Waiting for the run
            // loop's next flush would drop the first stretch of pointer motion
            // out of the drag.
            if let Err(err) = ctx.data.connection.flush() {
                tracing::warn!(%err, "could not flush after starting a drag");
            }
            true
        })
    }

    /// The offer for the drag currently over one of our surfaces.
    fn drag_offer() -> Option<smithay_client_toolkit::data_device_manager::data_offer::DragOffer> {
        use smithay_client_toolkit::data_device_manager::data_device::DataDevice;
        Self::with_global(|ctx| DataDevice::data(ctx.data.data_device.as_ref()?).drag_offer())
    }

    /// Answer the source at the current position: which type we would take, and
    /// which action we would perform. See [`crate::dnd::accept`].
    pub(crate) fn accept_drag(
        mime: Option<String>,
        actions: wayland_client::protocol::wl_data_device_manager::DndAction,
        preferred: wayland_client::protocol::wl_data_device_manager::DndAction,
    ) {
        let Some(offer) = Self::drag_offer() else {
            return;
        };
        // The serial is the enter's, and every accept for this drag carries it.
        offer.accept_mime_type(offer.serial, mime);
        offer.set_actions(actions, preferred);
    }

    /// The action the compositor settled on for the current drag.
    pub(crate) fn drag_selected_action(
    ) -> wayland_client::protocol::wl_data_device_manager::DndAction {
        Self::drag_offer().map_or(
            wayland_client::protocol::wl_data_device_manager::DndAction::empty(),
            |offer| offer.selected_action,
        )
    }

    /// Ask the drag source for `mime`, returning the read end of the pipe.
    pub(crate) fn receive_drag(mime: &str) -> Option<std::fs::File> {
        let offer = Self::drag_offer()?;
        let pipe = match offer.receive(mime.to_string()) {
            Ok(pipe) => pipe,
            Err(err) => {
                tracing::warn!(%err, %mime, "could not receive the dropped data");
                return None;
            }
        };
        Self::with_global(|ctx| {
            // The request has to reach the compositor before we block reading.
            if let Err(err) = ctx.data.connection.flush() {
                tracing::warn!(%err, "could not flush before reading a drop");
            }
        });
        Some(std::fs::File::from(std::os::fd::OwnedFd::from(pipe)))
    }

    /// Tell the source the drop was taken, and let the offer go.
    pub(crate) fn finish_drag() {
        let Some(offer) = Self::drag_offer() else {
            return;
        };
        offer.finish();
        offer.destroy();
        Self::flush();
    }

    /// The app's Wayland connection, for a client that needs a round trip of
    /// its own — say, to be sure the compositor has seen a surface go before
    /// acting on where the keyboard went afterwards. The runner keeps
    /// dispatching the main queue; a caller wanting a round trip should make
    /// an event queue of its own on the connection rather than block this
    /// one.
    pub fn connection() -> wayland_client::Connection {
        Self::with_global(|ctx| ctx.data.connection.clone())
    }

    pub fn flush() {
        Self::with_global(|ctx| {
            if let Err(err) = ctx.data.connection.flush() {
                tracing::error!(%err, "could not flush the Wayland connection");
            }
        });
    }

    pub fn display_ptr() -> *mut std::ffi::c_void {
        Self::with_global(|ctx| ctx.display_ptr_ref())
    }

    pub fn seat_state() -> &'static SeatState {
        Self::with_global(|ctx| unsafe { &*(ctx.seat_state_ref() as *const SeatState) })
    }

    // ========================================================================
    // Instance accessors (preferred — no unsafe lifetime extension)
    // ========================================================================

    pub fn compositor_state_ref(&self) -> &CompositorState {
        &self.data.compositor_state
    }

    pub fn xdg_shell_state_ref(&self) -> &XdgShell {
        &self.data.xdg_shell_state
    }

    pub fn surface_style_manager_ref(
        &self,
    ) -> Option<&otto_surface_style_manager_v1::OttoSurfaceStyleManagerV1> {
        self.data.surface_style_manager.as_ref()
    }

    pub fn wlr_layer_shell_ref(&self) -> Option<&ZwlrLayerShellV1> {
        self.data.wlr_layer_shell.as_ref()
    }

    pub fn subcompositor_ref(
        &self,
    ) -> Option<&wayland_client::protocol::wl_subcompositor::WlSubcompositor> {
        self.data.subcompositor.as_ref()
    }

    pub fn otto_dock_manager_ref(
        &self,
    ) -> Option<&crate::protocols::otto_dock_manager_v1::OttoDockManagerV1> {
        self.data.otto_dock_manager.as_ref()
    }

    pub fn session_lock_manager_ref(
        &self,
    ) -> Option<
        &wayland_protocols::ext::session_lock::v1::client::ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    >{
        self.data.session_lock_manager.as_ref()
    }

    /// The outputs the compositor has announced.
    ///
    /// A client that must cover every screen — a screen locker — reconciles
    /// its surfaces against this rather than tracking hotplug itself.
    pub fn output_state_ref(&self) -> &OutputState {
        &self.data.output_state
    }

    pub fn display_ptr_ref(&self) -> *mut std::ffi::c_void {
        self.data.display_ptr
    }

    pub fn seat_state_ref(&self) -> &SeatState {
        &self.data.seat_state
    }

    // ========================================================================
    // Rendering state
    // ========================================================================

    pub fn skia_context<R, F>(f: F) -> Option<R>
    where
        F: FnOnce(&mut crate::rendering::SkiaContext) -> R,
    {
        SHARED_SKIA_CONTEXT.with(|ctx| ctx.borrow_mut().as_mut().map(f))
    }

    pub fn set_skia_context(context: crate::rendering::SkiaContext) {
        let display = context.egl_display();
        EGL_DISPLAY.with(|d| {
            *d.borrow_mut() = Some(display);
        });
        SHARED_SKIA_CONTEXT.with(|ctx| {
            *ctx.borrow_mut() = Some(context);
        });
    }

    pub fn layers_renderer_mut<R, F>(f: F) -> Option<R>
    where
        F: FnOnce(&mut crate::rendering::LayersRenderer) -> R,
    {
        LAYERS_RENDERER.write().ok()?.as_mut().map(f)
    }

    pub fn layers_renderer<R, F>(f: F) -> Option<R>
    where
        F: FnOnce(&crate::rendering::LayersRenderer) -> R,
    {
        LAYERS_RENDERER.read().ok()?.as_ref().map(f)
    }

    pub(crate) fn layers_engine() -> Option<std::sync::Arc<layers::prelude::Engine>> {
        LAYERS_RENDERER
            .read()
            .ok()?
            .as_ref()
            .map(|r| r.engine().clone())
    }

    /// Bring the layer engine up to date with every change made so far, so a
    /// paint that follows draws them and [`AppContext::take_layers_damage`]
    /// reports them. Cheap when nothing is pending. See
    /// [`LayersRenderer::flush`](crate::rendering::LayersRenderer::flush).
    pub fn flush_layers() {
        Self::layers_renderer(|renderer| renderer.flush());
    }

    /// The scene area changed since the last call, with pending changes
    /// applied first. Empty when nothing did — or when there is no engine.
    pub fn take_layers_damage() -> skia_safe::Rect {
        Self::layers_renderer(|renderer| renderer.take_damage()).unwrap_or_default()
    }

    pub fn enable_layer_engine(width: f32, height: f32) -> bool {
        use std::sync::atomic::Ordering;

        if let Ok(mut renderer) = LAYERS_RENDERER.write() {
            if renderer.is_none() {
                *renderer = Some(crate::rendering::LayersRenderer::new(width, height));

                let exit_flag = &*RENDERER_EXIT_FLAG;
                let thread = std::thread::spawn(move || {
                    while !exit_flag.load(Ordering::Relaxed) {
                        if AppContext::layers_renderer(|renderer| {
                            renderer.update();
                        })
                        .is_some()
                        {
                            std::thread::sleep(std::time::Duration::from_millis(12));
                        } else {
                            break;
                        }
                    }
                });

                if let Ok(mut handle) = RENDERER_THREAD.lock() {
                    *handle = Some(thread);
                }
            }
            true
        } else {
            false
        }
    }

    // ========================================================================
    // EGL resource management
    // ========================================================================

    pub fn insert_egl_resources(
        surface_id: ObjectId,
        resources: crate::rendering::EglSurfaceResources,
    ) {
        EGL_RESOURCES.with(|map| {
            map.borrow_mut().insert(surface_id.clone(), resources);
        });
    }

    pub fn with_egl_resources<R, F>(surface_id: &ObjectId, f: F) -> Option<R>
    where
        F: FnOnce(&mut crate::rendering::EglSurfaceResources) -> R,
    {
        EGL_RESOURCES.with(|map| map.borrow_mut().get_mut(surface_id).map(f))
    }

    pub fn remove_egl_resources(surface_id: &ObjectId) {
        let _ = EGL_RESOURCES.try_with(|map| {
            map.borrow_mut().remove(surface_id);
        });
    }

    // ========================================================================
    // Initialization and queue handle
    // ========================================================================

    pub(super) fn init<A: App + 'static>(
        context_data: &AppContextData,
        queue_handle: &QueueHandle<AppData<A>>,
    ) {
        APP_CONTEXT_PTR.with(|ptr| {
            *ptr.borrow_mut() = Some(context_data as *const AppContextData);
        });

        let qh_clone = queue_handle.clone();
        TYPED_QUEUE_HANDLE.with(|qh| {
            *qh.borrow_mut() = Some(Box::new(qh_clone));
        });

        let manager = context_data.kde_appmenu_manager.clone();
        let qh_clone = queue_handle.clone();
        APPMENU_FN.with(|make| {
            *make.borrow_mut() = Some(Box::new(move |surface: &wl_surface::WlSurface| {
                manager
                    .as_ref()
                    .map(|manager| manager.create(surface, &qh_clone, ()))
            }));
        });

        let qh_clone = queue_handle.clone();
        FRAME_REQUEST_FN.with(|frame_fn| {
            *frame_fn.borrow_mut() = Some(Box::new(move |surface: &wl_surface::WlSurface| {
                surface.frame(&qh_clone, FrameCallbackData(surface.clone()));
            }));
        });
    }

    pub fn queue_handle_typed<A: App + 'static>() -> &'static QueueHandle<AppData<A>> {
        TYPED_QUEUE_HANDLE.with(|qh| {
            let boxed_any = qh.borrow();
            let any_ref = boxed_any.as_ref().expect("AppContext not initialized");
            let qh_ref = any_ref
                .downcast_ref::<QueueHandle<AppData<A>>>()
                .expect("Queue handle type mismatch - wrong App type?");
            unsafe { &*(qh_ref as *const QueueHandle<AppData<A>>) }
        })
    }

    pub fn queue_handle() -> &'static QueueHandle<AppData<super::DefaultApp>> {
        Self::queue_handle_typed::<super::DefaultApp>()
    }

    /// Ask the compositor to bring `surface` forward and give it the keyboard.
    ///
    /// `token` is an activation token handed over by whoever asked for the
    /// window — a launcher's `XDG_ACTIVATION_TOKEN`. Without one a token is
    /// requested here, carrying the pointer's last enter serial when there is one; the
    /// compositor decides whether to honour it (Otto does for a request made
    /// right after a press). Nothing happens on a compositor without
    /// xdg-activation.
    pub fn activate(surface: &wl_surface::WlSurface, token: Option<String>) {
        Self::with_global(|ctx| {
            let Some(activation) = &ctx.data.xdg_activation else {
                tracing::debug!("no xdg_activation_v1; cannot bring a window forward");
                return;
            };
            match token {
                Some(token) => activation.activate(token, surface),
                None => {
                    let request =
                        activation.get_activation_token(Self::queue_handle(), surface.clone());
                    request.set_surface(surface);
                    let serial = LAST_POINTER_ENTER_SERIAL.with(|s| *s.borrow());
                    if let Some(seat) = ctx.data.seat_state.seats().next() {
                        if serial != 0 {
                            request.set_serial(serial, &seat);
                        }
                    }
                    request.commit();
                }
            }
            if let Err(err) = ctx.data.connection.flush() {
                tracing::warn!(%err, "could not flush an activation request");
            }
        });
    }

    /// Return the theme matching the current system color scheme.
    ///
    /// Reads the value maintained by the background color-scheme watcher started
    /// by `AppRunner`. Falls back to the light theme when no preference is set.
    pub fn current_theme() -> crate::theme::Theme {
        use crate::theme::Theme;
        Theme::for_scheme(crate::color_scheme::current_color_scheme())
    }

    // ========================================================================
    // Cursor shape (wp_cursor_shape_v1)
    // ========================================================================

    pub(crate) fn set_last_pointer_enter_serial(serial: u32) {
        LAST_POINTER_ENTER_SERIAL.with(|s| *s.borrow_mut() = serial);
    }

    pub(crate) fn ensure_cursor_shape_device<A: super::App + 'static>(
        context_data: &AppContextData,
        pointer: &wayland_client::protocol::wl_pointer::WlPointer,
        qh: &QueueHandle<super::AppData<A>>,
    ) {
        CURSOR_SHAPE_DEVICE.with(|d| {
            if d.borrow().is_some() {
                return;
            }
            if let Some(ref manager) = context_data.cursor_shape_manager {
                let device = manager.get_pointer(pointer, qh, ());
                *d.borrow_mut() = Some(device);
            }
        });
    }

    /// Set the cursor to a picture the app drew, for a shape the theme has no
    /// name for. Like [`Self::set_cursor_shape`], call it from pointer
    /// handling; the picture goes up when the pointer batch ends, and only
    /// when it differs from the one showing.
    pub fn set_cursor_image(image: CursorImage) {
        PENDING_CURSOR_IMAGE.with(|pending| *pending.borrow_mut() = Some(image));
    }

    /// Put up a drawn cursor asked for during the batch just handled.
    pub(crate) fn apply_cursor_image<A: super::App + 'static>(
        context_data: &AppContextData,
        pointer: &wayland_client::protocol::wl_pointer::WlPointer,
        qh: &QueueHandle<super::AppData<A>>,
    ) {
        use smithay_client_toolkit::shm::slot::SlotPool;
        use wayland_client::protocol::wl_shm;

        let Some(image) = PENDING_CURSOR_IMAGE.with(|pending| pending.borrow_mut().take()) else {
            return;
        };
        let serial = LAST_POINTER_ENTER_SERIAL.with(|s| *s.borrow());
        CURSOR_IMAGE.with(|current| {
            let mut current = current.borrow_mut();
            if let Some(state) = current.as_ref().filter(|state| state.key == image.key) {
                // The same picture: only show it again, as a shape set since
                // may have replaced it.
                pointer.set_cursor(
                    serial,
                    Some(&state.surface),
                    image.hotspot.0,
                    image.hotspot.1,
                );
                return;
            }
            let stride = image.width as i32 * 4;
            let bytes = (stride * image.height as i32) as usize;
            if image.pixels.len() < bytes {
                tracing::warn!(key = image.key, "a cursor image smaller than its size says");
                return;
            }
            let (surface, mut pool) = match current.take() {
                Some(state) => (state.surface, state.pool),
                None => {
                    let surface = context_data.compositor_state.create_surface(qh);
                    let Ok(pool) = SlotPool::new(bytes.max(4096), &context_data.shm_state) else {
                        tracing::warn!("no shared memory for a cursor image");
                        return;
                    };
                    (surface, pool)
                }
            };
            let Ok((buffer, canvas)) = pool.create_buffer(
                image.width as i32,
                image.height as i32,
                stride,
                wl_shm::Format::Argb8888,
            ) else {
                tracing::warn!("no buffer for a cursor image");
                return;
            };
            canvas[..bytes].copy_from_slice(&image.pixels[..bytes]);
            if buffer.attach_to(&surface).is_err() {
                return;
            }
            surface.set_buffer_scale(image.scale.max(1) as i32);
            surface.damage_buffer(0, 0, image.width as i32, image.height as i32);
            surface.commit();
            pointer.set_cursor(serial, Some(&surface), image.hotspot.0, image.hotspot.1);
            *current = Some(CursorImageState {
                key: image.key,
                surface,
                pool,
                _buffer: buffer,
            });
        });
    }

    /// Set the cursor shape for the current pointer.
    ///
    /// Uses `wp_cursor_shape_v1` — no bitmap loading needed.
    /// Call this from `on_pointer_event` on Enter/Motion events.
    pub fn set_cursor_shape(
        shape: wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::Shape,
    ) {
        // A named shape replaces a drawn cursor asked for in the same batch.
        PENDING_CURSOR_IMAGE.with(|pending| *pending.borrow_mut() = None);
        let serial = LAST_POINTER_ENTER_SERIAL.with(|s| *s.borrow());
        CURSOR_SHAPE_DEVICE.with(|d| {
            if let Some(ref device) = *d.borrow() {
                device.set_shape(serial, shape);
            }
        });
    }

    // ========================================================================
    // Callback registration (public API for components)
    // ========================================================================

    pub fn current_surface_configure() -> Option<(ObjectId, WindowConfigure, u32)> {
        CURRENT_CONFIGURE.with(|cfg| cfg.borrow().clone())
    }

    pub fn register_configure_handler<F>(handler: F)
    where
        F: FnMut() + 'static,
    {
        CONFIGURE_HANDLERS.with(|handlers| {
            handlers.borrow_mut().push(Box::new(handler));
        });
    }

    pub fn register_pointer_callback<F>(callback: F)
    where
        F: FnMut(&[smithay_client_toolkit::seat::pointer::PointerEvent]) + 'static,
    {
        POINTER_CALLBACKS.with(|callbacks| {
            callbacks.borrow_mut().push(Box::new(callback));
        });
    }

    /// Run `callback` once at the end of every pointer batch, after every
    /// registered pointer callback and after the app's own
    /// `on_pointer_event`.
    ///
    /// This is where a popup decides whether a press landed outside it: the
    /// decision has to be made *after* the owner of the control under the
    /// pointer has had the batch, so a field toggling its own menu shut is
    /// not undone, and it must not wait for a later batch, which may never
    /// come.
    pub fn register_pointer_batch_end_callback<F>(callback: F)
    where
        F: FnMut() + 'static,
    {
        POINTER_BATCH_END_CALLBACKS.with(|callbacks| {
            callbacks.borrow_mut().push(Box::new(callback));
        });
    }

    /// Subscribe to keyboard-focus loss. The callback receives the id of the
    /// `wl_surface` that lost focus — note that with an active popup grab that
    /// is the *popup's* surface, not the toplevel's.
    pub fn register_keyboard_leave_callback<F>(callback: F)
    where
        F: FnMut(&ObjectId) + 'static,
    {
        KEYBOARD_LEAVE_CALLBACKS.with(|callbacks| {
            callbacks.borrow_mut().push(Box::new(callback));
        });
    }

    /// Subscribe to modifier changes: a menu swapping in its alternate items
    /// while Cmd is held. The callback returns whether it still wants them,
    /// so one that outlives its owner can drop out rather than pile up.
    pub fn register_modifiers_callback<F>(callback: F)
    where
        F: FnMut(super::Modifiers) -> bool + 'static,
    {
        MODIFIERS_CALLBACKS.with(|callbacks| {
            callbacks.borrow_mut().push(Box::new(callback));
        });
    }

    pub fn register_window(window: crate::components::window::Window) {
        WINDOWS.with(|windows| {
            let mut windows = windows.borrow_mut();
            // A window closed while it was registered leaves a husk behind —
            // no surface, nothing to draw — so it is swept up here rather
            // than being walked over on every update for the rest of the
            // process's life.
            windows.retain(crate::components::window::Window::is_alive);
            windows.push(window);
        });
    }

    /// Claim the compositor's close request for one window.
    ///
    /// Without a handler a close request is the *application's* — the runner
    /// asks `App::on_close` and, if it agrees, exits. That is right for the
    /// window an application is, and wrong for every secondary window it
    /// opens: closing an inspector is not quitting.
    pub fn register_close_handler<F>(surface_id: ObjectId, handler: F)
    where
        F: FnMut() + 'static,
    {
        CLOSE_HANDLERS.with(|handlers| {
            handlers.borrow_mut().insert(surface_id, Box::new(handler));
        });
    }

    pub fn unregister_close_handler(surface_id: &ObjectId) {
        CLOSE_HANDLERS.with(|handlers| {
            handlers.borrow_mut().remove(surface_id);
        });
    }

    /// Run the close handler for `surface_id`, if it has one. Returns whether
    /// the window took the request.
    pub(crate) fn dispatch_close_request(surface_id: &ObjectId) -> bool {
        // Taken out of the map for the call: a handler that closes its own
        // window unregisters itself, and doing that while the map is borrowed
        // would panic.
        let handler = CLOSE_HANDLERS.with(|handlers| handlers.borrow_mut().remove(surface_id));
        let Some(mut handler) = handler else {
            return false;
        };
        handler();
        // Unless the handler already dropped the window, it is still up and
        // still owns its next close request.
        CLOSE_HANDLERS.with(|handlers| {
            let mut handlers = handlers.borrow_mut();
            handlers.entry(surface_id.clone()).or_insert(handler);
        });
        true
    }

    pub fn register_popup_configure_callback<F>(surface_id: ObjectId, callback: F)
    where
        F: FnOnce(u32) + 'static,
    {
        POPUP_CONFIGURE_CALLBACKS.with(|callbacks| {
            callbacks
                .borrow_mut()
                .insert(surface_id, Box::new(callback));
        });
    }

    pub fn register_popup_done_callback<F>(surface_id: ObjectId, callback: F)
    where
        F: FnOnce() + 'static,
    {
        POPUP_DONE_CALLBACKS.with(|callbacks| {
            callbacks
                .borrow_mut()
                .insert(surface_id, Box::new(callback));
        });
    }

    pub fn register_layer_shell_configure_callback<F>(surface_id: ObjectId, callback: F)
    where
        F: FnMut(i32, i32, u32) + 'static,
    {
        LAYER_SHELL_CONFIGURE_CALLBACKS.with(|callbacks| {
            callbacks
                .borrow_mut()
                .insert(surface_id, Box::new(callback));
        });
    }

    pub fn register_layer_configure_callback<F>(surface_id: ObjectId, callback: F)
    where
        F: FnMut(i32, i32, u32) + 'static,
    {
        Self::register_layer_shell_configure_callback(surface_id, callback);
    }

    /// Drop the configure callback of a layer surface that is going away.
    pub fn unregister_layer_configure_callback(surface_id: &ObjectId) {
        let _ = LAYER_SHELL_CONFIGURE_CALLBACKS.try_with(|callbacks| {
            callbacks.borrow_mut().remove(surface_id);
        });
    }

    /// Called when the compositor configures a session lock surface. Keyed by
    /// the `ext_session_lock_surface_v1` object.
    pub fn register_lock_surface_configure_callback<F>(lock_surface_id: ObjectId, callback: F)
    where
        F: FnMut(i32, i32, u32) + 'static,
    {
        LOCK_SURFACE_CONFIGURE_CALLBACKS.with(|callbacks| {
            callbacks
                .borrow_mut()
                .insert(lock_surface_id, Box::new(callback));
        });
    }

    /// Called with every event the compositor sends a side canvas item.
    /// Keyed by the `otto_canvas_item_v1` object.
    pub fn register_canvas_item_callback<F>(item_id: ObjectId, callback: F)
    where
        F: FnMut(crate::surfaces::CanvasItemEvent) + 'static,
    {
        CANVAS_ITEM_CALLBACKS.with(|callbacks| {
            callbacks.borrow_mut().insert(item_id, Box::new(callback));
        });
    }

    /// Drop the callback of a canvas item that is going away.
    pub fn unregister_canvas_item_callback(item_id: &ObjectId) {
        let _ = CANVAS_ITEM_CALLBACKS.try_with(|callbacks| {
            callbacks.borrow_mut().remove(item_id);
        });
    }

    /// Hand `event` to the canvas item's callback. The callback is taken out
    /// of the table while it runs, so it may register or drop callbacks of
    /// its own.
    pub(crate) fn dispatch_canvas_item_event(
        item_id: &ObjectId,
        event: crate::surfaces::CanvasItemEvent,
    ) {
        let taken = CANVAS_ITEM_CALLBACKS.with(|callbacks| callbacks.borrow_mut().remove(item_id));
        if let Some(mut callback) = taken {
            callback(event);
            CANVAS_ITEM_CALLBACKS.with(|callbacks| {
                callbacks
                    .borrow_mut()
                    .entry(item_id.clone())
                    .or_insert(callback);
            });
        }
    }

    pub fn unregister_lock_surface_configure_callback(lock_surface_id: &ObjectId) {
        let _ = LOCK_SURFACE_CONFIGURE_CALLBACKS.try_with(|callbacks| {
            callbacks.borrow_mut().remove(lock_surface_id);
        });
    }

    pub fn register_frame_callback<F>(surface_id: ObjectId, callback: F)
    where
        F: FnMut() + 'static,
    {
        FRAME_CALLBACKS.with(|callbacks| {
            callbacks
                .borrow_mut()
                .insert(surface_id, Box::new(callback));
        });
    }

    /// Forgets `surface_id`'s frame callback, and whatever it holds.
    ///
    /// A window does this as it closes; see
    /// [`Window::close`](crate::components::window::Window::close). Called from
    /// inside a frame callback, while the table is in use, the callback stays.
    pub fn unregister_frame_callback(surface_id: &ObjectId) {
        let _ = FRAME_CALLBACKS.try_with(|callbacks| match callbacks.try_borrow_mut() {
            Ok(mut callbacks) => {
                callbacks.remove(surface_id);
            }
            Err(_) => tracing::debug!("frame callbacks in use; one stays registered"),
        });
    }

    pub fn register_transaction_completion_callback(
        transaction_id: ObjectId,
        callback: Box<dyn FnOnce()>,
    ) {
        TRANSACTION_COMPLETION_CALLBACKS.with(|callbacks| {
            callbacks.borrow_mut().insert(transaction_id, callback);
        });
    }

    pub fn request_frame(surface: &wl_surface::WlSurface) {
        FRAME_REQUEST_FN.with(|frame_fn| {
            if let Some(f) = frame_fn.borrow().as_ref() {
                f(surface);
            }
        });
    }

    pub fn request_initial_frame(surface: &wl_surface::WlSurface) {
        Self::request_frame(surface);
    }

    /// Note that `style` augments `surface`, so a `desktop_frame` arriving on
    /// the style object can be filed against the window it is about.
    ///
    /// Called where a style is created for a surface that is a window — a
    /// toplevel or a layer surface. A popup or a subsurface never receives a
    /// desktop position, so registering one would only be misleading.
    pub fn note_style_surface(style: &ObjectId, surface: &ObjectId) {
        STYLE_SURFACES.with(|styles| {
            styles.borrow_mut().insert(style.clone(), surface.clone());
        });
    }

    /// Record where the compositor says it is drawing a window.
    pub(crate) fn set_desktop_frame(style: &ObjectId, frame: (f32, f32, f32, f32)) {
        let surface = STYLE_SURFACES.with(|styles| styles.borrow().get(style).cloned());
        let Some(surface) = surface else {
            return;
        };
        DESKTOP_FRAMES.with(|frames| {
            frames.borrow_mut().insert(surface, frame);
        });
    }

    /// Where the compositor is drawing this window on the desktop, in physical
    /// pixels — `None` until it has said, and on a compositor that does not
    /// speak version 4 of the style protocol, never.
    ///
    /// The desktop's coordinate space, not the window's: this is the one thing
    /// a Wayland client cannot work out for itself, and without it a window
    /// cannot answer "what is at this point on the screen" — which is how an
    /// assistive technology reads a desktop. See
    /// [`crate::accessibility`].
    pub fn desktop_frame(surface: &ObjectId) -> Option<(f32, f32, f32, f32)> {
        DESKTOP_FRAMES.with(|frames| frames.borrow().get(surface).copied())
    }

    /// Remember the serial of an input event, for a request that needs one
    /// later.
    pub(crate) fn note_input_serial(serial: u32) {
        LAST_INPUT_SERIAL.with(|last| last.set(serial));
    }

    /// The serial of the most recent input event, or 0 if there has not been
    /// one.
    ///
    /// Opening a pop-up needs a serial the compositor recognises, and the
    /// press that asked for it is usually right there. This is for the cases
    /// where it is not: an assistive technology asking for a control to be
    /// activated sends no input event of its own, and a request carrying no
    /// serial at all would simply be refused.
    pub fn last_input_serial() -> u32 {
        LAST_INPUT_SERIAL.with(|last| last.get())
    }

    /// Record the output geometry the compositor reported for a style surface.
    pub fn set_output_frame(style: &ObjectId, frame: (f32, f32, f32, f32)) {
        OUTPUT_FRAMES.with(|frames| {
            frames.borrow_mut().insert(style.clone(), frame);
        });
    }

    /// Record that `surface` has entered `output` (`wl_surface.enter`).
    pub(crate) fn note_surface_enter(surface: &ObjectId, output: &wl_output::WlOutput) {
        SURFACE_OUTPUTS.with(|outputs| {
            let mut outputs = outputs.borrow_mut();
            let on = outputs.entry(surface.clone()).or_default();
            on.retain(|o| o != output);
            on.push(output.clone());
        });
    }

    /// Record that `surface` has left `output` (`wl_surface.leave`).
    pub(crate) fn note_surface_leave(surface: &ObjectId, output: &wl_output::WlOutput) {
        SURFACE_OUTPUTS.with(|outputs| {
            let mut outputs = outputs.borrow_mut();
            if let Some(on) = outputs.get_mut(surface) {
                on.retain(|o| o != output);
                if on.is_empty() {
                    outputs.remove(surface);
                }
            }
        });
    }

    /// The output `surface` most recently entered and is still on, if the
    /// compositor has said.
    ///
    /// What a surface that belongs with a window but is not part of it — an
    /// overlay opened from the window — is created on, so it comes up on the
    /// display the window is on rather than wherever the pointer is.
    pub fn surface_output(surface: &ObjectId) -> Option<wl_output::WlOutput> {
        SURFACE_OUTPUTS.with(|outputs| outputs.borrow().get(surface)?.last().cloned())
    }

    /// Forget what the compositor last said, so [`AppContext::output_frame`]
    /// reads `None` until a fresh answer arrives.
    ///
    /// The answer is relative to the surface's parent, so moving the window
    /// invalidates it. A caller that is about to ask again clears it first,
    /// which is how it can tell the new reply from the old one.
    pub fn clear_output_frame(style: &ObjectId) {
        OUTPUT_FRAMES.with(|frames| {
            frames.borrow_mut().remove(style);
        });
    }

    /// Where the output is, in the coordinates this surface's positions are
    /// set in — `None` until the compositor has answered a
    /// `request_output_frame`.
    ///
    /// This is the one thing a Wayland client cannot work out for itself: it
    /// is never told where its own window sits, so a surface that has to be
    /// placed against the display rather than against its parent has to ask.
    pub fn output_frame(style: &ObjectId) -> Option<(f32, f32, f32, f32)> {
        OUTPUT_FRAMES.with(|frames| frames.borrow().get(style).copied())
    }

    /// Ask for a frame callback and remember that one is outstanding.
    ///
    /// Painting again before that callback arrives only queues work the
    /// compositor has not asked for, so a client with continuous content
    /// should hold off while [`AppContext::frame_in_flight`] is true.
    /// Ask for a frame callback for a paint that is about to be committed, and
    /// hold the next paint until the compositor answers.
    ///
    /// Called just before the commit that carries it. One outstanding request
    /// per surface: a second would only deliver a second callback for the same
    /// frame, running a frame loop twice.
    pub fn request_throttled_frame(surface: &wl_surface::WlSurface) {
        use wayland_client::Proxy;

        Self::request_loop_frame(surface);
        FRAMES_IN_FLIGHT.with(|surfaces| {
            surfaces
                .borrow_mut()
                .insert(surface.id(), std::time::Instant::now());
        });
    }

    /// Ask for a frame callback without claiming a paint is on its way.
    ///
    /// The request takes effect with whatever the surface commits next, so it
    /// must not hold that commit back: a surface that has not painted yet, or
    /// that paints only because this callback asked it to, would otherwise
    /// wait for an answer to a request it never sent.
    pub(crate) fn request_loop_frame(surface: &wl_surface::WlSurface) {
        use wayland_client::Proxy;

        let first = FRAMES_REQUESTED.with(|surfaces| surfaces.borrow_mut().insert(surface.id()));
        if first {
            Self::request_frame(surface);
        }
    }

    /// Make `surface`'s frame callback run on every frame the compositor
    /// presents, not only on frames the surface itself commits.
    ///
    /// For content that animates on its own clock. A callback registered
    /// without this runs once per frame the surface paints, which is what a
    /// window that repaints on demand wants: nothing wakes it while it is idle.
    pub fn register_frame_loop(surface: &wl_surface::WlSurface) {
        use wayland_client::Proxy;

        FRAME_LOOPS.with(|loops| {
            loops.borrow_mut().insert(surface.id());
        });
        Self::request_loop_frame(surface);
    }

    pub(crate) fn has_frame_loop(surface_id: &ObjectId) -> bool {
        FRAME_LOOPS.with(|loops| loops.borrow().contains(surface_id))
    }

    /// Whether a painted frame committed on this surface has yet to be
    /// presented.
    ///
    /// A frame unanswered for [`FRAME_ANSWER_TIMEOUT`] no longer counts. The
    /// compositor answers every frame it shows, but a surface it never shows —
    /// one whose parent went away, a compositor that sends no callbacks for
    /// what is out of sight — would otherwise hold everything paced on it for
    /// good: a pane that never scrolls again, a card that never repaints.
    pub fn frame_in_flight(surface_id: &ObjectId) -> bool {
        FRAMES_IN_FLIGHT.with(|surfaces| {
            surfaces
                .borrow()
                .get(surface_id)
                .is_some_and(|committed| still_in_flight(committed.elapsed()))
        })
    }

    /// Whether the surface told the compositor every pixel it paints is
    /// opaque. Only such a surface gets subpixel text: a pixel has one alpha
    /// on the way to the screen, and text whose red, green and blue cover
    /// different amounts of it fringes wherever what is under it shows
    /// through.
    pub(crate) fn surface_is_opaque(surface_id: &ObjectId) -> bool {
        OPAQUE_SURFACES.with(|surfaces| surfaces.borrow().contains(surface_id))
    }

    pub(crate) fn set_surface_opaque(surface_id: &ObjectId, opaque: bool) {
        OPAQUE_SURFACES.with(|surfaces| {
            let mut surfaces = surfaces.borrow_mut();
            if opaque {
                surfaces.insert(surface_id.clone());
            } else {
                surfaces.remove(surface_id);
            }
        });
    }

    /// The compositor answered the surface's frame request.
    pub(crate) fn clear_frame_in_flight(surface_id: &ObjectId) {
        FRAMES_REQUESTED.with(|surfaces| {
            surfaces.borrow_mut().remove(surface_id);
        });
        FRAMES_IN_FLIGHT.with(|surfaces| {
            if let Some(committed) = surfaces.borrow_mut().remove(surface_id) {
                tracing::debug!(
                    target: "otto_kit::frame",
                    ?surface_id,
                    ms = committed.elapsed().as_millis(),
                    "frame answered"
                );
            }
        });
    }

    /// Forget everything kept about a surface that is being destroyed: its
    /// callback will never come, and its id may be handed to a new surface.
    ///
    /// Tolerates being called from inside a frame callback, where the
    /// callback table is borrowed, and during thread teardown.
    pub(crate) fn forget_surface(surface_id: &ObjectId) {
        let _ = FRAMES_REQUESTED.try_with(|surfaces| {
            if let Ok(mut surfaces) = surfaces.try_borrow_mut() {
                surfaces.remove(surface_id);
            }
        });
        let _ = FRAMES_IN_FLIGHT.try_with(|surfaces| {
            if let Ok(mut surfaces) = surfaces.try_borrow_mut() {
                surfaces.remove(surface_id);
            }
        });
        let _ = FRAME_LOOPS.try_with(|loops| {
            if let Ok(mut loops) = loops.try_borrow_mut() {
                loops.remove(surface_id);
            }
        });
        let _ = SURFACE_OUTPUTS.try_with(|outputs| {
            if let Ok(mut outputs) = outputs.try_borrow_mut() {
                outputs.remove(surface_id);
            }
        });
        let _ = OPAQUE_SURFACES.try_with(|surfaces| {
            if let Ok(mut surfaces) = surfaces.try_borrow_mut() {
                surfaces.remove(surface_id);
            }
        });
        super::surface_scale::forget(surface_id);
    }

    /// Wake the main event loop from any thread.
    ///
    /// Background tasks (tokio, threads) should call this after updating
    /// shared state so the main loop re-enters `on_update` promptly.
    /// Safe to call multiple times — extra wakeups are harmless.
    pub fn request_wakeup() {
        use std::os::fd::AsRawFd;
        let (_, write_fd) = init_wakeup_pipe();
        // Best-effort write; EAGAIN/EPIPE are fine (pipe already has data).
        unsafe { libc::write(write_fd.as_raw_fd(), b"w".as_ptr() as *const _, 1) };
    }

    /// Call `callback` once on the run loop at `at` or soon after.
    ///
    /// The loop wakes for it on its own: nothing has to be returned from
    /// `App::idle_timeout`. A time already past runs on the loop's next pass,
    /// outside whatever dispatch is going on now, which makes it the place to
    /// create a surface asked for from inside a pointer or key handler.
    pub fn add_timeout(at: std::time::Instant, callback: impl FnOnce() + 'static) -> TimeoutId {
        let id = TimeoutId(NEXT_TIMEOUT_ID.with(|next| {
            let id = next.get();
            next.set(id.wrapping_add(1));
            id
        }));
        TIMEOUTS.with(|timeouts| {
            timeouts.borrow_mut().push(Timeout {
                id,
                at,
                callback: Box::new(callback),
            });
        });
        id
    }

    /// Drop a timeout before it runs. One that has run already is ignored.
    pub fn cancel_timeout(id: TimeoutId) {
        TIMEOUTS.with(|timeouts| timeouts.borrow_mut().retain(|timeout| timeout.id != id));
    }

    /// When the earliest waiting timeout is due.
    pub(crate) fn next_timeout() -> Option<std::time::Instant> {
        TIMEOUTS.with(|timeouts| timeouts.borrow().iter().map(|timeout| timeout.at).min())
    }

    /// Run every timeout due by `now`, earliest first. Taken out of the list
    /// before any runs, so a callback may add or cancel others.
    pub(crate) fn run_due_timeouts(now: std::time::Instant) {
        let mut due: Vec<Timeout> = TIMEOUTS.with(|timeouts| {
            let mut timeouts = timeouts.borrow_mut();
            let (due, waiting) = std::mem::take(&mut *timeouts)
                .into_iter()
                .partition(|timeout| timeout.at <= now);
            *timeouts = waiting;
            due
        });
        due.sort_by_key(|timeout| timeout.at);
        for timeout in due {
            (timeout.callback)();
        }
    }

    /// Ask the run loop to stop.
    ///
    /// The loop finishes the current iteration and flushes first, so a request
    /// made just before this — a screen locker's `unlock` — reaches the
    /// compositor rather than dying with the connection.
    pub fn request_exit() {
        EXIT_REQUESTED.store(true, std::sync::atomic::Ordering::Relaxed);
        Self::request_wakeup();
    }

    pub(crate) fn exit_requested() -> bool {
        EXIT_REQUESTED.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Return the raw read fd for the wakeup pipe (for poll integration).
    pub(crate) fn wakeup_read_fd() -> std::os::unix::io::RawFd {
        use std::os::fd::AsRawFd;
        let (read_fd, _) = init_wakeup_pipe();
        read_fd.as_raw_fd()
    }

    /// Drain all pending bytes from the wakeup pipe.
    pub(crate) fn drain_wakeup() {
        use std::os::fd::AsRawFd;
        let (read_fd, _) = init_wakeup_pipe();
        let mut buf = [0u8; 64];
        loop {
            let n =
                unsafe { libc::read(read_fd.as_raw_fd(), buf.as_mut_ptr() as *mut _, buf.len()) };
            if n <= 0 {
                break;
            }
        }
    }

    // ========================================================================
    // Event dispatch (called by handlers in mod.rs)
    // ========================================================================

    pub(crate) fn dispatch_frame_callback(surface_id: &ObjectId) {
        FRAME_CALLBACKS.with(|callbacks| {
            if let Some(callback) = callbacks.borrow_mut().get_mut(surface_id) {
                callback();
            }
        });
    }

    pub(crate) fn set_current_configure(id: ObjectId, configure: WindowConfigure, serial: u32) {
        CURRENT_CONFIGURE.with(|cfg| {
            *cfg.borrow_mut() = Some((id, configure, serial));
        });
    }

    pub(crate) fn dispatch_configure_handlers() {
        CONFIGURE_HANDLERS.with(|handlers| {
            for handler in handlers.borrow_mut().iter_mut() {
                handler();
            }
        });
    }

    pub(crate) fn clear_current_configure() {
        CURRENT_CONFIGURE.with(|cfg| {
            *cfg.borrow_mut() = None;
        });
    }

    pub(crate) fn dispatch_pointer_callbacks(
        events: &[smithay_client_toolkit::seat::pointer::PointerEvent],
    ) {
        POINTER_CALLBACKS.with(|callbacks| {
            for callback in callbacks.borrow_mut().iter_mut() {
                callback(events);
            }
        });
    }

    pub(crate) fn dispatch_pointer_batch_end() {
        POINTER_BATCH_END_CALLBACKS.with(|callbacks| {
            // Taken out of the RefCell first: a callback closing a popup can
            // register further callbacks, and would otherwise borrow this
            // list while it is still borrowed here.
            let mut taken = std::mem::take(&mut *callbacks.borrow_mut());
            for callback in taken.iter_mut() {
                callback();
            }
            let mut slot = callbacks.borrow_mut();
            taken.append(&mut slot);
            *slot = taken;
        });
    }

    pub(crate) fn dispatch_modifiers(modifiers: super::Modifiers) {
        MODIFIERS_CALLBACKS.with(|callbacks| {
            // Taken out of the cell first: a callback may register another.
            let mut taken = std::mem::take(&mut *callbacks.borrow_mut());
            taken.retain_mut(|callback| callback(modifiers));
            let mut slot = callbacks.borrow_mut();
            taken.append(&mut slot);
            *slot = taken;
        });
    }

    pub(crate) fn dispatch_keyboard_leave(surface_id: &ObjectId) {
        KEYBOARD_LEAVE_CALLBACKS.with(|callbacks| {
            // Copy out of the RefCell borrow first: a callback may close a menu,
            // which can register further callbacks.
            let mut taken = std::mem::take(&mut *callbacks.borrow_mut());
            for callback in taken.iter_mut() {
                callback(surface_id);
            }
            let mut slot = callbacks.borrow_mut();
            taken.append(&mut slot);
            *slot = taken;
        });
    }

    pub(crate) fn dispatch_popup_configure(surface_id: &ObjectId, serial: u32) {
        POPUP_CONFIGURE_CALLBACKS.with(|callbacks| {
            if let Some(callback) = callbacks.borrow_mut().remove(surface_id) {
                callback(serial);
            }
        });
    }

    pub(crate) fn dispatch_popup_done(surface_id: &ObjectId) {
        POPUP_DONE_CALLBACKS.with(|callbacks| {
            if let Some(callback) = callbacks.borrow_mut().remove(surface_id) {
                callback();
            }
        });
    }

    pub(crate) fn dispatch_layer_configure(
        surface_id: &ObjectId,
        width: i32,
        height: i32,
        serial: u32,
    ) {
        LAYER_SHELL_CONFIGURE_CALLBACKS.with(|callbacks| {
            if let Some(callback) = callbacks.borrow_mut().get_mut(surface_id) {
                callback(width, height, serial);
            }
        });
    }

    pub(crate) fn dispatch_lock_surface_configure(
        lock_surface_id: &ObjectId,
        width: i32,
        height: i32,
        serial: u32,
    ) {
        LOCK_SURFACE_CONFIGURE_CALLBACKS.with(|callbacks| {
            if let Some(callback) = callbacks.borrow_mut().get_mut(lock_surface_id) {
                callback(width, height, serial);
            }
        });
    }

    pub(crate) fn dispatch_transaction_completed(transaction_id: &ObjectId) {
        TRANSACTION_COMPLETION_CALLBACKS.with(|callbacks| {
            if let Some(callback) = callbacks.borrow_mut().remove(transaction_id) {
                callback();
            }
        });
    }

    // ========================================================================
    // Keyboard focus
    // ========================================================================

    /// Works on a surface's focus ring, creating it on first use.
    ///
    /// Called from the application's build pass to declare what can be focused
    /// (`begin`, `add`.., `end`) and again while drawing to ask what is.
    pub fn with_focus_ring<R>(
        surface_id: &ObjectId,
        f: impl FnOnce(&mut crate::focus::FocusRing) -> R,
    ) -> R {
        FOCUS_RINGS.with(|rings| {
            let mut rings = rings.borrow_mut();
            let ring = rings.entry(surface_id.clone()).or_default();
            f(ring)
        })
    }

    /// Which control in a surface has the keyboard, if any.
    /// Moves the keyboard focus within a surface, as Tab would.
    ///
    /// What an assistive technology's `Focus` request goes through, so a
    /// screen reader moving the focus and the user pressing Tab leave the
    /// application in the same state. Returns whether the control was there to
    /// be focused.
    pub fn focus_control(surface_id: &ObjectId, id: Option<crate::focus::FocusId>) -> bool {
        FOCUS_RINGS.with(|rings| {
            let mut rings = rings.borrow_mut();
            let Some(ring) = rings.get_mut(surface_id) else {
                return false;
            };
            match id {
                Some(id) => ring.focus(id),
                None => ring.clear(),
            }
        })
    }

    pub fn focused_control(surface_id: &ObjectId) -> Option<crate::focus::FocusId> {
        FOCUS_RINGS.with(|rings| rings.borrow().get(surface_id).and_then(|r| r.focused()))
    }

    /// Drops a surface's focus ring. Called when the surface goes away.
    pub fn forget_focus_ring(surface_id: &ObjectId) {
        let _ = FOCUS_RINGS.try_with(|rings| {
            rings.borrow_mut().remove(surface_id);
        });
        let _ = KEYBOARD_FOCUS.try_with(|focus| {
            let mut focus = focus.borrow_mut();
            if focus.as_ref() == Some(surface_id) {
                *focus = None;
            }
        });
    }

    /// A new `org_kde_kwin_appmenu` for `surface`, to say where its menu is
    /// served; `None` on a compositor without the protocol, or before the
    /// app runs. Used by [`crate::app_menu::AppMenu::attach`].
    pub fn appmenu_for(
        surface: &wl_surface::WlSurface,
    ) -> Option<crate::protocols::org_kde_kwin_appmenu::OrgKdeKwinAppmenu> {
        APPMENU_FN.with(|make| make.borrow().as_ref().and_then(|make| make(surface)))
    }

    /// The surface holding the keyboard, or `None` when no window of this
    /// application does.
    /// Start watching the desktop's text cursor, and return the object doing
    /// the watching — it has to be kept alive for the events to keep coming.
    ///
    /// The compositor answers immediately, so one round trip after this call
    /// [`AppContext::text_cursor`] is worth reading. `None` when the
    /// compositor does not offer the protocol, in which case there is no caret
    /// to be had and a caller should place itself however it otherwise would.
    pub fn watch_text_cursor(
        seat: &wayland_client::protocol::wl_seat::WlSeat,
    ) -> Option<crate::protocols::otto_text_cursor_v1::OttoTextCursorV1> {
        let manager = Self::with_global(|ctx| ctx.data.otto_text_cursor_manager.clone())?;
        Some(manager.get_text_cursor(seat, Self::queue_handle(), ()))
    }

    /// Where the desktop's text cursor is, as `(x, y, width, height)` in the
    /// coordinates a fullscreen layer surface covers, or `None` when no
    /// application has reported one.
    ///
    /// Reporting a caret is optional and many applications never do, so
    /// `None` is an ordinary answer rather than a failure.
    pub fn text_cursor() -> Option<(i32, i32, i32, i32)> {
        TEXT_CURSOR.with(|caret| *caret.borrow())
    }

    pub(crate) fn set_text_cursor(caret: Option<(i32, i32, i32, i32)>) {
        TEXT_CURSOR.with(|stored| *stored.borrow_mut() = caret);
    }

    /// Tell the compositor where this application's own text caret is, as
    /// `(x, y, width, height)` in surface-local points, or `None` when nothing
    /// is being edited.
    ///
    /// Call it from the draw path, every frame, with whatever the focused
    /// field's [`TextInput::caret_rect`](crate::components::text_input::TextInput::caret_rect) says
    /// offset to where the field was drawn. A caret that has not moved sends
    /// nothing, so a per-frame call costs a comparison.
    ///
    /// This is a *report*, not input-method support: the text input is never
    /// enabled, because enabling it promises to render preedit text and take
    /// committed strings back, which the toolkit does not do yet. Otto records
    /// the rectangle either way — deliberately, so a desktop with no input
    /// method running can still put a character picker or a completion list
    /// beside the text. Whoever teaches [`TextInput`](crate::components::text_input::TextInput) about
    /// preedit should send `enable` here and handle the events.
    pub fn report_text_cursor(caret: Option<(f32, f32, f32, f32)>) {
        let Some(text_input) = Self::with_global(|ctx| ctx.data.text_input.clone()) else {
            return;
        };

        // The compositor keeps the caret against the surface holding the
        // keyboard, and drops the request outright when that is not one of
        // ours. Forgetting what we sent means the next report after focus
        // comes back goes out even if the caret never moved.
        if Self::keyboard_focus().is_none() {
            REPORTED_TEXT_CURSOR.with(|last| *last.borrow_mut() = None);
            return;
        }

        // Surface-local points, rounded out: a caret is about a point wide and
        // rounding it to nothing would leave whatever sits beside it nothing
        // to align to.
        let caret = caret.map(|(x, y, w, h)| {
            (
                x.round() as i32,
                y.round() as i32,
                (w.round() as i32).max(1),
                (h.round() as i32).max(1),
            )
        });
        let Some(caret) = caret else {
            // Nothing is being edited. There is no request for "no caret" —
            // `set_cursor_rectangle` cannot be cleared — so the last position
            // stands, which is what a panel wants anyway: it is still where
            // the text was.
            REPORTED_TEXT_CURSOR.with(|last| *last.borrow_mut() = None);
            return;
        };
        let moved =
            REPORTED_TEXT_CURSOR.with(|last| last.borrow_mut().replace(caret) != Some(caret));
        if !moved {
            return;
        }
        let (x, y, width, height) = caret;
        text_input.set_cursor_rectangle(x, y, width, height);
        text_input.commit();
    }

    /// Forget what the compositor was last told, so the next report is sent
    /// even if the caret has not moved. Called when the keyboard leaves.
    pub(crate) fn forget_reported_text_cursor() {
        REPORTED_TEXT_CURSOR.with(|last| *last.borrow_mut() = None);
    }

    pub fn keyboard_focus() -> Option<ObjectId> {
        KEYBOARD_FOCUS.with(|focus| focus.borrow().clone())
    }

    pub(crate) fn set_keyboard_focus(surface_id: Option<ObjectId>) {
        KEYBOARD_FOCUS.with(|focus| *focus.borrow_mut() = surface_id);
    }

    /// Modifier state as of the last `wl_keyboard.modifiers` event.
    pub fn current_modifiers() -> super::Modifiers {
        CURRENT_MODIFIERS.with(|modifiers| *modifiers.borrow())
    }

    pub(crate) fn set_current_modifiers(modifiers: super::Modifiers) {
        CURRENT_MODIFIERS.with(|current| *current.borrow_mut() = modifiers);
    }

    // ========================================================================
    // Accessibility
    // ========================================================================

    /// Makes a surface visible to assistive technologies.
    ///
    /// Call it once the surface exists. From then on the run loop asks the
    /// application to describe it through [`crate::App::accessibility`] —
    /// but only while something is actually listening, so a session with no
    /// screen reader pays for an idle D-Bus connection and nothing else.
    pub fn enable_accessibility(surface_id: &ObjectId) {
        A11Y_ADAPTERS.with(|adapters| {
            adapters
                .borrow_mut()
                .entry(surface_id.clone())
                .or_insert_with(crate::accessibility::SurfaceAdapter::new);
        });
    }

    /// Drops a surface's adapter, ending its AT-SPI presence.
    ///
    /// Deliberately not called when a render surface goes away: a Skia surface
    /// is rebuilt on the first configure and on every resize, while the window
    /// — and what a screen reader is reading — lives on. It ends with the
    /// window, in [`crate::components::window::Window::close`].
    pub fn disable_accessibility(surface_id: &ObjectId) {
        let _ = A11Y_ADAPTERS.try_with(|adapters| {
            adapters.borrow_mut().remove(surface_id);
        });
    }

    /// The surfaces made accessible, in no particular order.
    pub(crate) fn accessible_surfaces() -> Vec<ObjectId> {
        A11Y_ADAPTERS.with(|adapters| adapters.borrow().keys().cloned().collect())
    }

    /// Whether an assistive technology is waiting for `surface`'s tree, and
    /// whatever it has asked the application to do since the last pass.
    pub(crate) fn accessibility_pending(
        surface_id: &ObjectId,
    ) -> (bool, Vec<crate::accessibility::ActionRequest>) {
        A11Y_ADAPTERS.with(|adapters| {
            let mut adapters = adapters.borrow_mut();
            let Some(adapter) = adapters.get_mut(surface_id) else {
                return (false, Vec::new());
            };
            let wanted = adapter.mailbox.is_wanted();
            // Rebuilt when the window has painted since the last tree, or when
            // an assistive technology has just attached — not on every pass of
            // the run loop, which turns many times per frame while input and
            // wakeups arrive.
            let rebuild = wanted && (adapter.stale || !adapter.was_wanted);
            adapter.was_wanted = wanted;
            (rebuild, adapter.mailbox.take_actions())
        })
    }

    /// Something was painted, so every accessible surface's tree may be out
    /// of date.
    ///
    /// All of them rather than the one that painted: a window's content often
    /// lives in subsurfaces — a scroll pane's band — whose paints change what
    /// the window describes without the window's own surface drawing at all.
    pub(crate) fn mark_accessibility_stale() {
        A11Y_ADAPTERS.with(|adapters| {
            for adapter in adapters.borrow_mut().values_mut() {
                adapter.stale = true;
            }
        });
    }

    /// Hands a freshly built tree to the adapter.
    pub(crate) fn push_accessibility_tree(surface_id: &ObjectId, update: accesskit::TreeUpdate) {
        A11Y_ADAPTERS.with(|adapters| {
            if let Some(adapter) = adapters.borrow_mut().get_mut(surface_id) {
                adapter.update(|| update);
            }
        });
    }

    /// Tells the adapter whether its surface has the keyboard. A screen reader
    /// reads the focused window, so without this it has no reason to read any.
    pub(crate) fn set_accessibility_window_focus(surface_id: &ObjectId, focused: bool) {
        A11Y_ADAPTERS.with(|adapters| {
            if let Some(adapter) = adapters.borrow_mut().get_mut(surface_id) {
                adapter.set_window_focused(focused);
            }
        });
    }

    /// Tell a surface's adapter where its window is, so what it describes can
    /// be found by pointing at the screen.
    ///
    /// The compositor answers in physical pixels, like the rest of the style
    /// protocol; an assistive technology works in logical ones, which is also
    /// the space an application draws and describes in. Dividing here is what
    /// keeps that conversion in one place.
    ///
    /// Does nothing until the compositor has said where the window is — on one
    /// that does not speak version 4 of the style protocol, never. The tree is
    /// still published; only its coordinates are then the window's own, which
    /// is what every kit application did before this existed.
    pub(crate) fn sync_accessibility_desktop_frame(surface_id: &ObjectId) {
        let Some((x, y, width, height)) = Self::desktop_frame(surface_id) else {
            return;
        };
        let scale = Self::surface_scale(surface_id).max(0.1);
        let frame = accesskit::Rect::new(
            f64::from(x) / scale,
            f64::from(y) / scale,
            f64::from(x + width) / scale,
            f64::from(y + height) / scale,
        );
        A11Y_ADAPTERS.with(|adapters| {
            if let Some(adapter) = adapters.borrow_mut().get_mut(surface_id) {
                adapter.set_desktop_frame(frame);
            }
        });
    }

    // ========================================================================
    // Window update loop
    // ========================================================================

    /// Asks the window owning `surface_id` to paint a frame.
    ///
    /// Moving the keyboard focus changes what the window looks like — the ring
    /// is around a different control — but nothing else about the window has
    /// changed, so without this the new ring is not drawn until something else
    /// happens to repaint. See `move_focus_for_key`.
    pub fn request_window_frame(surface_id: &ObjectId) {
        WINDOWS.with(|windows| {
            for window in windows.borrow().iter() {
                if window.surface_id().as_ref() == Some(surface_id) {
                    window.request_frame();
                }
            }
        });
    }

    /// Whether `surface_id` is one of this application's toplevel windows.
    ///
    /// Popups are not registered here, and a window backed by a layer surface
    /// is not a toplevel, which is what makes this the test for "is the
    /// keyboard on something Cmd+W should close".
    pub fn is_toplevel_surface(surface_id: &ObjectId) -> bool {
        WINDOWS.with(|windows| {
            windows.borrow().iter().any(|window| {
                window.is_toplevel() && window.surface_id().as_ref() == Some(surface_id)
            })
        })
    }

    /// Re-send every window's appearance-dependent style.
    ///
    /// The corner radius and the hairline are surface state the compositor
    /// holds, not something the application redraws, so a change to either
    /// only reaches the windows already up if they are sent again — see
    /// [`crate::components::window::Window::refresh_style`].
    pub fn refresh_window_styles() {
        WINDOWS.with(|windows| {
            for window in windows.borrow().iter() {
                window.refresh_style();
                // Style is double-buffered like the rest of the surface's
                // state, so it reaches the screen on the next commit — which
                // is a frame the application has to be asked for.
                window.request_frame();
            }
        });
    }

    /// Close every window the application has.
    ///
    /// Run as the application ends, so the compositor sees each toplevel
    /// destroyed while its surfaces are still there to fade out, rather than
    /// the whole connection going at once.
    pub fn close_windows() {
        let windows = WINDOWS.with(|windows| windows.borrow().clone());
        for window in windows {
            window.close();
        }
    }

    pub fn update_windows() {
        WINDOWS.with(|windows| {
            let mut windows = windows.borrow_mut();
            windows.retain(crate::components::window::Window::is_alive);
            for window in windows.iter_mut() {
                window.update();
            }
        });
    }

    // ========================================================================
    // Shutdown
    // ========================================================================

    pub fn clear() {
        use std::sync::atomic::Ordering;

        // Stop renderer thread
        RENDERER_EXIT_FLAG.store(true, Ordering::Relaxed);
        if let Ok(mut handle) = RENDERER_THREAD.lock() {
            if let Some(thread) = handle.take() {
                let _ = thread.join();
            }
        }

        // Clean up rendering state
        SHARED_SKIA_CONTEXT.with(|ctx| *ctx.borrow_mut() = None);

        // Clean up core state
        APP_CONTEXT_PTR.with(|ptr| *ptr.borrow_mut() = None);
        TYPED_QUEUE_HANDLE.with(|qh| *qh.borrow_mut() = None);
        FRAME_REQUEST_FN.with(|f| *f.borrow_mut() = None);
        APPMENU_FN.with(|f| *f.borrow_mut() = None);
        CURRENT_CONFIGURE.with(|cfg| *cfg.borrow_mut() = None);
        WINDOWS.with(|w| w.borrow_mut().clear());

        // Clean up callback registries
        CONFIGURE_HANDLERS.with(|h| h.borrow_mut().clear());
        POINTER_CALLBACKS.with(|c| c.borrow_mut().clear());
        POINTER_BATCH_END_CALLBACKS.with(|c| c.borrow_mut().clear());
        KEYBOARD_LEAVE_CALLBACKS.with(|c| c.borrow_mut().clear());
        MODIFIERS_CALLBACKS.with(|c| c.borrow_mut().clear());
        FRAME_CALLBACKS.with(|c| c.borrow_mut().clear());
        POPUP_CONFIGURE_CALLBACKS.with(|c| c.borrow_mut().clear());
        POPUP_DONE_CALLBACKS.with(|c| c.borrow_mut().clear());
        LAYER_SHELL_CONFIGURE_CALLBACKS.with(|c| c.borrow_mut().clear());
        LOCK_SURFACE_CONFIGURE_CALLBACKS.with(|c| c.borrow_mut().clear());
        TRANSACTION_COMPLETION_CALLBACKS.with(|c| c.borrow_mut().clear());
        TIMEOUTS.with(|t| t.borrow_mut().clear());

        // Clean up EGL state
        let _ = EGL_DISPLAY.try_with(|d| *d.borrow_mut() = None);
        let _ = EGL_RESOURCES.try_with(|m| m.borrow_mut().clear());

        // Clean up renderer
        if let Ok(mut renderer) = LAYERS_RENDERER.write() {
            *renderer = None;
        }

        RENDERER_EXIT_FLAG.store(false, Ordering::Relaxed);
    }
}

/// How long a committed frame may go unanswered before nothing waits on it.
///
/// Matches the slowest rate Otto sends callbacks at, to a window out of sight,
/// so a pane in a hidden window still steps no faster than it is shown.
pub const FRAME_ANSWER_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(500);

/// Whether a frame committed `elapsed` ago still holds the next one back.
fn still_in_flight(elapsed: std::time::Duration) -> bool {
    elapsed < FRAME_ANSWER_TIMEOUT
}

#[cfg(test)]
mod frame_in_flight_tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn an_unanswered_frame_stops_holding_the_next_one_back() {
        assert!(still_in_flight(Duration::ZERO));
        assert!(still_in_flight(
            FRAME_ANSWER_TIMEOUT - Duration::from_millis(1)
        ));
        assert!(!still_in_flight(FRAME_ANSWER_TIMEOUT));
    }
}
