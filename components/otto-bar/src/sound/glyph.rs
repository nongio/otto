//! The indicator's glyph: a speaker with a wave lit per third of the
//! volume, struck through while muted, or a red microphone while an app
//! records.

use otto_kit::skia::{Canvas, Color, Paint, PathBuilder, Rect};

use otto_kit::prelude::AppContext;

use super::recording::draw_microphone;
use super::snapshot;
use super::visible;
use crate::battery::with_alpha;

/// The glyph's width: the speaker and its three waves.
const GLYPH_WIDTH: f32 = 20.0;
/// The glyph's height, centred in the bar.
const GLYPH_HEIGHT: f32 = 14.0;
/// Alpha of a wave that is not lit.
const UNLIT: f32 = 0.3;

/// How many of the three waves are lit for `volume`, 0.0 to 1.0: none at
/// silence, then one per third.
#[must_use]
pub fn waves(volume: f32, muted: bool) -> usize {
    if muted || volume <= 0.005 {
        0
    } else {
        ((volume * 3.0).ceil() as usize).clamp(1, 3)
    }
}

/// How wide the indicator is, or zero when it is not drawn.
pub fn width() -> f32 {
    if visible() {
        GLYPH_WIDTH
    } else {
        0.0
    }
}

/// Draw the indicator at `x`, vertically centred in a bar `height` tall,
/// in `color`. While an app records from a microphone it is a microphone
/// in the theme's red instead, or in `color` on an open menu's pill
/// (`active`), which already marks it.
pub fn draw(canvas: &Canvas, x: f32, height: f32, color: Color, active: bool) {
    if !visible() {
        return;
    }
    let snapshot = snapshot();
    if !snapshot.recorders.is_empty() {
        let red = AppContext::current_theme().accent_red;
        let color = if active { color } else { red };
        draw_microphone(canvas, x, GLYPH_WIDTH, height, color);
        return;
    }
    let (volume, muted) = snapshot
        .output
        .map_or((0.0, false), |o| (o.volume, o.muted));
    draw_glyph(canvas, x, height, color, volume, muted);
}

/// The speaker at `x` for `volume`, 0.0 to 1.0, struck through when
/// `muted`.
pub fn draw_glyph(canvas: &Canvas, x: f32, height: f32, color: Color, volume: f32, muted: bool) {
    let lit = waves(volume, muted);
    let top = ((height - GLYPH_HEIGHT) / 2.0).round();
    let cy = top + GLYPH_HEIGHT / 2.0;

    // The speaker: a box and its cone.
    let mut fill = Paint::default();
    fill.set_anti_alias(true);
    fill.set_color(color);
    let mut body = PathBuilder::new();
    body.move_to((x + 1.0, cy - 2.5));
    body.line_to((x + 4.0, cy - 2.5));
    body.line_to((x + 8.0, cy - 6.0));
    body.line_to((x + 8.0, cy + 6.0));
    body.line_to((x + 4.0, cy + 2.5));
    body.line_to((x + 1.0, cy + 2.5));
    body.close();
    canvas.draw_path(&body.detach(), &fill);

    // The waves, inside out, each lit or faint.
    for (i, radius) in [3.5_f32, 6.5, 9.5].iter().enumerate() {
        let wave_color = if i < lit {
            color
        } else {
            with_alpha(color, UNLIT * f32::from(color.a()) / 255.0)
        };
        let paint = stroke(wave_color, 1.5);
        let oval = Rect::from_xywh(x + 8.0 - radius, cy - radius, radius * 2.0, radius * 2.0);
        // Skia's angles run clockwise from the right: -45° to 45° is the
        // arc on the speaker's open side.
        let sweep = 80.0 - i as f32 * 8.0;
        canvas.draw_arc(oval, -sweep / 2.0, sweep, false, &paint);
    }

    if muted {
        let paint = stroke(color, 1.6);
        canvas.draw_line(
            (x + 1.0, top),
            (x + GLYPH_WIDTH - 1.0, top + GLYPH_HEIGHT),
            &paint,
        );
    }
}

pub(super) fn stroke(color: Color, width: f32) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(otto_kit::skia::paint::Style::Stroke);
    paint.set_stroke_width(width);
    paint.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    paint.set_color(color);
    paint
}
