use smithay::reexports::wayland_server;
use wayland_server::Resource;

use crate::{state::Backend, Otto};

use smithay::reexports::wayland_server::protocol::*;

pub mod gen {
    pub use smithay::reexports::wayland_server;
    pub use smithay::reexports::wayland_server::protocol::__interfaces::*;
    pub use smithay::reexports::wayland_server::protocol::*;
    pub use smithay::reexports::wayland_server::*;

    wayland_scanner::generate_interfaces!("./protocols/otto-surface-style-unstable-v1.xml");
    wayland_scanner::generate_server_code!("./protocols/otto-surface-style-unstable-v1.xml");
}

pub use gen::otto_style_transaction_v1::OttoStyleTransactionV1 as ZTransactionV1;
pub use gen::otto_surface_style_v1::OttoSurfaceStyleV1 as ZSurfaceStyleV1;

/// Z-order configuration for surface style relative to parent surface content
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OttoSurfaceStyleZOrder {
    BelowSurface,
    #[default]
    AboveSurface,
}

/// How the surface buffer texture is rendered within the layer bounds.
/// Mirrors Core Animation's contentsGravity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum ContentsGravity {
    /// Stretch to fill layer bounds (default — backward compatible).
    #[default]
    Resize = 0,
    /// Scale uniformly to fit within bounds, preserving aspect ratio (letterbox).
    ResizeAspect = 1,
    /// Scale uniformly to fill bounds, preserving aspect ratio (crop).
    ResizeAspectFill = 2,
    /// Natural buffer size, centred in bounds.
    Center = 3,
    /// Natural buffer size, pinned to top-left.
    TopLeft = 4,
    /// Natural buffer size, pinned to top-right.
    TopRight = 5,
}

impl ContentsGravity {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Resize,
            1 => Self::ResizeAspect,
            2 => Self::ResizeAspectFill,
            3 => Self::Center,
            4 => Self::TopLeft,
            5 => Self::TopRight,
            _ => Self::Resize,
        }
    }
}

/// A balloon's point, as the client described it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beak {
    pub edge: BeakEdge,
    /// Where the tip points, along the edge, from the surface's top-left.
    pub offset: f32,
    /// How wide it is where it meets the body, and how far it reaches out.
    pub width: f32,
    pub height: f32,
}

/// Which edge a beak sticks out of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeakEdge {
    Top,
    Bottom,
    Left,
    Right,
}

/// Compositor-side layer state (pure augmentation, no wl_surface)
#[derive(Debug, Clone)]
pub struct SurfaceStyle {
    /// The Wayland protocol object
    pub wl_style: ZSurfaceStyleV1,

    /// The lay-rs layer backing this augmentation
    pub layer: layers::prelude::Layer,

    /// Surface being augmented (any role)
    pub surface: wl_surface::WlSurface,

    /// Z-order relative to surface content
    pub z_order: OttoSurfaceStyleZOrder,

    /// How the buffer texture is rendered within the layer bounds
    pub contents_gravity: ContentsGravity,

    /// The last `desktop_frame` sent for this style object, so the sweep in
    /// [`crate::surface_style::desktop_frame`] can tell a window that moved
    /// from one that is simply still there.
    pub last_desktop_frame: Option<(f32, f32, f32, f32)>,

    /// Shared gravity for live reading in draw closures.
    /// Updated atomically when `set_contents_gravity` is called.
    pub shared_gravity: std::sync::Arc<std::sync::atomic::AtomicU8>,

    /// The balloon beak, when the client asked for one: which edge it is on,
    /// where along that edge the tip points, and how big it is. The layer's
    /// outline is rebuilt from this and the current size — see
    /// [`crate::surface_style::handlers::style::refresh_beak_shape`].
    pub beak: Option<Beak>,

    /// The corner radius the client last asked for, in surface pixels. Kept
    /// because a balloon's outline is built from it and has to be rebuilt
    /// whenever either it or the size changes.
    pub corner_radius_px: f32,

    /// When true, the client has called set_size at least once and now owns the layer bounds.
    /// The compositor will no longer override size/position from the buffer.
    pub client_owns_size: bool,

    /// Alpha of the background colour the compositor paints under the surface.
    /// Zero — the default — means the client's buffer is all there is to draw.
    pub background_alpha: f32,

    /// Whether this style asks the compositor to blur what is behind the
    /// surface (`BlendMode::BackgroundBlur`).
    ///
    /// Together with [`Self::background_alpha`] this says whether the
    /// compositor paints pixels of its own for the surface — see
    /// [`WindowElement::has_material`](crate::shell::WindowElement::has_material),
    /// which those two feed and which keeps such a window off a scanout plane.
    pub background_blur: bool,

