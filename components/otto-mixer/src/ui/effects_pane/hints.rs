//! The hint a setting's row shows under its control: a caption in the
//! secondary colour, wrapped to the row's width, which the row grows to fit.

use super::*;

/// The line height of a row's hint.
const HINT_LINE_H: f32 = 14.0;
/// How far above a row's bottom of [`PARAM_ROW_H`] its hint starts, so the
/// hint sits close under the control line.
const HINT_RISE: f32 = 10.0;
/// The room a row keeps under its hint.
const HINT_PAD: f32 = 8.0;
/// A hint wraps to at most this many lines.
const HINT_MAX_LINES: usize = 2;

/// The lines of `hint` across a row `width` wide.
pub(super) fn hint_lines(hint: Option<&str>, width: f32) -> Vec<String> {
    hint.map_or_else(Vec::new, |hint| {
        wrap(&styles::FOOTNOTE.font(), hint, width, HINT_MAX_LINES)
    })
}

/// The height of a row whose hint is `lines`: [`PARAM_ROW_H`] without one.
pub(super) fn row_height(lines: &[String]) -> f32 {
    if lines.is_empty() {
        PARAM_ROW_H
    } else {
        PARAM_ROW_H - HINT_RISE + lines.len() as f32 * HINT_LINE_H + HINT_PAD
    }
}

/// Draw a row's hint `lines` from `left`, under the control line of the
/// row starting at `top`.
pub(super) fn draw_hint(canvas: &Canvas, left: f32, top: f32, lines: &[String], theme: &Theme) {
    for (i, line) in lines.iter().enumerate() {
        let cy = top + PARAM_ROW_H - HINT_RISE + HINT_LINE_H * (i as f32 + 0.5);
        Label::new(line.as_str())
            .with_style(styles::FOOTNOTE)
            .with_color(theme.text_secondary)
            .centered_on(left, cy)
            .render(canvas);
    }
}
