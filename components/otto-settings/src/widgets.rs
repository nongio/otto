//! Controls used by the settings rows.
//!
//! Each one draws itself into a rect and reports nothing back — there is no
//! hit-testing or state here yet. They exist so the panes can be looked at
//! before any of them is wired to the compositor.

use otto_kit::prelude::*;
use otto_kit::skia::{BlurStyle, ClipOp, MaskFilter, PaintStyle, PathEffect, Point, RRect};

/// Trailing-edge control width, so labels can be laid out against it.
pub const TOGGLE_W: f32 = 40.0;
pub const TOGGLE_H: f32 = 24.0;
pub const SLIDER_W: f32 = 160.0;
/// Track end to readout slot: clear of the knob (radius 8) at the far stop.
pub const SLIDER_READOUT_GAP: f32 = 18.0;
/// The same gap where the row has no room to spare.
pub const SLIDER_READOUT_GAP_TIGHT: f32 = 12.0;
/// Width of a row's pop-up button. The control itself is
/// `otto_kit::components::dropdown::field`; only the width is the pane's
/// choice.
pub const SELECT_W: f32 = 176.0;
/// The widest a pop-up button grows to fit its longest choice. Past this the
/// label clips, so the row's own label keeps room beside it.
pub const SELECT_MAX_W: f32 = 240.0;
pub const CONTROL_H: f32 = 24.0;

/// One size for every control's own text — a readout, a field's value, a
/// keycap, a button's label (set a weight heavier, see `BUTTON_TEXT`).
///
/// The same size as the pop-up button's label, the menu it drops, and the row
/// label beside it: a control's value is content, not an annotation of it, and
/// a row of mixed controls has to read as one line rather than as four
/// typographic accidents. `styles::SUBHEADLINE` is what the detail line under
/// a label uses — a control set in it looks like a caption of itself.
pub const CONTROL_TEXT: TextStyle = styles::BODY;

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

/// Text drawn so its optical centre sits on `cy`.
pub fn text_centered_y(
    canvas: &Canvas,
    text: &str,
    x: f32,
    cy: f32,
    style: TextStyle,
    color: Color,
) {
    Label::new(text)
        .with_style(style)
        .with_color(color)
        .centered_on(x, cy)
        .render(canvas);
}

pub fn text_right(
    canvas: &Canvas,
    text: &str,
    right: f32,
    cy: f32,
    style: TextStyle,
    color: Color,
) {
    let width = style.font().measure_str(text, None).0;
    text_centered_y(canvas, text, right - width, cy, style, color);
}

/// iOS-style switch, drawn by the toolkit's own control.
///
/// `knob_fraction` is where the knob sits: 0.0 off, 1.0 on, in between while
/// a flip is animating. The track colour follows it, so the pane gets the
/// slide and the colour change from one number.
pub fn toggle(canvas: &Canvas, x: f32, cy: f32, knob_fraction: f32, theme: &Theme) {
    let rect = Rect::from_xywh(x, cy - TOGGLE_H / 2.0, TOGGLE_W, TOGGLE_H);
    toggle::draw(
        canvas,
        rect,
        knob_fraction,
        ToggleInteraction::Normal,
        theme,
    );
}

/// `color` with its alpha scaled by `factor`, so a tint follows the scheme's
/// own foreground rather than a fixed black or white.
pub fn with_alpha_scaled(color: Color, factor: f32) -> Color {
    Color::from_argb(
        (color.a() as f32 * factor).round().clamp(0.0, 255.0) as u8,
        color.r(),
        color.g(),
        color.b(),
    )
}

