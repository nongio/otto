//! The "more" button: three dots that open a window's overflow menu.

// Rust guideline compliant 2026-02-21

use skia_safe::{Canvas, Paint, Point, RRect, Rect};

use crate::components::nav_pair;
use crate::theme::Theme;

/// Radius of each dot, in points.
const DOT_RADIUS: f32 = 1.6;
/// Distance between the dots' centres, in points.
const DOT_STEP: f32 = 5.0;

/// Draws the button filling `rect`.
///
/// `lit` while it is hovered, held or its menu is open: the ground steps up
/// from the faint resting one.
pub fn draw(canvas: &Canvas, rect: Rect, lit: bool, theme: &Theme) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(if lit {
        theme.fill_secondary
    } else {
        theme.fill_tertiary
    });
    let radius = nav_pair::RADIUS;
    canvas.draw_rrect(RRect::new_rect_xy(rect, radius, radius), &paint);
    paint.set_color(theme.text_primary);
    for step in [-1.0, 0.0, 1.0] {
        canvas.draw_circle(
            Point::new(rect.center_x() + step * DOT_STEP, rect.center_y()),
            DOT_RADIUS,
            &paint,
        );
    }
}