    /// Whether the compositor clips the surface to a shape its buffer does not
    /// have: a non-zero corner radius, or `masks_to_bounds` on a layer whose
    /// bounds are rounded. The client's buffer still has square corners — the
    /// rounding exists only as a clip in the composite path — so such a window
    /// must never be scanned out raw.
    pub rounded: bool,

    /// Whether the compositor paints a border around the surface. Like
    /// [`Self::rounded`], it lives outside the client's buffer.
    pub bordered: bool,

    /// Whether the compositor casts a shadow for the surface. A subsurface
    /// that casts one is a card floating over its window, so the window's
    /// lit edge stacks under it rather than over it.
    pub casts_shadow: bool,

    /// Whether this surface's position is resolved against the output rather
    /// than against its parent — `set_output_placement`. A client cannot work
    /// this out for itself: it is never told where its own window sits, so a
    /// surface that has to be centred on the display can only ask.
    pub output_centered: bool,

    /// The size last applied in surface pixels, from `set_size` or
    /// `set_output_relative_size`. Centring needs the size the layer is
    /// *becoming*, which the rendered bounds do not know until the next frame.
    pub last_size_px: Option<(f32, f32)>,
}

impl PartialEq for SurfaceStyle {
    fn eq(&self, other: &Self) -> bool {
        self.wl_style.id() == other.wl_style.id()
    }
}

/// Transaction state for batching animated changes
pub struct StyleTransaction {
    /// The protocol object
    pub wl_style_transaction: ZTransactionV1,

    /// Animation duration in seconds (None = immediate)
    pub duration: Option<f32>,

    /// Animation delay in seconds
    pub delay: Option<f32>,

    /// Timing function configured by client
    pub timing_function: Option<layers::prelude::Transition>,

    /// If true, spring animations should use the transaction's duration
    pub spring_uses_duration: bool,

    /// Bounce parameter for duration-based springs
    pub spring_bounce: Option<f32>,

    /// Initial velocity for springs
    pub spring_initial_velocity: f32,

    /// Whether to send completion event
    pub send_completion: bool,

    /// Accumulated layer changes ready for scheduling
    pub accumulated_changes: Vec<layers::engine::AnimatedNodeChange>,

    pub animation: Option<layers::engine::AnimationRef>,

    /// Whether this transaction has already been committed (prevents re-use after commit)
    pub committed: bool,
}

impl Clone for StyleTransaction {
    fn clone(&self) -> Self {
        Self {
            wl_style_transaction: self.wl_style_transaction.clone(),
            duration: self.duration,
            delay: self.delay,
            timing_function: self.timing_function.clone(),
            spring_uses_duration: self.spring_uses_duration,
            spring_bounce: self.spring_bounce,
            spring_initial_velocity: self.spring_initial_velocity,
            send_completion: self.send_completion,
            accumulated_changes: self.accumulated_changes.clone(),
            animation: self.animation,
            committed: self.committed,
        }
    }
}

impl std::fmt::Debug for StyleTransaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StyleTransaction")
            .field("duration", &self.duration)
            .field("delay", &self.delay)
            .field("send_completion", &self.send_completion)
            .field("num_changes", &self.accumulated_changes.len())
            .finish()
    }
}

/// Handler for Surface Style protocol events
pub trait SurfaceStyleHandler {
    /// Create a new layer surface
    fn new_surface_style(&mut self, layer: SurfaceStyle);

    /// A layer was destroyed
    fn destroy_surface_style(&mut self, _layer: &SurfaceStyle) {}
}

impl<BackendData: Backend> SurfaceStyleHandler for Otto<BackendData> {
    fn new_surface_style(&mut self, mut layer: SurfaceStyle) {
        let surface_id = layer.surface.id();

        if let Some(rendering_layer) = self.surface_layers.get(&surface_id).cloned() {
            // The surface's own layer takes the style; the one made for it is
            // spare.
            let spare = std::mem::replace(&mut layer.layer, rendering_layer.clone());
            self.delete_layer(spare.id);
            self.surface_layers
                .insert(surface_id.clone(), rendering_layer);
        } else {
            self.surface_layers
                .insert(surface_id.clone(), layer.layer.clone());
        }

        self.surfaces_style
            .entry(surface_id.clone())
            .or_default()
            .push(layer);
    }

    fn destroy_surface_style(&mut self, layer: &SurfaceStyle) {
        // Remove from surface's list
        let surface_id = layer.surface.id();
        if let Some(layers) = self.surfaces_style.get_mut(&surface_id) {
            layers.retain(|l| l.wl_style.id() != layer.wl_style.id());
            if layers.is_empty() {
                self.surfaces_style.remove(&surface_id);
            }
        }

        // Remove from surface_layers map (rendering layer reference)
        self.surface_layers.remove(&surface_id);

        tracing::info!("Destroyed surface style {:?}", layer.wl_style.id());
    }
}