/// Track, filled portion, and knob. The readout sits to the right of the
/// track, right-aligned in a `readout_w` slot.
pub fn slider(
    canvas: &Canvas,
    x: f32,
    cy: f32,
    (value, min, max): (f32, f32, f32),
    (readout, readout_w, gap): (&str, f32, f32),
    theme: &Theme,
) {
    let t = ((value - min) / (max - min)).clamp(0.0, 1.0);
    let track = Rect::from_xywh(x, cy - 2.0, SLIDER_W, 4.0);
    canvas.draw_rrect(
        RRect::new_rect_xy(track, 2.0, 2.0),
        &fill(with_alpha_scaled(theme.text_primary, 0.22)),
    );
    let filled = Rect::from_xywh(x, cy - 2.0, SLIDER_W * t, 4.0);
    canvas.draw_rrect(RRect::new_rect_xy(filled, 2.0, 2.0), &fill(theme.accent));

    let knob_x = x + SLIDER_W * t;
    let mut shadow = fill(Color::from_argb(0x38, 0, 0, 0));
    shadow.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, 2.0, false));
    canvas.draw_circle(Point::new(knob_x, cy + 1.0), 8.0, &shadow);
    canvas.draw_circle(Point::new(knob_x, cy), 8.0, &fill(Color::WHITE));
    canvas.draw_circle(
        Point::new(knob_x, cy),
        8.0,
        &stroke(theme.control_edge, 0.5),
    );

    // Right-aligned in its slot, so the readouts end on a common edge.
    let shown_w = CONTROL_TEXT.font().measure_str(readout, None).0;
    text_centered_y(
        canvas,
        readout,
        x + SLIDER_W + gap + (readout_w - shown_w).max(0.0),
        cy,
        CONTROL_TEXT,
        theme.text_secondary,
    );
}

/// The marks under a stepped slider's track, one per stop, so it reads as a
/// choice of a few values rather than a range. Drawn before the slider, so
/// the knob sits over them.
pub fn slider_ticks(canvas: &Canvas, x: f32, cy: f32, stops: usize, theme: &Theme) {
    if stops < 2 {
        return;
    }
    let paint = stroke(theme.text_secondary, 1.5);
    for i in 0..stops {
        let tx = x + SLIDER_W * i as f32 / (stops - 1) as f32;
        canvas.draw_line(Point::new(tx, cy + 6.0), Point::new(tx, cy + 10.0), &paint);
    }
}

/// A text row's field width. The rect itself comes from `view::text_rect`.
pub const TEXT_W: f32 = 220.0;

/// A text field at rest — what a row draws when it does *not* have the
/// keyboard. The focused one is drawn by `otto_kit`'s own `TextInput`, so this
/// only has to match its resting looks.
pub fn text_field(canvas: &Canvas, rect: Rect, value: &str, theme: &Theme) {
    let rrect = RRect::new_rect_xy(rect, 6.0, 6.0);
    canvas.draw_rrect(rrect, &fill(theme.fill_quaternary));
    canvas.draw_rrect(rrect, &stroke(theme.fill_secondary, 1.0));
    canvas.save();
    canvas.clip_rrect(rrect, ClipOp::Intersect, true);
    let style = CONTROL_TEXT;
    let (text, color) = if value.is_empty() {
        (otto_kit::t_owned!("settings-not-set"), theme.text_tertiary)
    } else {
        (
            otto_kit::typography::ellipsize(&style.font(), value, rect.width() - 18.0),
            theme.text_primary,
        )
    };
    text_centered_y(
        canvas,
        &text,
        rect.left + 9.0,
        rect.center_y(),
        style,
        color,
    );
    canvas.restore();
}

/// Break `text` into lines no wider than `width`, on word boundaries where it
/// can (a word too wide for a line on its own is broken between characters):
/// the paragraph a pane opens with, which is the only running text in the app.
/// Any run of whitespace, a catalogue's line breaks included, is one space.
pub fn wrap(text: &str, style: otto_kit::typography::TextStyle, width: f32) -> Vec<String> {
    let font = style.font();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    otto_kit::typography::wrap(&text, width, |piece| font.measure_str(piece, None).0)
}

/// A push button's label: the size of every other control's text, so a row's
/// button and the field beside it read at the same size, and a step heavier,
/// so the button reads as something to press rather than as more text.
const BUTTON_TEXT: TextStyle = styles::BODY_MEDIUM;

