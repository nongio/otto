//! A form line: a line of the table that is being filled in, one or two
//! rows of text fields, choices, a key pill and buttons, laid out left to
//! right. A table adds one where a new line is being written, in place,
//! rather than on a dialog of its own.

// Rust guideline compliant 2026-02-21

use skia_safe::{Canvas, Color, Contains, Point, RRect, Rect};

use super::{draw_keys_pill, fill, keys_pill_width, text, KeysLook, INSET, PILL_H};
use crate::components::button::ButtonState;
use crate::components::dropdown::{self, field::DropdownInteraction};
use crate::components::push_button::{self, PushButton, Role};
use crate::components::segmented::{self, Segment, SegmentedInteraction};
use crate::components::text_input::{TextInput, TextInputStyle};
use crate::theme::Theme;
use crate::typography::{styles, TextStyle};

/// The height of one row of a form, and of its fields.
pub const FORM_ROW_H: f32 = 36.0;
pub const FIELD_H: f32 = 26.0;
/// Room above the first row and under the last.
const FORM_PAD: f32 = 6.0;
/// Between two items of a row.
const ITEM_GAP: f32 = 8.0;
/// A field's text, and the room either side of it.
const FIELD_TEXT: TextStyle = styles::BODY;
const FIELD_PAD: f32 = 8.0;
const FIELD_RADIUS: f32 = 6.0;
/// Room either side of a segment's label.
const SEGMENT_PAD: f32 = 12.0;
/// What a pop-up button needs besides its label: padding and the
/// indicator's gutter.
const MENU_CHROME_W: f32 = 40.0;
/// The least a field is squeezed to on a narrow line.
const MIN_FILL: f32 = 120.0;

/// How wide an item of a form row is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Width {
    /// As wide as it needs: its label, its keys, its segments.
    Fit,
    /// This many points.
    Fixed(f32),
    /// A share of what the row's other items leave.
    Fill,
}

/// One control of a form row. `id` is the caller's name for it, which a
/// press on it reports.
#[derive(Debug, Clone, PartialEq)]
pub enum FormItem {
    /// A text field showing `value`, or `placeholder` while it is empty.
    /// While it has the keyboard, the caller's live editor is drawn in its
    /// place (see [`super::Live`]).
    Field {
        id: &'static str,
        value: String,
        placeholder: String,
        width: Width,
    },
    /// A choice of a few segments, `selected` raised.
    Choice {
        id: &'static str,
        labels: Vec<String>,
        selected: Option<usize>,
        width: Width,
    },
    /// A pop-up button showing `label`, the choice made, or `placeholder`
    /// in secondary ink when there is none. A press on it reports its id,
    /// for the caller to open its menu under [`super::TableLayout::form_rect`].
    Menu {
        id: &'static str,
        label: Option<String>,
        placeholder: String,
        open: bool,
        width: Width,
    },
    /// A key combination in a pill, pressed to record it.
    Keys {
        id: &'static str,
        text: String,
        look: KeysLook,
    },
    /// A push button; the default one is drawn in the accent.
    Button {
        id: &'static str,
        label: String,
        default: bool,
        enabled: bool,
    },
}

impl FormItem {
    fn id(&self) -> &'static str {
        match self {
            Self::Field { id, .. }
            | Self::Choice { id, .. }
            | Self::Menu { id, .. }
            | Self::Keys { id, .. }
            | Self::Button { id, .. } => id,
        }
    }

    fn width(&self) -> Width {
        match self {
            Self::Field { width, .. } | Self::Choice { width, .. } | Self::Menu { width, .. } => {
                *width
            }
            Self::Keys { .. } | Self::Button { .. } => Width::Fit,
        }
    }

    /// The width it takes when it fits its content.
    fn fit(&self) -> f32 {
        match self {
            Self::Field { value, .. } => {
                FIELD_TEXT.font().measure_str(value, None).0 + FIELD_PAD * 2.0
            }
            Self::Choice { labels, .. } => choice_width(labels),
            Self::Menu {
                label, placeholder, ..
            } => {
                let text = label.as_deref().unwrap_or(placeholder);
                dropdown::field::LABEL_STYLE
                    .font()
                    .measure_str(text, None)
                    .0
                    + MENU_CHROME_W
            }
            Self::Keys { text, .. } => keys_pill_width(text),
            Self::Button { label, .. } => push_button::width(label),
        }
    }
}

/// A line being filled in: one row of items, or two.
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    pub rows: Vec<Vec<FormItem>>,
}

impl Form {
    /// The line's height.
    pub fn height(&self) -> f32 {
        FORM_ROW_H * self.rows.len() as f32 + FORM_PAD * 2.0
    }

