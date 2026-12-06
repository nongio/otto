mod application_window;

pub mod resize;

use smithay_client_toolkit::seat::pointer::PointerEvent;
use smithay_client_toolkit::shell::xdg::window::WindowConfigure;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use wayland_client::protocol::wl_seat;

use crate::app_runner::AppContext;
pub use crate::protocols::otto_surface_style_v1;
use crate::surfaces::{LayerShellSurface, SurfaceError, ToplevelSurface};
use wayland_client::Proxy;
use wayland_protocols::xdg::dialog::v1::client::xdg_dialog_v1;

pub use application_window::{ApplicationWindow, WindowLayout};

/// Corner radius of a floating window's frame, in logical points.
const FRAME_CORNER_RADIUS: f32 = 16.0;

/// Default layer augmentation - rounded corners and the palette's hairline
fn default_layer_augmentation(layer: &otto_surface_style_v1::OttoSurfaceStyleV1, radius: f32) {
    layer.set_corner_radius(radius as f64);
    layer.set_masks_to_bounds(otto_surface_style_v1::ClipMode::Enabled);
    crate::surfaces::apply_hairline_border(layer);
}

/// `DecorationVariant` as a `u8`, so a window can remember the one its frame
/// was last shaped for in an atomic.
fn variant_code(variant: crate::components::titlebar::DecorationVariant) -> u8 {
    use crate::components::titlebar::DecorationVariant;
    match variant {
        DecorationVariant::Floating => 0,
        DecorationVariant::Minimal => 1,
        DecorationVariant::Hidden => 2,
        DecorationVariant::Normal => 3,
    }
}

type CanvasDrawFn = Arc<Mutex<Option<Box<dyn FnMut(&skia_safe::Canvas) + Send>>>>;

/// When and where the last press on the title bar landed.
type PressMark = Arc<Mutex<Option<(Instant, (f32, f32))>>>;

/// How long the material takes to fade between its frosted and opaque forms,
/// in seconds.
///
/// The blend mode is switched at the opaque end of that fade, in both
/// directions, so the frost never appears or disappears in view — what the eye
/// follows is the tint thinning or thickening, and the toggle underneath it is
/// always hidden by a fully opaque cover.
const MATERIAL_FADE: f64 = 0.3;

/// How long after a press on the titlebar a second one still counts as a
/// double click, and how far it may wander in the meantime. Matches the
/// compositor's own server-side titlebar.
const DOUBLE_CLICK_INTERVAL: Duration = Duration::from_millis(400);
const DOUBLE_CLICK_SLOP: f32 = 6.0;

/// Window component using ToplevelSurface
///
/// This is a high-level window component that uses ToplevelSurface for
/// surface management while providing a simple API for window content.
///
/// A window can also be backed by a layer-shell surface instead — see
/// [`Window::from_layer_surface`]. Drawing, the layer node, pointer events,
/// frame pacing and damage work the same on either; what only a toplevel has
/// (title, move, resize, maximize, activation, the frame's corners and
/// frost) quietly does nothing on a layer.
///
/// By default, windows have rounded corners (12px radius). Use `on_layer()`
/// to customize or override the default layer augmentation.
///
/// Window uses the shared layers rendering engine from AppContext.
/// Assign a Layer node to this window to render it.
///
/// Window is Clone-able, allowing it to be shared across the application.
#[derive(Clone)]
pub struct Window {
    #[allow(clippy::arc_with_non_send_sync)]
    surface: Arc<RwLock<Option<ToplevelSurface>>>,
    /// The layer-shell surface backing this window, for a window made with
    /// [`Window::from_layer_surface`]. Exactly one of this and `surface` is
    /// set until the window is closed.
    #[allow(clippy::arc_with_non_send_sync)]
    layer: Arc<RwLock<Option<LayerShellSurface>>>,
    background_color: Arc<RwLock<skia_safe::Color>>,
    title: Arc<RwLock<String>>,
    on_draw_fn: CanvasDrawFn,
    /// Whether the application asked for a blurred backdrop. The blur is only
    /// actually asked of the compositor while the window is focused — see
    /// [`Window::set_background_blur`].
    blur_wanted: Arc<AtomicBool>,
    /// The colour the window's material is tinted with while it is frosted.
    ///
    /// Held here rather than pushed straight at the style because the window
    /// has to fade between it and its opaque form as focus comes and goes —
    /// see [`Window::update_material`]. `None` means the application never
    /// asked for a material and the background is whatever
    /// [`Window::set_background`] last set.
    material: Arc<RwLock<Option<skia_safe::Color>>>,
    /// Whether the compositor is currently frosting the surface, so a change
    /// of focus can tell which way it is going. Not the same as
    /// `blur_wanted`: this follows activation too.
    frosted: Arc<AtomicBool>,
    /// The application fades its own materials, and so owns the moment the
    /// frost may be switched — see [`Window::set_fades_own_material`].
    fades_own_material: Arc<AtomicBool>,
    /// When and where the last press on the titlebar landed, for the double
    /// click that zooms the window — see [`Window::titlebar_press`].
    last_titlebar_press: PressMark,
    /// The decoration variant the frame's corners were last shaped for, as
    /// `DecorationVariant` maps to a `u8` — see [`Window::sync_frame_corners`].
    frame_variant: Arc<AtomicU8>,
    /// The frame's corner radius while the window floats, in logical points —
    /// see [`Window::set_frame_corner_radius`]. What the window actually
    /// wears follows the decoration variant; see
    /// [`Window::frame_corner_radius`].
    frame_radius: Arc<RwLock<f32>>,
    /// The `xdg_dialog_v1` object, while the window has said it is a dialog.
    /// Held because destroying it takes the hint away again — see
    /// [`Window::set_modal`].
    dialog: Arc<RwLock<Option<xdg_dialog_v1::XdgDialogV1>>>,
}

