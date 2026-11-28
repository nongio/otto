//! The lit edge of the surfaces that float over a window.
//!
//! A panel or popup (a menu, a palette) takes the lit edge, [`draw`]: a
//! light hairline rim that catches the light at the top and bottom edges and
//! fades out across the middle, the way a bevel does.

// Rust guideline compliant 2026-02-21

use skia_safe::{gradient_shader, Canvas, Color, Paint, PaintStyle, Point, RRect, Rect, TileMode};

use crate::theme::Theme;

/// The colours of the edge in one scheme.
struct EdgeColors {
    /// The inner rim at its top edge.
    rim_top: Color,
    /// The inner rim at its bottom edge.
    rim_bottom: Color,
}

/// The edge on a light backdrop.
const EDGE_LIGHT: EdgeColors = EdgeColors {
    rim_top: Color::from_argb(0xE6, 0xFF, 0xFF, 0xFF),
    rim_bottom: Color::from_argb(0x80, 0xFF, 0xFF, 0xFF),
};

/// The edge on a dark backdrop.
const EDGE_DARK: EdgeColors = EdgeColors {
    rim_top: Color::from_argb(0x59, 0xFF, 0xFF, 0xFF),
    rim_bottom: Color::from_argb(0x1F, 0xFF, 0xFF, 0xFF),
};

/// Draw the lit edge of a panel or popup filling `rect` with corner `radius`.
///
/// The rim is `width` wide and falls inside `rect`, its outside edge
/// `rect`'s. `opacity` scales it.
pub fn draw(canvas: &Canvas, rect: Rect, radius: f32, width: f32, opacity: f32, theme: &Theme) {
    let colors = if theme.is_dark() {
        &EDGE_DARK
    } else {
        &EDGE_LIGHT
    };

    let rim = inset_rrect(rect, radius, width / 2.0);
    let clear = Color::from_argb(0x00, 0xFF, 0xFF, 0xFF);
    let stops = [colors.rim_top, clear, clear, colors.rim_bottom];
    let positions = [0.0, 0.35, 0.65, 1.0];
    let mut paint = stroke(width);
    if let Some(shader) = gradient_shader::linear(
        (
            Point::new(rect.left, rect.top),
            Point::new(rect.left, rect.bottom),
        ),
        &stops[..],
        &positions[..],
        TileMode::Clamp,
        None,
        None,
    ) {
        paint.set_shader(shader);
        paint.set_alpha_f(opacity);
        canvas.draw_rrect(rim, &paint);
    }
}

fn stroke(width: f32) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(width);
    paint
}

/// `rect` with corner `radius`, inset by `by` on every side.
fn inset_rrect(rect: Rect, radius: f32, by: f32) -> RRect {
    let r = (radius - by).max(0.0);
    RRect::new_rect_xy(rect.with_inset((by, by)), r, r)
}