/// Horizontal padding inside a push button, and the gap between two of them.
const BUTTON_PAD: f32 = 12.0;
const BUTTON_GAP: f32 = 8.0;

/// Where each of a row's push buttons sits, in the order they are labelled.
///
/// Widths are measured from the labels rather than fixed, so "Add" does not
/// get the same box as "Remove". Drawing and hit-testing both come through
/// here so a press can never land on the button next door.
pub fn button_rects(right: f32, cy: f32, labels: &[&str]) -> Vec<Rect> {
    let style = BUTTON_TEXT;
    let widths: Vec<f32> = labels
        .iter()
        .map(|label| style.font().measure_str(label, None).0 + BUTTON_PAD * 2.0)
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + BUTTON_GAP * (labels.len() as f32 - 1.0);

    let mut x = right - total;
    widths
        .into_iter()
        .map(|width| {
            let rect = Rect::from_xywh(x, cy - CONTROL_H / 2.0, width, CONTROL_H);
            x += width + BUTTON_GAP;
            rect
        })
        .collect()
}

/// A checkbox filling `rect`: an outlined rounded square, or filled in the
/// accent with a tick when `checked`. The same look as Files' item lists.
pub fn checkbox(canvas: &Canvas, rect: Rect, checked: bool, theme: &Theme) {
    let rrect = RRect::new_rect_xy(rect, 4.0, 4.0);
    if !checked {
        canvas.draw_rrect(rrect, &stroke(theme.text_tertiary, 1.5));
        return;
    }
    canvas.draw_rrect(rrect, &fill(theme.accent));
    let mut tick = stroke(Color::WHITE, 2.0);
    tick.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    tick.set_stroke_join(otto_kit::skia::paint::Join::Round);
    let (x, y, s) = (rect.left, rect.top, rect.width());
    let mut path = otto_kit::skia::PathBuilder::new();
    path.move_to(Point::new(x + s * 0.26, y + s * 0.52));
    path.line_to(Point::new(x + s * 0.43, y + s * 0.69));
    path.line_to(Point::new(x + s * 0.75, y + s * 0.33));
    canvas.draw_path(&path.detach(), &tick);
}

/// A row's push buttons, in the rects [`button_rects`] places them at.
pub fn buttons(
    canvas: &Canvas,
    right: f32,
    cy: f32,
    labels: &[&str],
    pressed: Option<usize>,
    enabled: bool,
    theme: &Theme,
) {
    let style = BUTTON_TEXT;
    for (index, (label, rect)) in labels
        .iter()
        .zip(button_rects(right, cy, labels))
        .enumerate()
    {
        let rrect = RRect::new_rect_xy(rect, 6.0, 6.0);
        canvas.draw_rrect(rrect, &fill(button_fill(pressed == Some(index), theme)));
        canvas.draw_rrect(rrect, &stroke(theme.fill_secondary, 1.0));
        let width = style.font().measure_str(label, None).0;
        text_centered_y(
            canvas,
            label,
            rect.center_x() - width / 2.0,
            cy,
            style,
            if enabled {
                theme.text_primary
            } else {
                theme.text_tertiary
            },
        );
    }
}

/// A segmented control's height: a little taller than a pop-up, since it
/// is the row's only control and spans it.
pub const TABS_H: f32 = 28.0;

/// The track's corner radius: a touch rounder than a pop-up's 6, which
/// leaves the open tab inside it at 5.
const TABS_RADIUS: f32 = 7.0;

/// A tab's label: the size of the row labels around it, at medium weight
/// so the bar reads as the pane's navigation rather than one more row.
const TAB_TEXT: TextStyle = styles::BODY_MEDIUM;

/// How far the open tab sits inside the track.
const TABS_INSET: f32 = 2.0;