impl Window {
    /// Create a new window with ToplevelSurface
    ///
    /// Uses AppContext to access all required Wayland states.
    /// Automatically registers with AppRunner to handle configuration.
    /// Creates sc_layer immediately if available, with default rounded corners.
    pub fn new(title: &str, width: i32, height: i32) -> Result<Self, SurfaceError> {
        // Get all required states from AppContext

        let surface = ToplevelSurface::new(title, width, height)?;

        // Apply default layer styling immediately
        if let Some(surface_style) = surface.surface_style() {
            eprintln!("Applying corner radius to window surface style");
            default_layer_augmentation(surface_style, crate::corners::radius(FRAME_CORNER_RADIUS));
        } else {
            eprintln!("Warning: No surface style available - window will not have rounded corners");
        }

        // Named rather than read back off the window below: `apply_background`
        // takes the write lock on `background_color`, so passing it a value
        // read through that same lock deadlocks before the window ever maps.
        let background = skia_safe::Color::from_rgb(245, 245, 245);

        let window = Self::with_backing(Some(surface), None, title, background);
        // Hand the default to the compositor too, so the background is carried
        // by the style from the first frame and a window that never calls
        // `set_background` looks the same either way.
        window.apply_background(background);

        // Auto-register configure handler now that Window is Clone.
        //
        // Every registered handler runs for every configure, so each window
        // has to recognise its own: an application with two of them would
        // otherwise resize both to whatever size the last configure carried.
        let window_clone = window.clone();
        AppContext::register_configure_handler(move || {
            if let Some((surface_id, configure, serial)) = AppContext::current_surface_configure() {
                if window_clone.surface_id() != Some(surface_id) {
                    return;
                }
                window_clone.on_configure(configure, serial);
            }
        });

        // Register window for automatic updates
        AppContext::register_window(window.clone());

        Ok(window)
    }

    /// A window backed by a layer-shell surface rather than a toplevel.
    ///
    /// For content that lives in one of the desktop's layers — a panel, the
    /// files on the desktop — but is otherwise an ordinary window of the
    /// application: drawn through [`Window::on_draw`], with its layer node,
    /// pointer events, frame pacing and damage exactly as a toplevel's. The
    /// caller builds the surface, so the layer, namespace, anchors, margins
    /// and keyboard interactivity are its to choose.
    ///
    /// The window starts transparent and carries none of a toplevel's frame:
    /// no rounded corners, no hairline, no frost. Each configure repaints it
    /// at the size the compositor gave, which is also what
    /// [`Window::dimensions`] reports from then on.
    pub fn from_layer_surface(surface: LayerShellSurface) -> Self {
        let background = skia_safe::Color::TRANSPARENT;
        let window = Self::with_backing(None, Some(surface.clone()), "", background);
        window.apply_background(background);

        // The surface acknowledges the configure and resizes its buffer
        // itself; a repaint at the new size is all that is left.
        let window_clone = window.clone();
        surface.on_resize(move |_, _| window_clone.request_frame());

        AppContext::register_window(window.clone());
        window
    }

    fn with_backing(
        toplevel: Option<ToplevelSurface>,
        layer: Option<LayerShellSurface>,
        title: &str,
        background: skia_safe::Color,
    ) -> Self {
        Self {
            #[allow(clippy::arc_with_non_send_sync)]
            surface: Arc::new(RwLock::new(toplevel)),
            #[allow(clippy::arc_with_non_send_sync)]
            layer: Arc::new(RwLock::new(layer)),
            background_color: Arc::new(RwLock::new(background)),
            title: Arc::new(RwLock::new(title.to_string())),
            on_draw_fn: Arc::new(Mutex::new(None)),
            blur_wanted: Arc::new(AtomicBool::new(false)),
            material: Arc::new(RwLock::new(None)),
            frosted: Arc::new(AtomicBool::new(false)),
            fades_own_material: Arc::new(AtomicBool::new(false)),
            last_titlebar_press: Arc::new(Mutex::new(None)),
            frame_variant: Arc::new(AtomicU8::new(variant_code(
                crate::components::titlebar::DecorationVariant::Floating,
            ))),
            frame_radius: Arc::new(RwLock::new(FRAME_CORNER_RADIUS)),
            dialog: Arc::new(RwLock::new(None)),
        }
    }

    /// The layer-shell surface backing this window, for one made with
    /// [`Window::from_layer_surface`]; `None` for a toplevel or once closed.
    pub fn layer_surface(&self) -> Option<LayerShellSurface> {
        self.layer.read().ok()?.clone()
    }

    /// Whether this window is an `xdg_toplevel` — the kind the desktop lists,
    /// moves and closes — rather than a layer surface.
    pub fn is_toplevel(&self) -> bool {
        self.surface
            .read()
            .ok()
            .map(|guard| guard.is_some())
            .unwrap_or(false)
    }

    /// Whether a frame committed on this window has yet to be presented.
    ///
    /// Something that redraws continuously should hold off while this is
    /// true: painting again only queues a buffer the compositor has not asked
    /// for. See [`crate::surfaces::BaseWaylandSurface::frame_in_flight`].
    pub fn frame_in_flight(&self) -> bool {
        if let Some(surface) = self.surface() {
            return surface.frame_in_flight();
        }
        self.layer_surface()
            .is_some_and(|layer| layer.frame_in_flight())
    }

    /// Set the background color
    pub fn with_background(self, color: impl Into<skia_safe::Color>) -> Self {
        self.apply_background(color.into());
        self
    }

    /// Set the background color (mutable version)
    pub fn set_background(&mut self, color: impl Into<skia_safe::Color>) {
        self.apply_background(color.into());
        // Only the painted fallback needs a redraw; a style background is the
        // compositor's to composite and lands without this client drawing.
        if self.surface_style().is_none() {
            if let Ok(surface_guard) = self.surface.read() {
                if let Some(ref surface) = *surface_guard {
                    surface.request_frame();
                }
            }
            if let Some(layer) = self.layer_surface() {
                layer.request_frame();
            }
        }
    }

    /// The background is a *style* on the surface wherever the compositor can
    /// carry one: it is then composited under the window's content without
    /// this client painting a full-window rect every frame, and — for a
    /// translucent colour over `BlendMode::BackgroundBlur` — it tints the
    /// blurred backdrop rather than a flat sample of it.
    ///
    /// The painted fallback is kept for the case where the protocol is absent
    /// (running under another compositor), where clearing the canvas is the
    /// only way to have a background at all.
    fn apply_background(&self, color: skia_safe::Color) {
        if let Ok(mut bg_guard) = self.background_color.write() {
            *bg_guard = color;
        }
        if let Some(style) = self.surface_style() {
            let scale = 1.0 / 255.0;
            style.set_background_color(
                color.r() as f64 * scale,
                color.g() as f64 * scale,
                color.b() as f64 * scale,
                color.a() as f64 * scale,
            );
        }
    }