    /// Each item's rect, row by row, inside the line at `line`.
    pub fn rects(&self, line: Rect) -> Vec<Vec<Rect>> {
        let left = line.left + INSET;
        let right = line.right - INSET;
        self.rows
            .iter()
            .enumerate()
            .map(|(row, items)| {
                let cy = line.top + FORM_PAD + FORM_ROW_H * row as f32 + FORM_ROW_H / 2.0;
                let gaps = ITEM_GAP * items.len().saturating_sub(1) as f32;
                let taken: f32 = items
                    .iter()
                    .map(|item| match item.width() {
                        Width::Fit => item.fit(),
                        Width::Fixed(w) => w,
                        Width::Fill => 0.0,
                    })
                    .sum();
                let fills = items.iter().filter(|i| i.width() == Width::Fill).count();
                // A narrow line takes the room a field needs from the choices
                // that fit their labels, whose labels then shorten.
                let free = right - left - gaps - taken;
                let wanted = MIN_FILL * fills as f32;
                let choices: f32 = items
                    .iter()
                    .filter(|i| i.width() == Width::Fit && matches!(i, FormItem::Choice { .. }))
                    .map(FormItem::fit)
                    .sum();
                let squeeze = if free < wanted && choices > 0.0 {
                    ((choices - (wanted - free)) / choices).clamp(0.4, 1.0)
                } else {
                    1.0
                };
                let free = free + choices * (1.0 - squeeze);
                let share = if fills == 0 {
                    0.0
                } else {
                    (free / fills as f32).max(40.0)
                };
                let mut x = left;
                items
                    .iter()
                    .map(|item| {
                        let w = match item.width() {
                            Width::Fit if matches!(item, FormItem::Choice { .. }) => {
                                item.fit() * squeeze
                            }
                            Width::Fit => item.fit(),
                            Width::Fixed(w) => w,
                            Width::Fill => share,
                        };
                        let h = match item {
                            FormItem::Choice { .. } => segmented::HEIGHT,
                            FormItem::Menu { .. } => dropdown::field::HEIGHT,
                            FormItem::Keys { .. } => PILL_H,
                            FormItem::Button { .. } => super::LINE_BUTTON_H,
                            FormItem::Field { .. } => FIELD_H,
                        };
                        let rect = Rect::from_xywh(x, cy - h / 2.0, w.min(right - x), h);
                        x += w + ITEM_GAP;
                        rect
                    })
                    .collect()
            })
            .collect()
    }

    /// The rect of the item named `id`.
    pub fn rect_of(&self, line: Rect, id: &str) -> Option<Rect> {
        self.rows
            .iter()
            .flatten()
            .zip(self.rects(line).into_iter().flatten())
            .find(|(item, _)| item.id() == id)
            .map(|(_, rect)| rect)
    }

    /// What a press at `point` lands on.
    pub(super) fn hit(&self, line: Rect, point: Point) -> Option<super::TableHit> {
        let rects = self.rects(line);
        for (item, rect) in self.rows.iter().flatten().zip(rects.iter().flatten()) {
            if !rect.contains(point) {
                continue;
            }
            return Some(match item {
                FormItem::Field { id, .. } => super::TableHit::Field {
                    id,
                    local_x: point.x - rect.left,
                },
                FormItem::Choice {
                    id, labels, width, ..
                } => super::TableHit::Choice {
                    id,
                    index: segmented::segment_at(
                        *rect,
                        choices_shown(labels, *width, rect.width()),
                        point.x,
                        point.y,
                    )?,
                },
                FormItem::Keys { id, .. } | FormItem::Menu { id, .. } => {
                    super::TableHit::FormButton(id)
                }
                FormItem::Button { id, enabled, .. } => {
                    if !*enabled {
                        return None;
                    }
                    super::TableHit::FormButton(id)
                }
            });
        }
        None
    }