/// The segmented control's track, spanning `left` to `right` on `cy`.
pub fn tabs_rect(left: f32, right: f32, cy: f32) -> Rect {
    Rect::from_ltrb(left, cy - TABS_H / 2.0, right, cy + TABS_H / 2.0)
}

/// Which of `count` segments `x` falls in, if `(x, y)` is on the track.
pub fn tab_at(rect: Rect, count: usize, x: f32, y: f32) -> Option<usize> {
    if count == 0 || x < rect.left || x >= rect.right || y < rect.top || y >= rect.bottom {
        return None;
    }
    let width = rect.width() / count as f32;
    Some((((x - rect.left) / width) as usize).min(count - 1))
}

/// A segmented control: one segment per label on a rounded-rect track,
/// cornered like the pop-ups and fields beside it. The open tab is a flat
/// dark fill under white text, with no shadow: told apart by contrast, not
/// by depth. A label too long for its segment is cut with an ellipsis.
pub fn tabs(canvas: &Canvas, rect: Rect, labels: &[&str], selected: usize, theme: &Theme) {
    canvas.draw_rrect(
        RRect::new_rect_xy(rect, TABS_RADIUS, TABS_RADIUS),
        &fill(theme.fill_secondary),
    );
    if labels.is_empty() {
        return;
    }
    let width = rect.width() / labels.len() as f32;
    for (index, label) in labels.iter().enumerate() {
        let segment = Rect::from_xywh(
            rect.left + width * index as f32,
            rect.top,
            width,
            rect.height(),
        );
        let chosen = index == selected;
        if chosen {
            // Inset by the track's padding, with its corners inset by the
            // same, so the two curves run parallel.
            let open = segment.with_inset((TABS_INSET, TABS_INSET));
            let radius = TABS_RADIUS - TABS_INSET;
            let rrect = RRect::new_rect_xy(open, radius, radius);
            canvas.draw_rrect(rrect, &fill(tab_selected_fill(theme)));
        }
        let text = otto_kit::typography::ellipsize(&TAB_TEXT.font(), label, width - 16.0);
        let text_w = TAB_TEXT.font().measure_str(&text, None).0;
        text_centered_y(
            canvas,
            &text,
            segment.center_x() - text_w / 2.0,
            segment.center_y(),
            TAB_TEXT,
            if chosen {
                Color::WHITE
            } else {
                theme.text_secondary
            },
        );
    }
}

/// The open tab's fill: a solid dark grey under white text. On a dark
/// window the same grey would sink into it, so there it is lifted to a
/// mid grey that still carries white text.
fn tab_selected_fill(theme: &Theme) -> Color {
    if theme.is_dark() {
        Color::from_rgb(0x63, 0x63, 0x66)
    } else {
        Color::from_rgb(0x3A, 0x3A, 0x3C)
    }
}

/// The "Choose…" button's width, and the gap between it and the path field.
pub const CHOOSE_W: f32 = 84.0;
const CHOOSE_GAP: f32 = 8.0;
/// The path field beside it.
const FILE_FIELD_W: f32 = 196.0;

/// A push button's ground.
///
/// Pressed is one step further up the same fill scale the button already
/// stands on, rather than a colour of its own: it then reads as pressed in
/// both colour schemes, and against whatever the row sits on.
fn button_fill(pressed: bool, theme: &Theme) -> otto_kit::skia::Color {
    if pressed {
        theme.fill_secondary
    } else {
        theme.fill_tertiary
    }
}

/// Where the "Choose…" button sits, for drawing and for hit-testing.
pub fn choose_rect(right: f32, cy: f32) -> Rect {
    Rect::from_xywh(right - CHOOSE_W, cy - CONTROL_H / 2.0, CHOOSE_W, CONTROL_H)
}

/// Narrowest the path field is allowed to get before it stops giving room
/// back to the label.
const FILE_FIELD_MIN: f32 = 80.0;