    /// Set a custom content drawing function
    pub fn with_on_draw<F>(self, draw_fn: F) -> Self
    where
        F: FnMut(&skia_safe::Canvas) + Send + 'static,
    {
        *self.on_draw_fn.lock().unwrap() = Some(Box::new(draw_fn));
        self
    }

    /// Set a custom content drawing function (mutable version)
    pub fn on_draw<F>(&mut self, draw_fn: F)
    where
        F: FnMut(&skia_safe::Canvas) + Send + 'static,
    {
        *self.on_draw_fn.lock().unwrap() = Some(Box::new(draw_fn));
    }

    /// Assign a layer node to render in this window
    ///
    /// The layer and all its children will be rendered when the window draws.
    ///
    /// # Example
    /// `no_run`: needs a running app connected to a Wayland compositor.
    ///
    /// ```no_run
    /// # fn demo(window: &mut otto_kit::Window) {
    /// use otto_kit::components::layers::LayerFrame;
    ///
    /// let layer = LayerFrame::new();
    /// layer.set_size(200.0, 100.0);
    /// window.set_layer_node(layer.layer().clone());
    /// # }
    /// ```
    pub fn set_layer_node(&mut self, layer: layers::prelude::Layer) {
        if let Some(backing) = self.layer_surface() {
            backing.set_layer_node(layer);
            return;
        }
        if let Ok(mut surface_guard) = self.surface.write() {
            if let Some(ref mut surface) = *surface_guard {
                surface.set_layer_node(layer);
            }
        }
    }

    /// Get the layer node assigned to this window
    pub fn layer_node(&self) -> Option<layers::prelude::Layer> {
        if let Ok(surface_guard) = self.surface.read() {
            if let Some(ref surface) = *surface_guard {
                return surface.layer_node().cloned();
            }
        }
        self.layer_surface()?.layer_node()
    }

    /// Get direct access to the surface style for configuration
    ///
    /// Returns None if surface style was not available when the window was created.
    ///
    /// # Example
    /// `no_run`: needs a running app connected to a Wayland compositor.
    ///
    /// ```no_run
    /// # fn demo(window: &otto_kit::Window) {
    /// if let Some(surface_style) = window.surface_style() {
    ///     surface_style.set_corner_radius(24.0);
    ///     surface_style.set_opacity(0.9);
    /// }
    /// # }
    /// ```
    pub fn surface_style(&self) -> Option<otto_surface_style_v1::OttoSurfaceStyleV1> {
        if let Some(layer) = self.layer_surface() {
            return layer.base_surface().surface_style().cloned();
        }
        self.surface.read().ok()?.as_ref()?.surface_style().cloned()
    }

    /// Send the styling that follows the desktop's appearance again.
    ///
    /// Corner rounding and the hairline's colour are pushed to the
    /// compositor once, when the window is built — a style the surface then
    /// keeps. Neither is redrawn by the application, so a desktop that stops
    /// rounding its corners while the window is up would leave it rounded
    /// until it was restarted. [`AppContext::refresh_window_styles`] calls
    /// this on every window when a watcher reports the appearance changed.
    pub fn refresh_style(&self) {
        // A layer surface wears no frame: the rounding and the hairline are a
        // window's, and on a panel they would outline its whole extent.
        if !self.is_toplevel() {
            return;
        }
        if let Some(style) = self.surface_style() {
            default_layer_augmentation(&style, self.frame_corner_radius());
        }
    }

    /// Round the frame's corners to `radius` while the window floats, instead
    /// of the toolkit's default. Kept by the window rather than pushed once at
    /// the style, so the radius survives an appearance change — which
    /// re-sends every style — and follows the decoration a tile wears: the
    /// window pushes [`Self::frame_corner_radius`] whenever either changes.
    pub fn set_frame_corner_radius(&self, radius: f32) {
        if let Ok(mut frame) = self.frame_radius.write() {
            *frame = radius;
        }
        if let Some(style) = self.surface_style() {
            style.set_corner_radius(self.frame_corner_radius() as f64);
        }
    }

    /// The corner radius the frame wears right now: the floating one — see
    /// [`Self::set_frame_corner_radius`] — shaped for the decoration variant,
    /// and square on a desktop without rounded corners.
    pub fn frame_corner_radius(&self) -> f32 {
        let floating = self
            .frame_radius
            .read()
            .map(|r| *r)
            .unwrap_or(FRAME_CORNER_RADIUS);
        crate::components::titlebar::WindowDecoration::corner_radius_for(
            self.decoration_variant(),
            floating,
        )
    }

    /// Ask the compositor to blur what is behind this window.
    ///
    /// The blur is dropped while the window is unfocused and restored when it
    /// comes back: an unfocused window is chrome the user is not looking at,
    /// and a full-window gaussian per frame is the most expensive thing the
    /// compositor does on its behalf. The request is remembered, so a window
    /// that asked for blur once gets it back on the next activate without the
    /// application doing anything.
    pub fn set_background_blur(&self, enabled: bool) {
        self.blur_wanted.store(enabled, Ordering::Relaxed);
        self.update_material(false);
    }

    /// Whether the application asked for a blurred backdrop, regardless of
    /// whether the window is focused right now.
    pub fn background_blur(&self) -> bool {
        self.blur_wanted.load(Ordering::Relaxed)
    }

    /// Hand the frost's timing to the application.
    ///
    /// A window told its material by [`Window::set_material`] fades that
    /// material itself and hides the blur toggle under the opaque end of the
    /// fade, so focus is all it needs to know. An application that composites
    /// its *own* materials — panels on its own scene, the way otto-files does
    /// — owns that fade, and so owns the only moment the toggle is invisible.
    /// With this set the window stops following focus and waits to be told:
    /// [`Window::set_frost`] before the panels start to thin, and again once
    /// they have finished filling in.
    pub fn set_fades_own_material(&self, fades: bool) {
        self.fades_own_material.store(fades, Ordering::Relaxed);
    }

