//! Client half: [`Tooltip`], the popup a tip is shown in.
//!
//! An application keeps one per window and tells it, on every pointer
//! motion, which control is under the pointer ([`Tooltip::hover`]), and
//! when a press or a key should put the tip away ([`Tooltip::dismiss`]).
//! Everything else is here: the wait, from [`TooltipState`], timed with
//! [`AppContext::add_timeout`] so the application's loop needs no part in
//! it; and the popup, which takes no input, asks for no grab and is placed
//! by the compositor under the control, or over it when there is no room.
//!
//! Unlike the colour picker it registers no pointer callback, so it may be
//! built anywhere. The popup is only ever made from a timeout, on the run
//! loop's own pass, never from inside the pointer dispatch that asked for
//! it.

// Rust guideline compliant 2026-02-21

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::time::Instant;

use smithay_client_toolkit::shell::xdg::{XdgPositioner, XdgSurface as _};
use wayland_client::Proxy;
use wayland_protocols::xdg::shell::client::{xdg_positioner, xdg_surface};

use crate::app_runner::{AppContext, TimeoutId};
use crate::components::window::Window;
use crate::protocols::otto_surface_style_v1::{BlendMode, ClipMode};
use crate::surfaces::PopupSurface;
use crate::theme::Theme;

use super::{Tip, TooltipState, CORNER, GAP};

/// The shadow under a tip, in points: a lighter one than a menu's, for a
/// label that sits close over the window.
const SHADOW_RADIUS: f64 = 8.0;
const SHADOW_OFFSET_Y: f64 = 2.0;

struct Inner {
    state: TooltipState<Tip>,
    /// The surface the tips are placed against: the window last hovered.
    parent: Option<xdg_surface::XdgSurface>,
    popup: Option<PopupSurface>,
    /// The tip the popup shows.
    popup_for: Option<Tip>,
    theme: Theme,
    /// The timeout waiting to bring a tip up.
    timer: Option<TimeoutId>,
}

/// The tips of one window's controls.
pub struct Tooltip {
    inner: Rc<RefCell<Inner>>,
}

impl Default for Tooltip {
    fn default() -> Self {
        Self::new()
    }
}