    /// Paint the form in the line at `line`. `live` is the editor of the
    /// field that has the keyboard, by its id.
    pub(super) fn draw(
        &self,
        canvas: &Canvas,
        line: Rect,
        live: Option<(&'static str, &TextInput)>,
        theme: &Theme,
    ) {
        canvas.draw_rect(line, &fill(theme.accent.with_a(0x14)));
        let rects = self.rects(line);
        for (item, rect) in self.rows.iter().flatten().zip(rects.iter().flatten()) {
            match item {
                FormItem::Field {
                    id,
                    value,
                    placeholder,
                    ..
                } => match live.filter(|(editing, _)| editing == id) {
                    Some((_, input)) => {
                        canvas.save();
                        canvas.translate((rect.left, rect.top));
                        input.render_at(canvas, rect.width(), rect.height());
                        canvas.restore();
                    }
                    None => {
                        canvas.draw_rrect(
                            RRect::new_rect_xy(*rect, FIELD_RADIUS, FIELD_RADIUS),
                            &fill(field_ground(theme)),
                        );
                        let (shown, color) = if value.is_empty() {
                            (placeholder, theme.text_tertiary)
                        } else {
                            (value, theme.text_primary)
                        };
                        text(
                            canvas,
                            shown,
                            rect.left + FIELD_PAD,
                            rect.center_y(),
                            rect.width() - FIELD_PAD * 2.0,
                            FIELD_TEXT,
                            color,
                        );
                    }
                },
                FormItem::Choice {
                    labels,
                    selected,
                    width,
                    ..
                } => {
                    let shown = choices_shown(labels, *width, rect.width());
                    // A squeezed choice shortens its labels to their segments.
                    let room = rect.width() / shown as f32 - SEGMENT_PAD;
                    let font = segmented::LABEL_CHOSEN.font();
                    let fitted: Vec<String> = labels[..shown]
                        .iter()
                        .map(|l| crate::typography::ellipsize(&font, l, room))
                        .collect();
                    let segments: Vec<Segment<'_>> =
                        fitted.iter().map(|l| Segment::Text(l)).collect();
                    canvas.save();
                    canvas.clip_rect(*rect, None, true);
                    segmented::draw(
                        canvas,
                        *rect,
                        &segments,
                        selected.filter(|&i| i < shown),
                        SegmentedInteraction::Normal,
                        theme,
                    );
                    canvas.restore();
                }
                FormItem::Menu {
                    label,
                    placeholder,
                    open,
                    ..
                } => {
                    let interaction = if *open {
                        DropdownInteraction::Open
                    } else {
                        DropdownInteraction::Normal
                    };
                    match label {
                        Some(label) => {
                            dropdown::field::draw(canvas, *rect, label, interaction, theme)
                        }
                        // No choice yet: the field's frame with the
                        // placeholder in secondary ink over it.
                        None => {
                            dropdown::field::draw(canvas, *rect, "", interaction, theme);
                            text(
                                canvas,
                                placeholder,
                                rect.left + FIELD_PAD + 2.0,
                                rect.center_y(),
                                rect.width() - MENU_CHROME_W,
                                dropdown::field::LABEL_STYLE,
                                theme.text_secondary,
                            );
                        }
                    }
                }
                FormItem::Keys { text, look, .. } => {
                    draw_keys_pill(canvas, *rect, text, *look, ButtonState::Normal, theme);
                }
                FormItem::Button {
                    label,
                    default,
                    enabled,
                    ..
                } => {
                    let role = if *default {
                        Role::Default
                    } else {
                        Role::Normal
                    };
                    push_button::draw(
                        canvas,
                        *rect,
                        label,
                        PushButton::new(role).enabled(*enabled),
                        theme,
                    );
                }
            }
        }
    }
}

/// A resting field's ground.
fn field_ground(theme: &Theme) -> Color {
    theme.fill_secondary
}

/// How a form field's live editor is styled, so it reads as the field it
/// stands in for: size it to the field's rect ([`super::TableLayout::form_rect`]).
pub fn field_input_style(theme: &Theme) -> TextInputStyle {
    let mut style = TextInputStyle::with_theme(theme.clone());
    style.text_style = FIELD_TEXT;
    style.horizontal_padding = FIELD_PAD;
    style.corner_radius = FIELD_RADIUS;
    style.focus_ring_width = 0.0;
    style.background = field_ground(theme);
    style.text_color = theme.text_primary;
    style.placeholder_color = theme.text_tertiary;
    style.caret_color = theme.accent;
    style
}

/// The width equal segments need to fit the widest of `labels`.
fn choice_width(labels: &[String]) -> f32 {
    let widest = labels
        .iter()
        .map(|l| segmented::LABEL_CHOSEN.font().measure_str(l, None).0)
        .fold(0.0, f32::max);
    (widest + SEGMENT_PAD * 2.0) * labels.len() as f32
}

/// How many of a choice's leading `labels` fit `width`: the rest are left
/// out rather than run into each other. At least one is always shown. A
/// choice squeezed to make room for a field keeps every label, shortened.
fn choices_shown(labels: &[String], laid_out: Width, width: f32) -> usize {
    if laid_out == Width::Fit {
        return labels.len();
    }
    (1..=labels.len())
        .rev()
        .find(|&n| choice_width(&labels[..n]) <= width)
        .unwrap_or(labels.len().min(1))
}