    /// Tell the compositor where this window paints opaque pixels, in points.
    ///
    /// A frosted window's backdrop is blurred under its whole shape and then
    /// covered by whatever the window draws; wherever that is opaque — a
    /// listing's paper, say — the compositor can skip the backdrop, which is
    /// most of what a repaint of a frosted window costs. A promise about
    /// pixels: a rect that is not really opaque shows whatever was on screen
    /// before rather than the frost.
    ///
    /// Committed here, so it lands even if nothing is repainted.
    pub fn set_opaque_region(&self, rects: &[skia_safe::Rect]) {
        let Some(surface) = self.wl_surface() else {
            return;
        };
        let region = crate::app_runner::AppContext::compositor_state()
            .wl_compositor()
            .create_region(crate::app_runner::AppContext::queue_handle(), ());
        for rect in rects {
            // Rounded inwards: a partly covered point is not opaque.
            let left = rect.left.ceil() as i32;
            let top = rect.top.ceil() as i32;
            let right = rect.right.floor() as i32;
            let bottom = rect.bottom.floor() as i32;
            if right > left && bottom > top {
                region.add(left, top, right - left, bottom - top);
            }
        }
        surface.set_opaque_region(Some(&region));
        region.destroy();
        let (width, height) = self.dimensions();
        let whole = skia_safe::Rect::from_iwh(width, height);
        crate::app_runner::AppContext::set_surface_opaque(
            &wayland_client::Proxy::id(&surface),
            width > 0
                && height > 0
                && rects
                    .iter()
                    .any(|rect| skia_safe::Contains::contains(rect, whole)),
        );
        surface.commit();
    }

    /// Limit where this window takes pointer input to `rects`, in points.
    /// `None` puts the whole surface back.
    ///
    /// For a window that covers more than it answers for — a layer surface
    /// spanning an output with its content in one part of it — so a press
    /// anywhere else reaches whatever is underneath.
    ///
    /// Not committed here: the region lands with the next frame, which the
    /// caller asks for with [`Window::request_frame`] when it changed
    /// anything worth changing the region for.
    pub fn set_input_region(&self, rects: Option<&[skia_safe::Rect]>) {
        let Some(surface) = self.wl_surface() else {
            return;
        };
        let Some(rects) = rects else {
            surface.set_input_region(None);
            return;
        };
        let region = crate::app_runner::AppContext::compositor_state()
            .wl_compositor()
            .create_region(crate::app_runner::AppContext::queue_handle(), ());
        for rect in rects {
            // Rounded outwards: a partly covered point still belongs to the
            // content.
            let left = rect.left.floor() as i32;
            let top = rect.top.floor() as i32;
            let right = rect.right.ceil() as i32;
            let bottom = rect.bottom.ceil() as i32;
            if right > left && bottom > top {
                region.add(left, top, right - left, bottom - top);
            }
        }
        surface.set_input_region(Some(&region));
        region.destroy();
    }

    /// Turn the compositor's backdrop blur on or off now, for a window that
    /// has taken the timing over with [`Window::set_fades_own_material`].
    ///
    /// Still subject to the application having asked for a blurred backdrop at
    /// all: under a compositor that carries no surface style, or with the blur
    /// switched off, this does nothing.
    pub fn set_frost(&self, frosted: bool) {
        let frosted = frosted && self.blur_wanted.load(Ordering::Relaxed);
        let Some(style) = self.surface_style() else {
            if self.frosted.swap(frosted, Ordering::Relaxed) != frosted {
                self.set_effect_blur(frosted);
            }
            return;
        };
        let frosted = frosted && crate::frosting::enabled();
        if self.frosted.swap(frosted, Ordering::Relaxed) == frosted {
            return;
        }
        self.set_blend_mode(&style, frosted);
    }

    /// The frost on a compositor without Otto's surface style, through
    /// `ext_background_effect_v1` where it is offered. There is no tint and no
    /// fade on that side: the application's materials are painted into the
    /// buffer, so the blur is all there is to switch.
    ///
    /// Committed here, because the region only lands with a commit and a
    /// window whose blur changes need not have anything new to draw.
    fn set_effect_blur(&self, frosted: bool) {
        if crate::backdrop::current() != crate::backdrop::Backdrop::BackgroundEffect {
            return;
        }
        let Some(surface) = self.wl_surface() else {
            return;
        };
        crate::backdrop::set_blur(
            &surface,
            frosted.then_some(crate::backdrop::BlurShape::Whole),
        );
        surface.commit();
    }

    /// The colour the compositor tints the frost with.
    ///
    /// Give it the *translucent* material — the colour the window should have
    /// while it is frosted. What it looks like unfocused is derived from it
    /// (the same hue, fully opaque), so the two ends of the fade always agree.
    ///
    /// This has to go through the window rather than straight at the surface
    /// style: the window is what knows whether it is focused, and therefore
    /// which of the two colours is the current one.
    pub fn set_material(&self, color: impl Into<skia_safe::Color>) {
        if let Ok(mut material) = self.material.write() {
            *material = Some(color.into());
        }
        self.update_material(false);
    }

    /// The material's opaque form: the same hue with nothing behind it.
    ///
    /// What an unfocused window wears. Derived rather than asked for, so a
    /// caller cannot hand over two colours that do not belong together.
    fn opaque_material(color: skia_safe::Color) -> skia_safe::Color {
        skia_safe::Color::from_argb(0xFF, color.r(), color.g(), color.b())
    }

