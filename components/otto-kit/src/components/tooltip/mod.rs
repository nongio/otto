//! Tooltip: a small label that names a control after the pointer rests on it.
//!
//! The pointer has to stay on a control for [`DELAY`] before its tip shows.
//! Once one has shown, the pointer moving on to a neighbour shows the next
//! straight away, and still does for [`GRACE`] after it left the controls.
//! A press or a key puts the tip away, and it stays away until the pointer
//! moves to another control. It sits under the control, or over it when
//! there is no room below.
//!
//! Split like [`color_picker`](crate::components::color_picker):
//!
//! - this module is the pure part: the label's [`size`] and [`draw`], with
//!   no connection and no surface, so it can be drawn anywhere;
//! - [`state`] is the timing, a state machine that takes the time it is
//!   handed and keeps no clock of its own;
//! - [`popup`] is the client half, [`Tooltip`]: an application hands it the
//!   control under the pointer (its text and its rect) and nothing else. It
//!   owns the popup surface and the timer.

// Rust guideline compliant 2026-02-21

pub mod popup;
pub mod state;

use std::time::Duration;

use skia_safe::{Canvas, Paint, PaintStyle, RRect, Rect};

use crate::common::Renderable;
use crate::components::label::Label;
use crate::theme::Theme;
use crate::typography::{measure_runs, styles};

pub use popup::Tooltip;
pub use state::TooltipState;

/// How long the pointer rests on a control before its tip shows. Long enough
/// that passing over the controls on the way somewhere else shows nothing.
pub const DELAY: Duration = Duration::from_millis(600);

/// How long after a tip hides the next control still shows its own at once,
/// so reading along a row of buttons doesn't wait at each one.
pub const GRACE: Duration = Duration::from_millis(500);

/// The label's height.
pub const HEIGHT: f32 = 24.0;
/// Between the label's text and its edges.
const PADDING_X: f32 = 8.0;
/// Between the text and the shortcut after it.
const SHORTCUT_GAP: f32 = 10.0;
/// The label's corner radius.
pub const CORNER: f32 = 6.0;
/// Between the control and the label.
pub const GAP: f32 = 6.0;
/// The widest a label grows; longer text is cut short with an ellipsis.
const MAX_WIDTH: f32 = 320.0;

/// What a tip says, and the control it is for.
#[derive(Debug, Clone, PartialEq)]
pub struct Tip {
    /// What the control does, in a few words.
    pub text: String,
    /// Its key in the glyphs a menu shows (`⌃⇧E`), after the text in a
    /// quieter colour.
    pub shortcut: Option<String>,
    /// The control's box, in the coordinates of the surface it is drawn on.
    pub anchor: Rect,
}

impl Tip {
    /// A tip saying `text` for the control at `anchor`.
    pub fn new(text: impl Into<String>, anchor: Rect) -> Self {
        Self {
            text: text.into(),
            shortcut: None,
            anchor,
        }
    }

    /// With `shortcut` after the text, when there is one. Written as an app
    /// writes it for its menus (`Ctrl+Shift+E`, see
    /// [`Shortcut::parse`](crate::app_menu::Shortcut::parse)) and shown in
    /// the glyphs the menus show (`⌃⇧E`); text that is no shortcut shows as
    /// it is.
    #[must_use]
    pub fn with_shortcut(mut self, shortcut: Option<&str>) -> Self {
        self.shortcut = shortcut.map(|text| {
            crate::app_menu::Shortcut::parse(text)
                .map_or_else(|| text.to_owned(), |shortcut| shortcut.glyphs())
        });
        self
    }
}

/// The widths of the text and the shortcut, each fitted to the label.
fn widths(text: &str, shortcut: Option<&str>) -> (f32, Option<f32>) {
    let font = styles::CALLOUT.font();
    let text_w = measure_runs(&font, text).ceil();
    let shortcut_w = shortcut.map(|keys| measure_runs(&font, keys).ceil());
    (text_w, shortcut_w)
}

/// The label's size for `text` and its `shortcut`.
pub fn size(text: &str, shortcut: Option<&str>) -> (f32, f32) {
    let (text_w, shortcut_w) = widths(text, shortcut);
    let content = text_w + shortcut_w.map_or(0.0, |w| SHORTCUT_GAP + w);
    ((content + 2.0 * PADDING_X).min(MAX_WIDTH), HEIGHT)
}

/// Paint the label filling a canvas `size` big.
pub fn draw(canvas: &Canvas, size: (f32, f32), text: &str, shortcut: Option<&str>, theme: &Theme) {
    let card = Rect::from_wh(size.0, size.1);
    let shape = RRect::new_rect_xy(card, CORNER, CORNER);
    canvas.clear(skia_safe::Color::TRANSPARENT);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(theme.material_tooltip);
    canvas.draw_rrect(shape, &paint);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(Theme::HAIRLINE_WIDTH);
    paint.set_color(theme.hairline());
    canvas.draw_rrect(shape, &paint);

    let font = styles::CALLOUT.font();
    let cy = size.1 / 2.0;
    let inner = size.0 - 2.0 * PADDING_X;
    let (_, shortcut_w) = widths(text, shortcut);
    let room = shortcut_w.map_or(inner, |w| (inner - SHORTCUT_GAP - w).max(0.0));
    let text = crate::typography::ellipsize(&font, text, room);
    Label::new(text)
        .with_style(styles::CALLOUT)
        .with_color(theme.text_primary)
        .centered_on(PADDING_X, cy)
        .render(canvas);
    if let (Some(keys), Some(w)) = (shortcut, shortcut_w) {
        Label::new(keys)
            .with_style(styles::CALLOUT)
            .with_color(theme.text_secondary)
            .centered_on(size.0 - PADDING_X - w, cy)
            .render(canvas);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_widens_the_label_and_long_text_stops_at_the_cap() {
        let (plain, h) = size("Zoom In", None);
        let (keyed, _) = size("Zoom In", Some("Ctrl++"));
        assert_eq!(h, HEIGHT);
        assert!(keyed > plain + SHORTCUT_GAP);
        let (long, _) = size(&"word ".repeat(200), None);
        assert_eq!(long, MAX_WIDTH);
    }

    #[test]
    fn a_shortcut_shows_in_the_menus_glyphs() {
        let tip = Tip::new("Markup Tools", Rect::new_empty()).with_shortcut(Some("Ctrl+Shift+E"));
        assert_eq!(tip.shortcut.as_deref(), Some("⌃⇧E"));
        let tip = Tip::new("Scroll", Rect::new_empty()).with_shortcut(Some("↑ ↓"));
        assert_eq!(tip.shortcut.as_deref(), Some("↑ ↓"));
    }
}