/// The path field's rect, given the row's trailing edge and `floor` — the
/// leftmost point the row's controls may start at, which is what the label
/// beside them needs.
///
/// At a comfortable width the field is [`FILE_FIELD_W`] and the floor never
/// binds. In a narrow window the field is what gives way, down to
/// [`FILE_FIELD_MIN`]: a path is elided gracefully, a label that has run out
/// of room simply disappears.
pub fn file_field_rect(right: f32, floor: f32, cy: f32) -> Rect {
    let trailing = right - CHOOSE_W - CHOOSE_GAP;
    let left = (trailing - FILE_FIELD_W).max(floor.min(trailing - FILE_FIELD_MIN));
    Rect::from_ltrb(left, cy - CONTROL_H / 2.0, trailing, cy + CONTROL_H / 2.0)
}

/// A file setting: the chosen path, and the button that changes it.
///
/// The path reads from the left like any other field's text. When it does not
/// fit, the *head* is elided — the file's own name is what identifies it, and
/// truncating that away to keep `/home/user/` would leave the one part nobody
/// needs.
pub fn file_field(
    canvas: &Canvas,
    right: f32,
    floor: f32,
    cy: f32,
    value: &str,
    pressed: bool,
    theme: &Theme,
) {
    let button = choose_rect(right, cy);
    let field = file_field_rect(right, floor, cy);

    let rrect = RRect::new_rect_xy(field, 6.0, 6.0);
    canvas.draw_rrect(rrect, &fill(theme.fill_quaternary));
    canvas.draw_rrect(rrect, &stroke(theme.fill_secondary, 1.0));
    canvas.save();
    canvas.clip_rrect(rrect, ClipOp::Intersect, true);
    let style = CONTROL_TEXT;
    let (text, color) = if value.is_empty() {
        (
            otto_kit::t_owned!("settings-no-file-chosen"),
            theme.text_tertiary,
        )
    } else {
        (value.to_string(), theme.text_primary)
    };
    // Left aligned, like every other field's text. The file's own name is what
    // identifies it, so what a too-long path loses is its leading directories:
    // the head is elided rather than the tail truncated.
    let inner = field.width() - 18.0;
    let text = otto_kit::typography::ellipsize_head(&style.font(), &text, inner);
    text_centered_y(canvas, &text, field.left + 9.0, cy, style, color);
    canvas.restore();

    let brrect = RRect::new_rect_xy(button, 6.0, 6.0);
    canvas.draw_rrect(brrect, &fill(button_fill(pressed, theme)));
    canvas.draw_rrect(brrect, &stroke(theme.fill_secondary, 1.0));
    let label = otto_kit::t!("settings-choose");
    let label_w = BUTTON_TEXT.font().measure_str(label, None).0;
    text_centered_y(
        canvas,
        label,
        button.center_x() - label_w / 2.0,
        cy,
        BUTTON_TEXT,
        theme.text_primary,
    );
}

/// Editable-looking field drawn into a rect the caller has measured, for
/// controls that share a row and so cannot each claim a fixed width.
///
/// `placeholder` stands in while the value is empty, so a freshly added
/// shortcut says what is missing rather than showing a blank box.
pub fn field_box(canvas: &Canvas, rect: Rect, value: &str, placeholder: &str, theme: &Theme) {
    let rrect = RRect::new_rect_xy(rect, 6.0, 6.0);
    canvas.draw_rrect(rrect, &fill(theme.fill_quaternary));
    canvas.draw_rrect(rrect, &stroke(theme.fill_secondary, 1.0));
    canvas.save();
    canvas.clip_rrect(rrect, ClipOp::Intersect, true);
    let (text, color) = if value.is_empty() {
        (placeholder, theme.text_tertiary)
    } else {
        (value, theme.text_primary)
    };
    text_centered_y(
        canvas,
        text,
        rect.left + 9.0,
        rect.center_y(),
        CONTROL_TEXT,
        color,
    );
    canvas.restore();
}

/// Side of the square "+"/"−" buttons that add and remove a line.
pub const LINE_BUTTON: f32 = 24.0;