    /// Bring the surface's frost and tint in line with the window's state,
    /// fading between them when `animate` is set.
    ///
    /// The order matters in both directions, and it is not symmetric:
    ///
    /// - **Losing focus**: keep the blur, fade the tint to opaque, and only
    ///   when that has finished take the blur away. Dropping it first would
    ///   show the sharp desktop through a still-translucent tint for the whole
    ///   fade.
    /// - **Gaining focus**: put the blur on first, then fade the tint back
    ///   down to translucent. The frost appears behind an opaque cover that
    ///   thins to reveal it, rather than snapping in.
    ///
    /// Either way the opaque tint is the cover the blur is switched under.
    fn update_material(&self, animate: bool) {
        let Some(style) = self.surface_style() else {
            // The material is painted into the buffer here, so all that
            // follows focus is the blur, and — for a window that fades its own
            // materials — only its arrival: the application times the leaving.
            let frost = self.wants_frost();
            if frost || !self.fades_own_material.load(Ordering::Relaxed) {
                self.set_frost(frost);
            }
            return;
        };
        let Some(material) = self.material.read().ok().and_then(|m| *m) else {
            let frost = self.wants_frost();
            if self.fades_own_material.load(Ordering::Relaxed) {
                // Only the *off* direction is the application's to time.
                // Turning the frost on is safe at any moment before its
                // materials start to thin, and a configure always lands
                // before the frame that thins them — where waiting to be
                // told would cost a frame of translucent panels over an
                // unblurred desktop. Turning it off is the opposite: it
                // waits for them to fill in, and the application says when
                // with `set_frost`.
                if frost {
                    self.set_frost(true);
                }
                return;
            }
            // No material to fade: the blend mode is all there is to set.
            self.set_blend_mode(&style, frost);
            return;
        };

        let frost = self.wants_frost();
        if self.frosted.swap(frost, Ordering::Relaxed) == frost && animate {
            return;
        }

        let target = if frost {
            material
        } else {
            Self::opaque_material(material)
        };

        // Gaining the frost: it goes on first, under the opaque cover.
        if frost {
            self.set_blend_mode(&style, true);
        }

        if !animate {
            Self::push_color(&style, target);
            if !frost {
                self.set_blend_mode(&style, false);
            }
            return;
        }

        let Some(scene) = AppContext::surface_style_manager() else {
            Self::push_color(&style, target);
            if !frost {
                self.set_blend_mode(&style, false);
            }
            return;
        };
        let qh = AppContext::queue_handle();
        let transaction = scene.begin_transaction(qh, ());
        transaction.set_duration(MATERIAL_FADE);
        Self::push_color(&style, target);

        // Losing the frost: the blur comes off only once the cover is fully
        // opaque, which is what the completion event is for.
        if !frost {
            transaction.enable_completion_event();
            let style_for_completion = style.clone();
            AppContext::register_transaction_completion_callback(
                transaction.id(),
                Box::new(move || {
                    style_for_completion.set_blend_mode(otto_surface_style_v1::BlendMode::Normal);
                }),
            );
        }
        transaction.commit();
    }

    /// Whether the compositor should be frosting the surface right now.
    fn wants_frost(&self) -> bool {
        // The desktop's `frosting` setting overrides what the application
        // asked for: with it off every window wears its opaque material.
        self.blur_wanted.load(Ordering::Relaxed)
            && self.is_activated()
            && crate::frosting::enabled()
    }

    fn set_blend_mode(&self, style: &otto_surface_style_v1::OttoSurfaceStyleV1, frost: bool) {
        style.set_blend_mode(if frost {
            otto_surface_style_v1::BlendMode::BackgroundBlur
        } else {
            otto_surface_style_v1::BlendMode::Normal
        });
    }

    fn push_color(style: &otto_surface_style_v1::OttoSurfaceStyleV1, color: skia_safe::Color) {
        let scale = 1.0 / 255.0;
        style.set_background_color(
            color.r() as f64 * scale,
            color.g() as f64 * scale,
            color.b() as f64 * scale,
            color.a() as f64 * scale,
        );
    }

    /// Internal: Handle window configure event
    fn on_configure(&self, configure: WindowConfigure, serial: u32) {
        if let Ok(mut surface_guard) = self.surface.write() {
            if let Some(ref mut surface) = *surface_guard {
                let _ = surface.handle_configure(configure, serial);
            }
        }
        // The configure is where activation arrives, so the frost follows it —
        // and fades, since this is the one place it changes for a reason the
        // user can see.
        self.update_material(true);
        // Whether the window is tiled arrives here too, and the frame's
        // corners follow the decoration a tile wears.
        self.sync_frame_corners();
        // Marked for repaint rather than repainted here. An interactive resize
        // sends a configure per pointer motion, and painting inline meant a
        // draw and an `eglSwapBuffers` on a buffer chain the driver had just
        // reallocated at the new size for every one of them, unthrottled by
        // frame callbacks. `update_windows` renders on the next loop iteration
        // instead, so a burst of configures collapses into one paint and
        // `frame_in_flight` keeps it in step with the compositor. See
        // [`Self::update`].
        self.request_frame();
    }

    /// Render the window content
    fn render_with<F>(&self, render_extra: F)
    where
        F: FnOnce(),
    {
        if let Some(layer) = self.layer_surface() {
            if !layer.is_configured() {
                return;
            }
            let on_draw_fn = self.on_draw_fn.clone();
            let background_color = self
                .background_color
                .read()
                .ok()
                .map(|c| *c)
                .unwrap_or(skia_safe::Color::TRANSPARENT);
            layer.draw(|canvas| {
                canvas.clear(background_color);
                if let Ok(mut draw_fn_guard) = on_draw_fn.lock() {
                    if let Some(ref mut content_fn) = *draw_fn_guard {
                        content_fn(canvas);
                    }
                }
            });
            render_extra();
            return;
        }
        if let Ok(surface_guard) = self.surface.read() {
            if let Some(ref surface) = *surface_guard {
                if !surface.is_configured() {
                    return;
                }

                let on_draw_fn = self.on_draw_fn.clone();
                // Where the compositor carries the background as a style, the
                // buffer starts empty: painting the colour here as well would
                // put an opaque copy of it *over* the blurred backdrop the
                // style is composited against.
                let background_color = if surface.surface_style().is_some() {
                    skia_safe::Color::TRANSPARENT
                } else {
                    self.background_color
                        .read()
                        .ok()
                        .map(|c| *c)
                        .unwrap_or(skia_safe::Color::WHITE)
                };

                surface.draw(|canvas| {
                    canvas.clear(background_color);

                    // Draw custom content on top if provided
                    if let Ok(mut draw_fn_guard) = on_draw_fn.lock() {
                        if let Some(ref mut content_fn) = *draw_fn_guard {
                            content_fn(canvas);
                        }
                    }
                });

                // Render extra content (e.g., subsurfaces)
                render_extra();
            }
        }
    }

    /// Render the window content
    fn render(&self) {
        self.render_with(|| {});
    }