impl Tooltip {
    /// No tip yet.
    pub fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(Inner {
                state: TooltipState::default(),
                parent: None,
                popup: None,
                popup_for: None,
                theme: Theme::light(),
                timer: None,
            })),
        }
    }

    /// The pointer is over the control `tip` describes, in `window`, or
    /// over none. Call it on every motion and on the pointer leaving: the
    /// same tip again changes nothing.
    pub fn hover(&self, window: &Window, tip: Option<Tip>) {
        {
            let mut inner = self.inner.borrow_mut();
            if tip.is_some() {
                inner.parent = window
                    .surface()
                    .map(|surface| surface.xdg_window().xdg_surface().clone());
            }
            inner.state.hover(tip, Instant::now());
        }
        Self::follow(&self.inner);
    }

    /// A press or a key: put the tip away until the pointer moves to
    /// another control.
    pub fn dismiss(&self) {
        self.inner.borrow_mut().state.dismiss();
        Self::follow(&self.inner);
    }

    /// Whether a tip is showing.
    pub fn is_shown(&self) -> bool {
        self.inner.borrow().popup.is_some()
    }

    /// Bring the popup in line with the state: take a tip that should no
    /// longer show down at once, and leave bringing one up to a timeout.
    fn follow(inner: &Rc<RefCell<Inner>>) {
        let mut state = inner.borrow_mut();
        if let Some(timer) = state.timer.take() {
            AppContext::cancel_timeout(timer);
        }
        let wanted = state.state.visible().cloned();
        if state.popup_for.is_some() && state.popup_for != wanted {
            hide(&mut state);
        }
        let at = match (&wanted, &state.popup_for) {
            (Some(_), None) => Some(Instant::now()),
            _ => state.state.deadline(),
        };
        if let Some(at) = at {
            let weak = Rc::downgrade(inner);
            state.timer = Some(AppContext::add_timeout(at, move || Self::due(&weak)));
        }
    }

    /// A timeout came due: bring up the tip that should be showing.
    fn due(weak: &Weak<RefCell<Inner>>) {
        let Some(inner) = weak.upgrade() else {
            return;
        };
        {
            let mut state = inner.borrow_mut();
            state.timer = None;
            state.state.tick(Instant::now());
        }
        let wanted = inner.borrow().state.visible().cloned();
        match wanted {
            Some(tip) if inner.borrow().popup_for.as_ref() != Some(&tip) => {
                hide(&mut inner.borrow_mut());
                Self::show(&inner, tip);
            }
            Some(_) => {}
            None => Self::follow(&inner),
        }
    }

    /// Open the popup for `tip` against the window last hovered.
    fn show(inner: &Rc<RefCell<Inner>>, tip: Tip) {
        let Some(parent) = inner.borrow().parent.clone() else {
            return;
        };
        let (w, h) = super::size(&tip.text, tip.shortcut.as_deref());
        let Ok(positioner) = XdgPositioner::new(AppContext::xdg_shell_state()) else {
            return;
        };
        positioner.set_size(w.ceil() as i32, h.ceil() as i32);
        // The control's box, grown by the gap above and below, so the gap
        // holds whichever side the compositor flips the tip to.
        let anchor = tip.anchor;
        positioner.set_anchor_rect(
            anchor.left.floor() as i32,
            (anchor.top - GAP).floor() as i32,
            anchor.width().ceil().max(1.0) as i32,
            (anchor.height() + 2.0 * GAP).ceil().max(1.0) as i32,
        );
        positioner.set_anchor(xdg_positioner::Anchor::Bottom);
        positioner.set_gravity(xdg_positioner::Gravity::Bottom);
        positioner.set_constraint_adjustment(
            xdg_positioner::ConstraintAdjustment::SlideX
                | xdg_positioner::ConstraintAdjustment::FlipY,
        );
        let popup = match PopupSurface::new_with_grab(
            &parent,
            &positioner,
            w.ceil() as i32,
            h.ceil() as i32,
            None,
        ) {
            Ok(popup) => popup,
            Err(err) => {
                tracing::warn!(%err, "could not open a tooltip");
                return;
            }
        };
        // The pointer passes through: a tip never takes a hover or a press
        // from what is under it.
        let region = AppContext::compositor_state()
            .wl_compositor()
            .create_region(AppContext::queue_handle(), ());
        popup.wl_surface().set_input_region(Some(&region));
        region.destroy();

        let surface_id = popup.wl_surface().id();
        {
            let mut state = inner.borrow_mut();
            state.theme = AppContext::current_theme();
            state.popup = Some(popup);
            state.popup_for = Some(tip);
        }
        let done = Rc::downgrade(inner);
        AppContext::register_popup_done_callback(surface_id.clone(), move || {
            if let Some(inner) = done.upgrade() {
                hide(&mut inner.borrow_mut());
            }
        });
        let configured = Rc::downgrade(inner);
        AppContext::register_popup_configure_callback(surface_id, move |_serial| {
            let Some(inner) = configured.upgrade() else {
                return;
            };
            {
                let mut state = inner.borrow_mut();
                let theme = state.theme.clone();
                if let Some(popup) = state.popup.as_mut() {
                    apply_surface_effects(popup, &theme);
                    popup.mark_configured();
                }
            }
            render(&inner.borrow());
        });
    }
}

impl Drop for Tooltip {
    fn drop(&mut self) {
        let mut state = self.inner.borrow_mut();
        if let Some(timer) = state.timer.take() {
            AppContext::cancel_timeout(timer);
        }
        hide(&mut state);
    }
}

/// Take the popup down.
fn hide(state: &mut Inner) {
    if let Some(mut popup) = state.popup.take() {
        popup.destroy();
    }
    state.popup_for = None;
}

fn render(state: &Inner) {
    let (Some(popup), Some(tip)) = (state.popup.as_ref(), state.popup_for.as_ref()) else {
        return;
    };
    let (w, h) = popup.dimensions();
    popup.draw(|canvas| {
        super::draw(
            canvas,
            (w as f32, h as f32),
            &tip.text,
            tip.shortcut.as_deref(),
            &state.theme,
        );
    });
}

/// Round and shade the popup's surface, blurred behind like a menu when
/// the desktop's frosting is on.
fn apply_surface_effects(popup: &PopupSurface, theme: &Theme) {
    let Some(style) = popup.base_surface().surface_style() else {
        return;
    };
    let scale = popup.base_surface().scale();
    let shadow = theme.shadow;
    style.set_corner_radius(f64::from(CORNER));
    style.set_masks_to_bounds(ClipMode::Enabled);
    style.set_shadow(
        f64::from(shadow.a()) / 255.0,
        SHADOW_RADIUS * scale,
        0.0,
        SHADOW_OFFSET_Y * scale,
        f64::from(shadow.r()) / 255.0,
        f64::from(shadow.g()) / 255.0,
        f64::from(shadow.b()) / 255.0,
    );
    style.set_blend_mode(if crate::frosting::enabled() {
        BlendMode::BackgroundBlur
    } else {
        BlendMode::Normal
    });
}