/// A "+" or "−" button. `plus` picks which stroke it gets — the two are the
/// same control, and drawing them from one function keeps them identical.
pub fn line_button(canvas: &Canvas, rect: Rect, plus: bool, pressed: bool, theme: &Theme) {
    let rrect = RRect::new_rect_xy(rect, 6.0, 6.0);
    canvas.draw_rrect(rrect, &fill(button_fill(pressed, theme)));
    canvas.draw_rrect(rrect, &stroke(theme.fill_secondary, 1.0));

    let mut paint = stroke(theme.text_primary, 1.6);
    paint.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    let (cx, cy) = (rect.center_x(), rect.center_y());
    let arm = 5.0;
    canvas.draw_line(Point::new(cx - arm, cy), Point::new(cx + arm, cy), &paint);
    if plus {
        canvas.draw_line(Point::new(cx, cy - arm), Point::new(cx, cy + arm), &paint);
    }
}

/// The button that listens for a shortcut's combination to be pressed.
///
/// A dot at rest; while `listening` the button fills with the accent and the
/// dot turns into a stop square, which is what pressing it again does.
pub fn record_button(canvas: &Canvas, rect: Rect, listening: bool, pressed: bool, theme: &Theme) {
    let rrect = RRect::new_rect_xy(rect, 6.0, 6.0);
    let (cx, cy) = (rect.center_x(), rect.center_y());
    if listening {
        canvas.draw_rrect(rrect, &fill(theme.accent));
        let side = 7.0;
        canvas.draw_rrect(
            RRect::new_rect_xy(
                Rect::from_xywh(cx - side / 2.0, cy - side / 2.0, side, side),
                1.5,
                1.5,
            ),
            &fill(otto_kit::skia::Color::WHITE),
        );
    } else {
        canvas.draw_rrect(rrect, &fill(button_fill(pressed, theme)));
        canvas.draw_rrect(rrect, &stroke(theme.fill_secondary, 1.0));
        canvas.draw_circle(Point::new(cx, cy), 4.0, &fill(theme.text_primary));
    }
}

/// A shortcut's key field while it listens: what has been held so far, or a
/// prompt, framed in the accent so the line taking the keys stands out.
pub fn listening_field(canvas: &Canvas, rect: Rect, held: &str, prompt: &str, theme: &Theme) {
    let rrect = RRect::new_rect_xy(rect, 6.0, 6.0);
    canvas.draw_rrect(rrect, &fill(theme.fill_quaternary));
    canvas.draw_rrect(rrect, &stroke(theme.accent, 2.0));
    canvas.save();
    canvas.clip_rrect(rrect, ClipOp::Intersect, true);
    let (text, color) = if held.is_empty() {
        (prompt, theme.text_secondary)
    } else {
        (held, theme.text_primary)
    };
    text_centered_y(
        canvas,
        text,
        rect.left + 9.0,
        rect.center_y(),
        CONTROL_TEXT,
        color,
    );
    canvas.restore();
}

const KEYCAP_GAP: f32 = 4.0;
const KEYCAP_PAD: f32 = 7.0;

/// The keycaps a combination breaks into, their widths, and the width of the
/// whole run. Drawing and measuring both come through here, so the room a
/// label is given can never disagree with what is drawn beside it.
fn keycaps(combo: &str) -> (Vec<&str>, Vec<f32>, f32) {
    let keys: Vec<&str> = combo.split('+').map(|k| k.trim()).collect();
    let widths: Vec<f32> = keys
        .iter()
        .map(|k| CONTROL_TEXT.font().measure_str(k, None).0 + KEYCAP_PAD * 2.0)
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + KEYCAP_GAP * (keys.len() as f32 - 1.0);
    (keys, widths, total)
}

/// How wide a key combination draws, so a label can be laid out against it.
pub fn key_combo_width(combo: &str) -> f32 {
    keycaps(combo).2
}