    /// Update the window - render if dirty
    pub(crate) fn update(&self) {
        if let Some(layer) = self.layer_surface() {
            // The same pacing as a toplevel's; see below.
            if layer.is_dirty() && !layer.frame_in_flight() {
                self.render();
                layer.clear_dirty();
            }
            return;
        }
        if let Some(surface) = self.surface() {
            if surface.is_dirty() {
                // Painting again before the last frame has been presented
                // does not get it on screen any sooner — it queues a buffer
                // the compositor has not asked for, and `eglSwapBuffers`
                // then blocks in the driver waiting for one to come free,
                // stalling the whole event loop (input included) for tens of
                // milliseconds. The window stays dirty and paints on the
                // loop iteration after the frame callback instead.
                if surface.frame_in_flight() {
                    return;
                }
                self.render();
                surface.clear_dirty();
            }
        }
    }

    /// Repaint, telling the compositor only `rects` (in points) changed.
    ///
    /// The window still paints its whole buffer; the compositor recomposites
    /// only these rects. Every pixel outside them must be exactly what the last
    /// frame showed. Rects from several requests before one draw are combined,
    /// and a plain [`Window::request_frame`] in between — which may change
    /// anything — reports the whole window instead.
    pub fn request_frame_damaged(&self, rects: &[skia_safe::Rect]) {
        if let Some(surface) = self.surface() {
            surface.base_surface().add_frame_damage(rects);
            surface.request_frame();
        }
        if let Some(layer) = self.layer_surface() {
            layer.base_surface().add_frame_damage(rects);
            layer.request_frame();
        }
    }

    /// The toplevel backing this window; `None` for a window backed by a
    /// layer surface, and once closed.
    pub fn surface(&self) -> Option<ToplevelSurface> {
        self.surface.read().ok()?.clone()
    }

    /// This window's own `wl_surface` id, which is how it is told apart from
    /// every other window in the process. `None` once it has been closed.
    pub fn surface_id(&self) -> Option<wayland_client::backend::ObjectId> {
        use wayland_client::Proxy;
        Some(self.wl_surface()?.id())
    }

    /// Whether this window still has a surface — that is, whether it has not
    /// been closed.
    pub fn is_alive(&self) -> bool {
        self.is_toplevel()
            || self
                .layer
                .read()
                .ok()
                .map(|guard| guard.is_some())
                .unwrap_or(false)
    }

    /// Take this window off the screen for good.
    ///
    /// Dropping the surface destroys the `xdg_toplevel` and its `wl_surface`,
    /// which is what unmaps the window; every clone of this handle goes with
    /// it, since they all share the one surface. The handle stays valid and
    /// inert afterwards — drawing and updating a closed window do nothing —
    /// so a callback still holding a clone is not a problem.
    ///
    /// This is how a *secondary* window goes away. The window an application
    /// *is* closes by ending the application.
    pub fn close(&self) {
        if let Some(id) = self.surface_id() {
            AppContext::unregister_close_handler(&id);
            AppContext::unregister_frame_callback(&id);
            // The window is what an assistive technology was reading; nothing
            // is left to describe once it is unmapped.
            AppContext::disable_accessibility(&id);
        }
        if let Ok(mut guard) = self.surface.write() {
            guard.take();
        }
        // The draw closure goes too, with whatever it holds: clones of the
        // handle live on in callbacks that are never taken off, and would
        // otherwise keep the window's state alive for the rest of the process.
        if let Ok(mut draw_fn) = self.on_draw_fn.lock() {
            draw_fn.take();
        }
        // A layer surface has no role object that goes on drop, so its
        // destruction is asked for explicitly.
        if let Some(layer) = self.layer.write().ok().and_then(|mut guard| guard.take()) {
            layer.destroy();
        }
    }

    /// Handle the compositor's close request for this window — the titlebar's
    /// close control, or a "quit" from the dock — instead of letting it end
    /// the application. See [`AppContext::register_close_handler`].
    pub fn on_close_request<F>(&self, handler: F)
    where
        F: FnMut() + 'static,
    {
        if let Some(id) = self.surface_id() {
            AppContext::register_close_handler(id, handler);
        }
    }

    /// Check if the window is configured
    pub fn is_configured(&self) -> bool {
        if let Some(layer) = self.layer_surface() {
            return layer.is_configured();
        }
        self.surface
            .read()
            .ok()
            .and_then(|s| s.as_ref().map(|surf| surf.is_configured()))
            .unwrap_or(false)
    }

    /// Get window dimensions
    pub fn dimensions(&self) -> (i32, i32) {
        if let Some(layer) = self.layer_surface() {
            return layer.dimensions();
        }
        self.surface
            .read()
            .ok()
            .and_then(|s| s.as_ref().map(|surf| surf.dimensions()))
            .unwrap_or((0, 0))
    }

    /// Get the underlying Wayland surface
    pub fn wl_surface(&self) -> Option<wayland_client::protocol::wl_surface::WlSurface> {
        if let Some(layer) = self.layer_surface() {
            return Some(layer.wl_surface());
        }
        let guard = self.surface.read().ok()?;
        guard.as_ref().map(|s| s.wl_surface().clone())
    }

    /// Whether the window is on an output.
    ///
    /// `false` before the compositor first shows it, and while it is taken
    /// off every output, as a minimised window is. An app stops what only
    /// matters on screen (level meters, previews) while this is `false`,
    /// checking it from [`App::on_update`](crate::app_runner::App::on_update),
    /// which runs after the `wl_surface.leave` and `enter` that change it.
    pub fn is_on_output(&self) -> bool {
        self.wl_surface()
            .is_some_and(|surface| AppContext::surface_output(&surface.id()).is_some())
    }

