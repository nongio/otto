//! Level meter: how loud a signal is right now, as a filled bar.
//!
//! The bar reads in decibels from [`FLOOR_DB`] to full scale, so a quiet
//! voice still moves it. It is green up to [`WARM_DB`], yellow up to
//! [`HOT_DB`] and red above, the colours showing through only as far as the
//! level reaches. [`draw_against`] also shows, in grey behind it, the
//! level before processing, so what was taken out shows. No state of its own: the caller passes the level each
//! time it draws, and owns how fast it rises and falls.

// Rust guideline compliant 2026-02-21

use skia_safe::{Canvas, ClipOp, Color, Paint, RRect, Rect};

use crate::theme::Theme;

/// The thickness the design was tuned at; [`draw`] fills its `rect`.
pub const THICKNESS: f32 = 6.0;

/// The quietest level the bar shows, in dBFS; anything below reads empty.
pub const FLOOR_DB: f32 = -60.0;
/// Where the bar turns from green to yellow, in dBFS.
pub const WARM_DB: f32 = -12.0;
/// Where it turns red, close to clipping, in dBFS.
pub const HOT_DB: f32 = -3.0;

/// How much of the bar a linear peak (0.0 silence, 1.0 full scale) fills.
#[must_use]
pub fn fraction(peak: f32) -> f32 {
    if peak <= 0.0 || !peak.is_finite() {
        return 0.0;
    }
    fraction_db(20.0 * peak.log10())
}

fn fraction_db(db: f32) -> f32 {
    ((db - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0)
}

/// Draw a horizontal meter into `rect` showing linear peak `peak`.
///
/// `enabled` false greys it, for a signal muted at its source.
pub fn draw(canvas: &Canvas, rect: Rect, peak: f32, enabled: bool, theme: &Theme) {
    let track = track(canvas, rect, theme);
    draw_level(canvas, rect, track, peak, enabled, theme);
}

/// Draw a meter showing `peak` over `before`, the level of the same signal
/// before something processed it, in grey: the grey left showing is what
/// the processing took out.
pub fn draw_against(canvas: &Canvas, rect: Rect, peak: f32, before: f32, theme: &Theme) {
    let track = track(canvas, rect, theme);
    let ghost = fraction(before) * rect.width();
    if ghost > 0.0 {
        canvas.save();
        canvas.clip_rrect(track, ClipOp::Intersect, true);
        canvas.draw_rect(
            Rect::from_ltrb(rect.left, rect.top, rect.left + ghost, rect.bottom),
            &fill(theme.fill_primary),
        );
        canvas.restore();
    }
    draw_level(canvas, rect, track, peak, true, theme);
}

fn track(canvas: &Canvas, rect: Rect, theme: &Theme) -> RRect {
    let radius = rect.height() / 2.0;
    let track = RRect::new_rect_xy(rect, radius, radius);
    canvas.draw_rrect(track, &fill(theme.control_track));
    track
}

fn draw_level(canvas: &Canvas, rect: Rect, track: RRect, peak: f32, enabled: bool, theme: &Theme) {
    let filled = fraction(peak) * rect.width();
    if filled <= 0.0 {
        return;
    }
    let x_at = |db: f32| rect.left + fraction_db(db) * rect.width();
    let zones = if enabled {
        [
            (rect.left, x_at(WARM_DB), theme.accent_green),
            (x_at(WARM_DB), x_at(HOT_DB), theme.accent_yellow),
            (x_at(HOT_DB), rect.right, theme.accent_red),
        ]
    } else {
        [(rect.left, rect.right, theme.fill_primary); 3]
    };
    canvas.save();
    canvas.clip_rrect(track, ClipOp::Intersect, true);
    canvas.clip_rect(
        Rect::from_ltrb(rect.left, rect.top, rect.left + filled, rect.bottom),
        ClipOp::Intersect,
        true,
    );
    for (left, right, color) in zones {
        canvas.draw_rect(
            Rect::from_ltrb(left, rect.top, right, rect.bottom),
            &fill(color),
        );
    }
    canvas.restore();
}

fn fill(color: Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    paint
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_reads_in_decibels_from_the_floor_to_full_scale() {
        assert_eq!(fraction(0.0), 0.0);
        assert_eq!(fraction(1.0), 1.0);
        assert_eq!(fraction(2.0), 1.0);
        // -20 dB is two thirds of the way up a 60 dB bar.
        assert!((fraction(0.1) - 2.0 / 3.0).abs() < 1e-4);
        // Below the floor reads empty.
        assert_eq!(fraction(0.0001), 0.0);
    }
}