/// Key combination shown as individual keycaps.
pub fn key_combo(canvas: &Canvas, right: f32, cy: f32, combo: &str, theme: &Theme) {
    let style = CONTROL_TEXT;
    let gap = KEYCAP_GAP;
    let pad = KEYCAP_PAD;
    let (keys, widths, total) = keycaps(combo);

    let mut x = right - total;
    for (key, width) in keys.iter().zip(&widths) {
        let rect = Rect::from_xywh(x, cy - 11.0, *width, 22.0);
        let rrect = RRect::new_rect_xy(rect, 5.0, 5.0);
        canvas.draw_rrect(rrect, &fill(theme.fill_tertiary));
        canvas.draw_rrect(rrect, &stroke(theme.fill_secondary, 1.0));
        text_centered_y(canvas, key, x + pad, cy, style, theme.text_primary);
        x += width + gap;
    }
}

fn restart_text() -> &'static str {
    otto_kit::t!("settings-restart-required")
}

/// How wide the "restart required" pill draws, so a label can be laid out
/// against it.
pub fn restart_pill_width() -> f32 {
    styles::CAPTION_2.font().measure_str(restart_text(), None).0 + 14.0
}

/// "Restart required" pill. Amber regardless of theme — it is a status, not
/// a surface.
pub fn restart_pill(canvas: &Canvas, x: f32, cy: f32) {
    let text = restart_text();
    let style = styles::CAPTION_2;
    let width = restart_pill_width();
    let rect = Rect::from_xywh(x, cy - 9.0, width, 18.0);
    canvas.draw_rrect(
        RRect::new_rect_xy(rect, 9.0, 9.0),
        &fill(Color::from_argb(0x24, 0xFF, 0x9F, 0x0A)),
    );
    text_centered_y(
        canvas,
        text,
        x + 7.0,
        cy,
        style,
        Color::from_argb(0xE0, 0xB2, 0x6A, 0x00),
    );
}

/// Hairline between rows, inset from the leading edge like a grouped list.
pub fn separator(canvas: &Canvas, x0: f32, x1: f32, y: f32, theme: &Theme) {
    canvas.draw_line(
        Point::new(x0, y),
        Point::new(x1, y),
        &stroke(theme.fill_tertiary, 1.0),
    );
}

/// Dashed rectangle used by the displays canvas for the desktop bounds.
pub fn dashed_rect(canvas: &Canvas, rect: Rect, color: Color) {
    let mut paint = stroke(color, 1.0);
    paint.set_path_effect(PathEffect::dash(&[4.0, 4.0], 0.0));
    canvas.draw_rect(rect, &paint);
}

/// The button that clears a file setting, drawn on the corner of its preview
/// while the pointer is over the picture.
///
/// It sits *on* the thumbnail rather than in the row, so it cannot take its
/// colours from the theme: the pixels behind it are whatever the wallpaper
/// happens to be. A dark scrim with a white cross reads on both, which is
/// what every other control drawn over arbitrary content does.
pub fn preview_remove(canvas: &Canvas, rect: Rect, pressed: bool) {
    let (cx, cy) = (rect.center_x(), rect.center_y());
    let radius = rect.width() / 2.0;

    canvas.draw_circle(
        Point::new(cx, cy),
        radius,
        &fill(Color::from_argb(if pressed { 235 } else { 190 }, 0, 0, 0)),
    );
    canvas.draw_circle(
        Point::new(cx, cy),
        radius - 0.5,
        &stroke(Color::from_argb(60, 255, 255, 255), 1.0),
    );

    let mut cross = stroke(Color::WHITE, 1.6);
    cross.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    let arm = radius * 0.36;
    canvas.draw_line(
        Point::new(cx - arm, cy - arm),
        Point::new(cx + arm, cy + arm),
        &cross,
    );
    canvas.draw_line(
        Point::new(cx + arm, cy - arm),
        Point::new(cx - arm, cy + arm),
        &cross,
    );
}