    /// Register a pointer event handler for this window
    /// The callback receives all pointer events when they occur
    ///
    /// # Example
    /// `no_run`: needs a running app connected to a Wayland compositor.
    ///
    /// ```no_run
    /// # fn demo(window: &otto_kit::Window) {
    /// use smithay_client_toolkit::seat::pointer::PointerEventKind;
    ///
    /// window.on_pointer_event(|events| {
    ///     for event in events {
    ///         match &event.kind {
    ///             PointerEventKind::Press { button, serial, .. } => {
    ///                 // Handle button press
    ///             }
    ///             _ => {}
    ///         }
    ///     }
    /// });
    /// # }
    /// ```
    pub fn on_pointer_event<F>(&self, mut callback: F)
    where
        F: FnMut(&[PointerEvent]) + 'static,
    {
        // Clone the window Arc to check surface on each event
        let window_clone = self.clone();

        AppContext::register_pointer_callback(move |events| {
            // Get our surface ID dynamically each time
            if let Some(our_wl_surface) = window_clone.wl_surface() {
                use wayland_client::Proxy;
                // Filter to only events for our surface
                let our_events: Vec<&PointerEvent> = events
                    .iter()
                    .filter(|e| e.surface.id() == our_wl_surface.id())
                    .collect();

                if !our_events.is_empty() {
                    // eprintln!("Window got {} pointer events", our_events.len());
                    let borrowed_events: Vec<PointerEvent> =
                        our_events.iter().map(|&e| e.clone()).collect();
                    callback(&borrowed_events);
                }
            }
        });
    }

    /// Begin a compositor-driven resize from `edge`.
    ///
    /// Call it from a pointer press that landed on an edge — see
    /// [`resize::edge_at`]. The compositor takes the pointer from there and
    /// drives the resize until the button is released.
    pub fn start_resize(&self, seat: &wl_seat::WlSeat, serial: u32, edge: resize::ResizeEdge) {
        if let Ok(surface_guard) = self.surface.read() {
            if let Some(ref surface) = *surface_guard {
                surface.xdg_window().resize(seat, serial, edge.to_xdg());
            }
        }
    }

    /// Start an interactive window move
    /// Call this in response to a pointer button press to make the window draggable
    ///
    /// # Arguments
    /// * `seat` - The seat that initiated the move
    /// * `serial` - The serial from the pointer button press event
    ///
    /// # Example
    /// `no_run`: needs a running app connected to a Wayland compositor.
    ///
    /// ```no_run
    /// # use wayland_client::protocol::wl_seat::WlSeat;
    /// # fn demo(window: &otto_kit::Window, seat: WlSeat) {
    /// use smithay_client_toolkit::seat::pointer::PointerEventKind;
    ///
    /// let target = window.clone();
    /// window.on_pointer_event(move |events| {
    ///     for event in events {
    ///         if let PointerEventKind::Press { serial, .. } = event.kind {
    ///             // Start window move when pressed
    ///             target.start_move(&seat, serial);
    ///         }
    ///     }
    /// });
    /// # }
    /// ```
    pub fn start_move(&self, seat: &wl_seat::WlSeat, serial: u32) {
        if let Ok(surface_guard) = self.surface.read() {
            if let Some(ref surface) = *surface_guard {
                surface.xdg_window().move_(seat, serial);
            }
        }
    }

    /// A press that landed on the titlebar's drag area.
    ///
    /// Two presses in the same place zoom the window; anything else starts a
    /// move. Applications that draw their own titlebar should call this
    /// instead of [`Window::start_move`], so a client-decorated window
    /// behaves like a server-decorated one.
    ///
    /// `x`/`y` are surface-local, as they arrive on the pointer event.
    pub fn titlebar_press(&self, seat: &wl_seat::WlSeat, serial: u32, x: f32, y: f32) {
        if self.take_double_click(x, y) {
            self.toggle_maximized();
        } else {
            self.start_move(seat, serial);
        }
    }

    /// Whether a press at this surface-local point closes a double click,
    /// remembering it either way.
    fn take_double_click(&self, x: f32, y: f32) -> bool {
        let now = Instant::now();
        let Ok(mut last) = self.last_titlebar_press.lock() else {
            return false;
        };
        let doubled = last.is_some_and(|(at, (px, py))| {
            now.duration_since(at) < DOUBLE_CLICK_INTERVAL
                && (x - px).abs() <= DOUBLE_CLICK_SLOP
                && (y - py).abs() <= DOUBLE_CLICK_SLOP
        });
        // A double click consumes its history, so a third press starts over.
        *last = if doubled { None } else { Some((now, (x, y))) };
        doubled
    }

    /// Whether the compositor's last configure said the window is maximized.
    pub fn is_maximized(&self) -> bool {
        self.surface
            .read()
            .ok()
            .and_then(|guard| guard.as_ref().map(|s| s.is_maximized()))
            .unwrap_or(false)
    }

    /// Whether the compositor's last configure said this is the focused
    /// window. Chrome that dims itself when the focus moves away — the title,
    /// the traffic lights — reads this each time it draws.
    pub fn is_activated(&self) -> bool {
        self.surface
            .read()
            .ok()
            .and_then(|guard| guard.as_ref().map(|s| s.is_activated()))
            .unwrap_or(false)
    }

    /// Whether the compositor's last configure said the window is tiled on at
    /// least one edge. See [`ToplevelSurface::is_tiled`].
    pub fn is_tiled(&self) -> bool {
        self.surface
            .read()
            .ok()
            .and_then(|guard| guard.as_ref().map(|s| s.is_tiled()))
            .unwrap_or(false)
    }

    /// The decoration this window should draw: the full bar while it floats,
    /// and whatever `[tiling] decoration` reduces a tile to while it is tiled.
    pub fn decoration_variant(&self) -> crate::components::titlebar::DecorationVariant {
        use crate::components::titlebar::DecorationVariant;
        if self.is_tiled() {
            DecorationVariant::tiled(crate::tile_decoration::decoration())
        } else {
            DecorationVariant::Floating
        }
    }

    /// Shape the frame's corners for the decoration the window is drawing:
    /// the full radius while it floats, the smaller one a minimal tile keeps,
    /// and square for the other tiled variants — the same answer the bar
    /// itself gives, so the two never disagree at the top corners.
    ///
    /// Pushed only when the variant changes. Called from every configure; an
    /// appearance change re-sends the style through [`Self::refresh_style`],
    /// so a `[tiling] decoration` change reaches the frame either way.
    pub fn sync_frame_corners(&self) {
        let variant = self.decoration_variant();
        let code = variant_code(variant);
        if self.frame_variant.swap(code, Ordering::Relaxed) == code {
            return;
        }
        if let Some(style) = self.surface_style() {
            style.set_corner_radius(self.frame_corner_radius() as f64);
        }
    }

