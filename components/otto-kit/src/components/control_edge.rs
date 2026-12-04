//! The lit edge of the surfaces that float over a window.
//!
//! A panel or popup (a menu, a palette) takes the lit edge, [`draw`]: a
//! light hairline rim that catches the light at the top and bottom edges and
//! fades out across the middle, the way a bevel does.
//!
//! A card that floats over a window of its own colour — an in-app palette —
//! also takes the edge's shade, [`draw_outline`]: a dark hairline just outside
//! the rim, lit from the same side, so it is faintest where the rim is
//! brightest. The rim says "raised", the outline says "here it ends".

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

/// The colours of the outline in one scheme, top to bottom. Unlike the rim it
/// never fades out: an outline with gaps down the sides is no outline.
struct OutlineColors {
    top: Color,
    sides: Color,
    bottom: Color,
}

/// The outline on a light backdrop: a grey hairline.
const OUTLINE_LIGHT: OutlineColors = OutlineColors {
    top: Color::from_argb(0x33, 0x00, 0x00, 0x00),
    sides: Color::from_argb(0x47, 0x00, 0x00, 0x00),
    bottom: Color::from_argb(0x5C, 0x00, 0x00, 0x00),
};

/// The outline on a dark backdrop: a near-black one, where a light line would
/// read as a glow rather than an edge.
const OUTLINE_DARK: OutlineColors = OutlineColors {
    top: Color::from_argb(0x80, 0x00, 0x00, 0x00),
    sides: Color::from_argb(0x99, 0x00, 0x00, 0x00),
    bottom: Color::from_argb(0xB3, 0x00, 0x00, 0x00),
};

/// The rim's stops down the rect, shared by the edge and its outline so the
/// two are lit alike.
const POSITIONS: [f32; 4] = [0.0, 0.35, 0.65, 1.0];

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
    stroke_lit(canvas, rect, rim, &stops, width, opacity);
}

/// Draw the edge's outline around a card filling `rect` with corner `radius`:
/// a hairline `width` wide just *outside* `rect`, so the lit edge [`draw`]
/// puts inside it still shows.
pub fn draw_outline(canvas: &Canvas, rect: Rect, radius: f32, width: f32, theme: &Theme) {
    let colors = if theme.is_dark() {
        &OUTLINE_DARK
    } else {
        &OUTLINE_LIGHT
    };
    let half = width / 2.0;
    let line = RRect::new_rect_xy(rect.with_outset((half, half)), radius + half, radius + half);
    let stops = [colors.top, colors.sides, colors.sides, colors.bottom];
    stroke_lit(canvas, rect, line, &stops, width, 1.0);
}

/// Stroke `line` with `stops` running down `rect` at [`POSITIONS`].
fn stroke_lit(
    canvas: &Canvas,
    rect: Rect,
    line: RRect,
    stops: &[Color; 4],
    width: f32,
    opacity: f32,
) {
    let Some(shader) = gradient_shader::linear(
        (
            Point::new(rect.left, rect.top),
            Point::new(rect.left, rect.bottom),
        ),
        &stops[..],
        &POSITIONS[..],
        TileMode::Clamp,
        None,
        None,
    ) else {
        return;
    };
    let mut paint = stroke(width);
    paint.set_shader(shader);
    paint.set_alpha_f(opacity);
    canvas.draw_rrect(line, &paint);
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
