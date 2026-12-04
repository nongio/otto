//! Push button: a labelled rounded box that acts when released over it.
//!
//! The look Otto's own dialogs and Settings rows use: a quiet fill with the
//! hairline edge every control carries, or the accent for the one button a
//! dialog's Return presses. It doesn't change under the pointer; it darkens
//! while held, and the press acts on release, so sliding off before letting
//! go takes it back. No state of its own: the caller says whether it is
//! held, as for [`toggle`](super::toggle).

// Rust guideline compliant 2026-02-21

use skia_safe::{Canvas, Color, Paint, RRect, Rect};

use crate::common::Renderable;
use crate::components::label::Label;
use crate::theme::Theme;
use crate::typography::{styles, TextStyle};

/// A dialog button's height.
pub const HEIGHT: f32 = 28.0;
/// The narrowest a button is, so "OK" doesn't shrink to a dot.
pub const MIN_WIDTH: f32 = 80.0;
/// The corner radius.
const RADIUS: f32 = 8.0;
/// Room either side of the label.
const PAD: f32 = 14.0;
/// The label: the size of the text around it, a step heavier, so it reads
/// as something to press.
const TEXT: TextStyle = styles::BODY_MEDIUM;

/// What a button is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Role {
    /// Any button.
    #[default]
    Normal,
    /// The one Return presses: drawn in the accent.
    Default,
}

/// How a button is drawn now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PushButton {
    pub role: Role,
    /// Held down with the pointer over it.
    pub pressed: bool,
    pub enabled: bool,
    /// Ends fully rounded, a pill, for a button that stands on its own
    /// rather than in a dialog's row.
    pub pill: bool,
}

impl PushButton {
    /// An enabled button of `role`, not held.
    pub fn new(role: Role) -> Self {
        Self {
            role,
            pressed: false,
            enabled: true,
            pill: false,
        }
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn pill(mut self, pill: bool) -> Self {
        self.pill = pill;
        self
    }
}

/// How wide a button labelled `label` is: the label and its padding, and
/// never under [`MIN_WIDTH`].
pub fn width(label: &str) -> f32 {
    (TEXT.font().measure_str(label, None).0 + 2.0 * PAD).max(MIN_WIDTH)
}

/// A colour taken toward black by `amount` (0–1), its alpha kept: the
/// accent held down.
fn darker(color: Color, amount: f32) -> Color {
    let keep = |channel: u8| (f32::from(channel) * (1.0 - amount)).round() as u8;
    Color::from_argb(color.a(), keep(color.r()), keep(color.g()), keep(color.b()))
}

/// Paint `label` as a button in `rect`.
pub fn draw(canvas: &Canvas, rect: Rect, label: &str, button: PushButton, theme: &Theme) {
    let accent = button.role == Role::Default && button.enabled;
    let ground = match (accent, button.pressed) {
        (true, false) => theme.accent,
        (true, true) => darker(theme.accent, 0.18),
        // No outline: the ground alone gives the button its shape.
        (false, false) => crate::components::button::secondary_ground(theme),
        (false, true) => theme.fill_primary,
    };
    let radius = if button.pill {
        rect.height() / 2.0
    } else {
        RADIUS
    };
    let rrect = RRect::new_rect_xy(rect, radius, radius);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(ground);
    canvas.draw_rrect(rrect, &paint);
    let color = match (button.enabled, accent) {
        (false, _) => theme.text_tertiary,
        (true, true) => Color::WHITE,
        (true, false) => theme.text_primary,
    };
    let text = crate::typography::ellipsize(&TEXT.font(), label, rect.width() - 2.0 * PAD);
    Label::new(text)
        .with_style(TEXT)
        .with_color(color)
        .centered_at(rect.center_x(), rect.center_y())
        .render(canvas);
}

/// A press on one of a row of buttons, followed to its release: the button
/// acts on release over the one it was pressed on, and sliding off before
/// letting go takes it back. `T` names the buttons; the caller hit-tests
/// and hands over which one is under the pointer, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Press<T> {
    held: Option<(T, bool)>,
}

impl<T> Default for Press<T> {
    fn default() -> Self {
        Self { held: None }
    }
}

impl<T: Copy + PartialEq> Press<T> {
    /// The pointer went down on `under`. Returns whether a button took it.
    pub fn press(&mut self, under: Option<T>) -> bool {
        self.held = under.map(|button| (button, true));
        self.held.is_some()
    }

    /// The pointer moved over `under`. Returns whether the held button's
    /// look changed, as it does when the pointer leaves it or comes back.
    pub fn motion(&mut self, under: Option<T>) -> bool {
        let Some((button, over)) = &mut self.held else {
            return false;
        };
        let now = under == Some(*button);
        std::mem::replace(over, now) != now
    }

    /// The pointer went up over `under`: the button that acts, if the press
    /// began on it.
    pub fn release(&mut self, under: Option<T>) -> Option<T> {
        let (button, _) = self.held.take()?;
        (under == Some(button)).then_some(button)
    }

    /// The button to draw held down: pressed, with the pointer still on it.
    pub fn shown(&self) -> Option<T> {
        self.held.and_then(|(button, over)| over.then_some(button))
    }

    /// Whether a press is being followed.
    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_acts_on_release_over_the_same_button_only() {
        let mut press = Press::default();
        assert!(!press.press(None));
        assert!(press.press(Some(1)));
        assert_eq!(press.shown(), Some(1));
        assert!(press.motion(Some(2)));
        assert_eq!(press.shown(), None);
        assert_eq!(press.release(Some(2)), None);
        press.press(Some(1));
        assert!(!press.motion(Some(1)));
        assert_eq!(press.release(Some(1)), Some(1));
        assert!(!press.is_held());
    }

    #[test]
    fn a_button_is_never_narrower_than_the_least_and_grows_with_its_label() {
        assert_eq!(width("OK"), MIN_WIDTH);
        assert!(width("Save the document as something else") > MIN_WIDTH);
    }

    #[test]
    fn a_held_accent_is_darker_and_keeps_its_alpha() {
        let accent = Color::from_argb(200, 10, 132, 255);
        let held = darker(accent, 0.18);
        assert_eq!(held.a(), 200);
        assert!(held.b() < accent.b() && held.g() < accent.g());
    }
}