    /// Ask the compositor to minimize the window — what the yellow traffic
    /// light does.
    pub fn minimize(&self) {
        if let Ok(surface_guard) = self.surface.read() {
            if let Some(ref surface) = *surface_guard {
                surface.xdg_window().set_minimized();
            }
        }
    }

    /// Maximize, or restore if already maximized — what the green traffic
    /// light does. The compositor answers with a configure, so the new size
    /// arrives the same way any other resize does.
    pub fn toggle_maximized(&self) {
        if let Ok(surface_guard) = self.surface.read() {
            if let Some(ref surface) = *surface_guard {
                if surface.is_maximized() {
                    surface.xdg_window().unset_maximized();
                } else {
                    surface.xdg_window().set_maximized();
                }
            }
        }
    }
    /// Repaint the window. Anything may have changed, so the whole window is
    /// reported to the compositor — see [`Window::request_frame_damaged`] for
    /// a repaint that knows what it changed.
    pub fn request_frame(&self) {
        if let Ok(surface_guard) = self.surface.read() {
            if let Some(ref surface) = *surface_guard {
                surface.base_surface().mark_frame_damage_all();
                surface.request_frame();
            }
        }
        if let Some(layer) = self.layer_surface() {
            layer.base_surface().mark_frame_damage_all();
            layer.request_frame();
        }
    }
    pub fn title(&self) -> String {
        self.title
            .read()
            .ok()
            .map(|t| t.clone())
            .unwrap_or_default()
    }
    /// The smallest size the compositor should allow, in logical points.
    ///
    /// Unset by default — a window can be resized down to whatever the
    /// compositor permits — so set it if the layout has a genuine floor.
    pub fn set_min_size(&self, width: u32, height: u32) {
        if let Ok(surface_guard) = self.surface.read() {
            if let Some(ref surface) = *surface_guard {
                surface.xdg_window().set_min_size(Some((width, height)));
            }
        }
    }

    /// Make this window a child of the window a portal handle was exported
    /// from — `wayland:<handle>`, as `parent_window` carries it.
    ///
    /// A window with a parent is a dialog: the compositor stacks it above
    /// that window and, on a tiling workspace, floats it rather than tiling
    /// it. Returns false when the handle is empty, is not a Wayland one, or
    /// the compositor offers no xdg-foreign — [`Window::set_modal`] is the
    /// fallback that needs no handle.
    pub fn set_parent_handle(&self, handle: &str) -> bool {
        let Ok(surface_guard) = self.surface.read() else {
            return false;
        };
        let Some(ref surface) = *surface_guard else {
            return false;
        };
        crate::foreign::set_parent_from_handle(handle, surface.wl_surface())
    }

    /// Name this window for other processes, so a dialog one of them serves
    /// can be its child — see [`crate::foreign::export`]. `None` on a
    /// compositor without xdg-foreign, or once the window is closed.
    pub fn export(&self) -> Option<crate::foreign::Exported> {
        let surface_guard = self.surface.read().ok()?;
        let surface = surface_guard.as_ref()?;
        crate::foreign::export(surface.wl_surface())
    }

    /// Say this window is a dialog, and whether it is modal
    /// (`xdg-dialog-v1`).
    ///
    /// Independent of [`Window::set_parent_handle`]: a dialog whose parent
    /// could not be imported still says what it is, and Otto floats a *modal*
    /// one on a tiling workspace on the strength of the hint alone. Returns false on a
    /// compositor without the protocol.
    pub fn set_modal(&self, modal: bool) -> bool {
        use wayland_client::Proxy as _;

        let Some(manager) = AppContext::xdg_wm_dialog() else {
            return false;
        };
        let Ok(surface_guard) = self.surface.read() else {
            return false;
        };
        let Some(ref surface) = *surface_guard else {
            return false;
        };
        let toplevel = surface.xdg_window().xdg_toplevel();
        if !toplevel.is_alive() {
            return false;
        }
        let dialog = manager.get_xdg_dialog(toplevel, AppContext::queue_handle(), ());
        if modal {
            dialog.set_modal();
        } else {
            dialog.unset_modal();
        }
        // Kept alive for the window's lifetime: destroying the object clears
        // the hint again. The window owns it, and both go when the surface
        // does.
        if let Ok(mut held) = self.dialog.write() {
            *held = Some(dialog);
        }
        true
    }

    /// The largest size the compositor should allow, in logical points.
    ///
    /// Set it to the same size as the minimum for a window that does not
    /// resize at all — a panel whose layout is fixed, rather than a document
    /// window the user sizes to the work.
    pub fn set_max_size(&self, width: u32, height: u32) {
        if let Ok(surface_guard) = self.surface.read() {
            if let Some(ref surface) = *surface_guard {
                surface.xdg_window().set_max_size(Some((width, height)));
            }
        }
    }

    /// Change the window's size from the client side, in logical points.
    ///
    /// Only for a size the compositor left to the window: a configure with no
    /// size, answered with one other than the size the window was created at
    /// (fitted to the configure's suggested bounds, say). A configure that
    /// carries a size is followed as it is, and a resize here would disagree
    /// with it.
    pub fn resize(&self, width: i32, height: i32) {
        if let Ok(mut surface_guard) = self.surface.write() {
            if let Some(ref mut surface) = *surface_guard {
                surface.resize(width, height);
            }
        }
        self.request_frame();
    }

    /// Rename the window, in the compositor as well as here.
    ///
    /// Takes `&self` rather than `&mut self`: a window's title is one of the
    /// things an event handler changes, and handlers hold a clone of the
    /// window, not a mutable borrow of it. Everything behind the handle is
    /// already interior-mutable, so nothing is lost by it.
    pub fn set_title(&self, title: &str) {
        if let Ok(mut title_guard) = self.title.write() {
            // Unchanged: nothing to tell the compositor.
            if *title_guard == title {
                return;
            }
            *title_guard = title.to_string();
        }
        // Without this the new title never leaves the process: the app
        // switcher, the dock and the window list all read the toplevel's.
        if let Ok(surface_guard) = self.surface.read() {
            if let Some(ref surface) = *surface_guard {
                surface.xdg_window().set_title(title.to_string());
            }
        }
    }
}
