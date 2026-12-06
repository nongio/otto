//! Radio button: one choice of several, only one of which is chosen.
//!
//! A ring when not chosen, an accent disc with a white dot when chosen. No
//! state of its own: the caller owns which choice is selected, draws one per
//! choice and records where each was drawn to hit-test presses.

// Rust guideline compliant 2026-02-21

use skia_safe::{Canvas, Color, Paint, PaintStyle, Point, Rect};

use crate::theme::Theme;

/// The diameter the design was tuned at; [`draw`] scales to its `rect`.
pub const SIZE: f32 = 18.0;

/// The ring around a choice not chosen, in points.
const RING_WIDTH: f32 = 1.5;
/// The chosen dot's diameter, as a share of the button's.
const DOT_SHARE: f32 = 0.4;

/// Interaction state, set by the caller from pointer tracking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadioInteraction {
    Normal,
    Hovered,
    Pressed,
    Disabled,
}

/// Is `(x, y)` within the button? Reads the same `rect` [`draw`] paints
/// into.
#[must_use]
pub fn hit_test(rect: Rect, x: f32, y: f32) -> bool {
    x >= rect.left && x <= rect.right && y >= rect.top && y <= rect.bottom
}

/// Draw the button into `rect`, a circle as wide as its shorter side.
pub fn draw(
    canvas: &Canvas,
    rect: Rect,
    selected: bool,
    interaction: RadioInteraction,
    theme: &Theme,
) {
    let r = rect.width().min(rect.height()) / 2.0;
    let center = Point::new(rect.center_x(), rect.center_y());
    let alpha = if interaction == RadioInteraction::Disabled {
        0.5
    } else {
        1.0
    };
    if selected {
        let disc = match interaction {
            RadioInteraction::Pressed => mix_toward(theme.accent, 0, 0.12),
            RadioInteraction::Hovered => mix_toward(theme.accent, 255, 0.12),
            _ => theme.accent,
        };
        canvas.draw_circle(center, r, &fill(scale_alpha(disc, alpha)));
        canvas.draw_circle(
            center,
            r * DOT_SHARE,
            &fill(scale_alpha(Color::WHITE, alpha)),
        );
        return;
    }
    let ground = match interaction {
        RadioInteraction::Pressed => theme.fill_primary,
        RadioInteraction::Hovered => theme.fill_secondary,
        _ => Color::TRANSPARENT,
    };
    if ground.a() > 0 {
        canvas.draw_circle(center, r, &fill(ground));
    }
    // The ring is `fill_primary`, the firmest neutral fill, as the switch's
    // off track is.
    canvas.draw_circle(
        center,
        r - RING_WIDTH / 2.0,
        &stroke(scale_alpha(theme.fill_primary, alpha), RING_WIDTH),
    );
}

fn fill(color: Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    paint
}

fn stroke(color: Color, width: f32) -> Paint {
    let mut paint = fill(color);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(width);
    paint
}

fn scale_alpha(color: Color, factor: f32) -> Color {
    let a = (f32::from(color.a()) * factor).round().clamp(0.0, 255.0) as u8;
    Color::from_argb(a, color.r(), color.g(), color.b())
}

fn mix_toward(color: Color, target: u8, t: f32) -> Color {
    let mix = |c: u8| (f32::from(c) + (f32::from(target) - f32::from(c)) * t).round() as u8;
    Color::from_argb(color.a(), mix(color.r()), mix(color.g()), mix(color.b()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_test_matches_the_drawn_rect() {
        let rect = Rect::from_xywh(10.0, 10.0, SIZE, SIZE);
        assert!(hit_test(rect, 15.0, 15.0));
        assert!(!hit_test(rect, 5.0, 15.0));
    }
}
