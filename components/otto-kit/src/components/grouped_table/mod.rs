//! Grouped table: a card with a list of groups on the left and the lines of
//! the selected group on the right, master and detail.
//!
//! From the top the card holds an optional line of introduction on a tinted
//! band and a search field spanning both sides. Under them, the groups are a
//! [`source_list`](crate::components::source_list) at the sidebar's size,
//! each with an icon the caller paints, one of them selected. Beside it the
//! selected group's lines stack in striped rows: text at the leading edge, a
//! trailing column such as a key combination, drawn as a quiet pill that is
//! itself the control, against the row's far end, and an optional small icon
//! button after it.
//! A notice line spans the rows under the line it asks about. The lines
//! scroll on their own, inside a fixed height. A footer holds add and remove
//! buttons and one text button.
//!
//! Split the same way as [`selection_list`](crate::components::selection_list):
//! [`Table`] is what the card shows, [`TableLayout`] the geometry drawing and
//! hit-testing share, and [`draw`] does the painting. It keeps no state: the
//! caller decides which group is selected, what the search holds, how far
//! the lines are scrolled and which line is selected, builds a [`Table`]
//! from that, and acts on the [`TableHit`] a press lands on.

// Rust guideline compliant 2026-02-21

mod form;

pub use form::{field_input_style, Form, FormItem, Width, FIELD_H, FORM_ROW_H};

use skia_safe::{Canvas, ClipOp, Color, Contains, Paint, PaintStyle, Point, RRect, Rect};

use crate::common::Renderable;
use crate::components::button::{
    variant_colors, with_alpha_scaled, Button, ButtonState, ButtonVariant,
};
use crate::components::label::Label;
use crate::components::push_button::{self, PushButton, Role};
use crate::components::source_list::SourceListSize;
use crate::components::source_list::{self, GlyphSlot, SourceListItem, SourceListLayout};
use crate::components::text_input::{TextInput, TextInputStyle};
use crate::theme::Theme;
use crate::typography::{styles, TextStyle};

/// The band at the top holding the table's introduction.
pub const INTRO_H: f32 = 40.0;
/// The band that holds the search field.
pub const SEARCH_BAND_H: f32 = 46.0;
/// The search field's height inside its band.
pub const SEARCH_H: f32 = 28.0;
/// An ordinary line.
pub const ROW_H: f32 = 36.0;
/// A line whose text has a second line under it.
pub const TWO_LINE_ROW_H: f32 = 46.0;
/// A notice under a line: its text on one line, its buttons under it.
pub const NOTICE_H: f32 = 70.0;
/// Where a notice's text sits, from the notice's top.
const NOTICE_TEXT_Y: f32 = 18.0;
/// How many lines the detail side shows before it scrolls.
pub const VISIBLE_ROWS: f32 = 8.0;
/// The footer, the same height as a selection list's.
pub const FOOTER_H: f32 = crate::components::selection_list::FOOTER_HEIGHT;
/// The list of groups, at the width of a narrow sidebar.
pub const MASTER_W: f32 = 240.0;
/// The groups are drawn at the size the Settings sidebar uses.
const MASTER_SIZE: SourceListSize = SourceListSize::Large;
/// Room above and below the list of groups.
const MASTER_PAD: f32 = 8.0;
/// The card's corners, as a grouped list's.
const CARD_RADIUS: f32 = crate::components::list::CORNER_RADIUS;
/// Inset of the content from the card's edges.
pub(crate) const INSET: f32 = 14.0;
/// Gap between two columns.
const COLUMN_GAP: f32 = 12.0;
/// A button in a line or a notice: shorter than a dialog's, so it sits in
/// its line rather than filling it.
pub(crate) const LINE_BUTTON_H: f32 = 24.0;
/// A key combination's pill.
pub(crate) const PILL_H: f32 = 24.0;
/// Room either side of a pill's text, and the narrowest a pill is.
const PILL_PAD: f32 = 10.0;
const PILL_MIN_W: f32 = 52.0;
/// A small icon button, square, and the glyph in it.
const ICON_BUTTON: f32 = 24.0;
const ICON_GLYPH: f32 = 15.0;
const FOOTER_BUTTON_W: f32 = 30.0;
const FOOTER_BUTTON_H: f32 = 26.0;
/// Gap between the − button and the footer's text button.
const ACTION_GAP: f32 = 8.0;
/// Length of the strokes of the + and − glyphs.
const GLYPH: f32 = 11.0;
/// The search field's magnifier, and the room it and the clear button take.
const SEARCH_GLYPH: f32 = 14.0;
const SEARCH_GLYPH_W: f32 = 28.0;
const SEARCH_CLEAR_W: f32 = 26.0;

/// The search field, the introduction and the empty message.
const TEXT: TextStyle = styles::BODY;
/// The text of a line's cells: the size of a settings row's label, a weight
/// up so it holds on the striped ground.
const CELL: TextStyle = styles::BODY_MEDIUM;
/// A combination of keys, the same as the text beside it.
const KEYS: TextStyle = styles::BODY_MEDIUM;
/// The second line of a two-line cell, a step smaller and quieter.
const DETAIL: TextStyle = styles::SUBHEADLINE;

/// A column of the detail side.
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    /// The column's width. Ignored for the first, which takes the rest.
    pub width: f32,
    /// Whether text in the column ends at its trailing edge rather than
    /// starting at its leading one.
    pub trailing: bool,
}

impl Column {
    /// A column `width` wide, its text from the leading edge.
    pub fn new(width: f32) -> Self {
        Self {
            width,
            trailing: false,
        }
    }

    /// The column with its text against its trailing edge.
    #[must_use]
    pub fn trailing(mut self) -> Self {
        self.trailing = true;
        self
    }
}

/// How a key combination's pill is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeysLook {
    /// A combination is set.
    Set,
    /// None is: the text is quieter.
    Unset,
    /// Waiting for one to be pressed: drawn in the accent.
    Listening,
}

/// What one cell of a line shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Empty,
    /// Plain text in primary ink.
    Text(String),
    /// Quieter text, such as a value that is not set.
    Secondary(String),
    /// A title with a quieter line under it, such as the command a line
    /// runs; the line is drawn taller.
    Titled {
        title: String,
        detail: String,
    },
    /// A key combination, as [`crate::key_combo::glyphs`] writes it, in a
    /// pill that is pressed to change it: a press on it is a
    /// [`TableHit::Button`].
    Keys {
        text: String,
        look: KeysLook,
    },
    /// A small borderless button showing the Solar glyph `glyph`, with
    /// `fallback` drawn as text where the set doesn't have it.
    Icon {
        glyph: &'static str,
        fallback: &'static str,
    },
    /// A push button with this label, at the cell's trailing edge.
    Button(String),
}

/// One line of the selected group, in the order it is drawn.
#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    /// An ordinary line, one cell per column. `hovered` is the column whose
    /// control the pointer is on, drawn with the hover tint.
    Row {
        cells: Vec<Cell>,
        selected: bool,
        hovered: Option<usize>,
    },
    /// A question about the line above it, with buttons to answer it. The
    /// button at `default` is drawn in the accent.
    Notice {
        text: String,
        buttons: Vec<String>,
        default: Option<usize>,
    },
    /// A line being filled in, in place.
    Form(Form),
}

/// One entry of the list of groups.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub title: String,
}

/// The search field at the top of the card.
#[derive(Debug, Clone, PartialEq)]
pub struct Search {
    pub placeholder: String,
    /// What it holds, drawn while the field does not have the keyboard.
    pub value: String,
}

/// The footer under the card's two sides.
#[derive(Debug, Clone, PartialEq)]
pub struct Footer {
    pub can_add: bool,
    pub can_remove: bool,
    /// A text button right after + and −, acting on the selected line, such
    /// as "Edit…", and whether it does anything now.
    pub edit: Option<String>,
    pub can_edit: bool,
    /// A text button after + and −, such as "Restore Defaults".
    pub action: Option<String>,
    /// The default button at the footer's trailing end, such as "Done", for
    /// a table that fills a sheet and ends it.
    pub done: Option<String>,
}

/// Everything the card shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    /// A line at the top of the card saying how the table is used.
    pub intro: Option<String>,
    pub search: Option<Search>,
    pub groups: Vec<Group>,
    /// The group whose lines the detail side shows.
    pub selected_group: Option<usize>,
    pub columns: Vec<Column>,
    /// The selected group's lines.
    pub lines: Vec<Line>,
    /// How far the lines are scrolled, in points; see
    /// [`TableLayout::max_offset`].
    pub offset: f32,
    /// Shown on the detail side when there are no lines.
    pub empty: String,
    pub footer: Option<Footer>,
}

/// What a press on the table landed on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TableHit {
    /// The search field, this far into the part text is typed in.
    Search { local_x: f32 },
    /// The button that empties the search field.
    ClearSearch,
    /// The group at this index in the list of groups.
    Group(usize),
    /// The line at `line`, anywhere but a button in it: in `column`, where
    /// the press is inside one.
    Row { line: usize, column: Option<usize> },
    /// The button in this line's cell.
    Button { line: usize, column: usize },
    /// One of a notice's buttons.
    NoticeButton { line: usize, button: usize },
    /// The footer's add (+) button.
    Add,
    /// The footer's remove (−) button, while it does something.
    Remove,
    /// The footer's edit button, while it does something.
    Edit,
    /// The footer's text button.
    Action,
    /// The footer's default button.
    Done,
    /// A form's text field, and how far into its box.
    Field { id: &'static str, local_x: f32 },
    /// A segment of a form's choice.
    Choice { id: &'static str, index: usize },
    /// A form's button or key pill.
    FormButton(&'static str),
}

/// The live editors the table draws in place of its fields' resting text.
#[derive(Clone, Copy, Default)]
pub struct Live<'a> {
    /// The search field's, sized to [`TableLayout::search_input`] and
    /// styled with [`search_input_style`].
    pub search: Option<&'a TextInput>,
    /// A form field's, by its id, sized to [`TableLayout::form_rect`] and
    /// styled with [`field_input_style`].
    pub field: Option<(&'static str, &'a TextInput)>,
}

/// What the table shows besides its content.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TableState {
    /// The button held down by the pointer, drawn pressed.
    pub pressed: Option<TableHit>,
}

/// Geometry of the table, computed once and shared by [`draw`] and
/// hit-testing.
#[derive(Debug, Clone)]
pub struct TableLayout {
    /// The whole card.
    pub card: Rect,
    /// The introduction's band, where the table has one.
    pub intro: Option<Rect>,
    /// The search field's box, where the table has one.
    pub search: Option<Rect>,
    /// The part of the search field text is typed into: what a live
    /// [`TextInput`] is sized to.
    pub search_input: Option<Rect>,
    /// The list of groups.
    pub master: Rect,
    pub groups: SourceListLayout,
    /// The window the lines scroll in.
    pub detail: Rect,
    /// One rect per line, scrolled by [`Table::offset`]; only the part inside
    /// [`Self::detail`] is shown.
    pub lines: Vec<Rect>,
    /// Where columns start and end across a line, leading to trailing.
    pub columns: Vec<(f32, f32)>,
    /// How far the lines can scroll.
    pub max_offset: f32,
    pub footer: Option<Rect>,
    pub add: Rect,
    pub remove: Rect,
    pub edit: Rect,
    pub action: Rect,
    pub done: Rect,
}

fn line_height(line: &Line) -> f32 {
    match line {
        Line::Row { cells, .. } if cells.iter().any(|c| matches!(c, Cell::Titled { .. })) => {
            TWO_LINE_ROW_H
        }
        Line::Row { .. } => ROW_H,
        Line::Notice { .. } => NOTICE_H,
        Line::Form(form) => form.height(),
    }
}

/// How long the lines are, end to end: what a scroll pane holding them
/// scrolls over.
pub fn content_length(table: &Table) -> f32 {
    table.lines.iter().map(line_height).sum()
}

fn group_items(table: &Table) -> Vec<SourceListItem> {
    table
        .groups
        .iter()
        .map(|g| SourceListItem::new(g.title.clone()))
        .collect()
}

/// The height the list of groups needs.
fn groups_h(table: &Table) -> f32 {
    let m = MASTER_SIZE.metrics();
    table.groups.len() as f32 * (m.item_height + m.item_gap) + MASTER_PAD * 2.0
}

/// The height of the two sides: enough for every group, and for
/// [`VISIBLE_ROWS`] lines.
fn body_h(table: &Table) -> f32 {
    groups_h(table).max(ROW_H * VISIBLE_ROWS)
}

impl TableLayout {
    /// The height a card needs for `table`. It does not depend on the lines,
    /// which scroll inside it.
    pub fn height_for(table: &Table) -> f32 {
        let intro = if table.intro.is_some() { INTRO_H } else { 0.0 };
        let search = if table.search.is_some() {
            SEARCH_BAND_H
        } else {
            0.0
        };
        let footer = if table.footer.is_some() {
            FOOTER_H
        } else {
            0.0
        };
        intro + search + body_h(table) + footer
    }

    /// Lay `table` out in a card at `left`, `top`, `width` wide and as tall
    /// as [`Self::height_for`] says.
    pub fn compute(table: &Table, left: f32, top: f32, width: f32) -> Self {
        Self::compute_body(table, left, top, width, body_h(table))
    }

    /// Lay `table` out to fill `rect`: the two sides take the height the
    /// intro, search and footer leave, so the lines scroll only past what
    /// fits. Never shorter than its groups need.
    pub fn fill(table: &Table, rect: Rect) -> Self {
        let fixed = Self::height_for(table) - body_h(table);
        // A window too short for every group clips the list rather than
        // run the table past its sheet.
        let body = (rect.height() - fixed).max(ROW_H);
        Self::compute_body(table, rect.left, rect.top, rect.width(), body)
    }

    fn compute_body(table: &Table, left: f32, top: f32, width: f32, body: f32) -> Self {
        let fixed = Self::height_for(table) - body_h(table);
        let card = Rect::from_xywh(left, top, width, fixed + body);
        let mut y = top;

        let intro = table.intro.as_ref().map(|_| {
            let band = Rect::from_xywh(card.left, y, card.width(), INTRO_H);
            y += INTRO_H;
            band
        });

        let (search, search_input) = if table.search.is_some() {
            let field = Rect::from_xywh(
                card.left + INSET - 4.0,
                y + (SEARCH_BAND_H - SEARCH_H) / 2.0,
                card.width() - (INSET - 4.0) * 2.0,
                SEARCH_H,
            );
            y += SEARCH_BAND_H;
            let input = Rect::from_ltrb(
                field.left + SEARCH_GLYPH_W,
                field.top,
                field.right - SEARCH_CLEAR_W,
                field.bottom,
            );
            (Some(field), Some(input))
        } else {
            (None, None)
        };

        let master = Rect::from_xywh(card.left, y, MASTER_W.min(card.width() / 2.0), body);
        let groups = SourceListLayout::for_items(
            MASTER_SIZE,
            &group_items(table),
            master.left,
            master.top + MASTER_PAD,
            master.width(),
        );
        let detail = Rect::from_ltrb(master.right, y, card.right, y + body);

        let content: f32 = table.lines.iter().map(line_height).sum();
        let max_offset = (content - detail.height()).max(0.0);
        let mut line_top = detail.top - table.offset.clamp(0.0, max_offset);
        let mut lines = Vec::with_capacity(table.lines.len());
        for line in &table.lines {
            let h = line_height(line);
            lines.push(Rect::from_xywh(detail.left, line_top, detail.width(), h));
            line_top += h;
        }
        y += body;

        let columns = column_spans(&table.columns, detail);

        let footer = table
            .footer
            .as_ref()
            .map(|_| Rect::from_xywh(card.left, y, card.width(), FOOTER_H));
        let done = match (
            footer,
            table.footer.as_ref().and_then(|f| f.done.as_deref()),
        ) {
            (Some(footer), Some(label)) => {
                let w = push_button::width(label);
                Rect::from_xywh(
                    footer.right - INSET - w,
                    footer.center_y() - LINE_BUTTON_H / 2.0,
                    w,
                    LINE_BUTTON_H,
                )
            }
            _ => Rect::new_empty(),
        };
        let (add, remove, edit, action) = match (footer, table.footer.as_ref()) {
            (Some(footer), Some(spec)) => {
                let button = |i: f32| {
                    Rect::from_xywh(
                        footer.left + 6.0 + i * (FOOTER_BUTTON_W + 2.0),
                        footer.center_y() - FOOTER_BUTTON_H / 2.0,
                        FOOTER_BUTTON_W,
                        FOOTER_BUTTON_H,
                    )
                };
                // The text buttons follow − in a row, each after a gap.
                let mut x = button(2.0).left + ACTION_GAP;
                let mut text_button = |label: Option<&str>| {
                    label.map_or(Rect::new_empty(), |label| {
                        let w = push_button::width(label);
                        let rect = Rect::from_xywh(
                            x,
                            footer.center_y() - LINE_BUTTON_H / 2.0,
                            w,
                            LINE_BUTTON_H,
                        );
                        x += w + ACTION_GAP;
                        rect
                    })
                };
                let edit = text_button(spec.edit.as_deref());
                let action = text_button(spec.action.as_deref());
                (button(0.0), button(1.0), edit, action)
            }
            _ => (
                Rect::new_empty(),
                Rect::new_empty(),
                Rect::new_empty(),
                Rect::new_empty(),
            ),
        };

        Self {
            card,
            intro,
            search,
            search_input,
            master,
            groups,
            detail,
            lines,
            columns,
            max_offset,
            footer,
            add,
            remove,
            edit,
            action,
            done,
        }
    }

    /// The rect of the form item `id`, wherever a form has it.
    pub fn form_rect(&self, table: &Table, id: &str) -> Option<Rect> {
        table
            .lines
            .iter()
            .zip(&self.lines)
            .find_map(|(line, rect)| match line {
                Line::Form(form) => form.rect_of(*rect, id),
                _ => None,
            })
    }

    /// The rect of `column` across the line at `line`.
    pub fn cell_rect(&self, line: usize, column: usize) -> Option<Rect> {
        let rect = self.lines.get(line)?;
        let (left, right) = *self.columns.get(column)?;
        Some(Rect::from_ltrb(left, rect.top, right, rect.bottom))
    }

    /// What is under `(px, py)`, if anything that responds to a press.
    pub fn hit(&self, table: &Table, px: f32, py: f32) -> Option<TableHit> {
        let point = Point::new(px, py);
        if !self.card.contains(point) {
            return None;
        }
        if let (Some(field), Some(input), Some(search)) =
            (self.search, self.search_input, table.search.as_ref())
        {
            if field.contains(point) {
                let clear = Rect::from_ltrb(input.right, field.top, field.right, field.bottom);
                if !search.value.is_empty() && clear.contains(point) {
                    return Some(TableHit::ClearSearch);
                }
                return Some(TableHit::Search {
                    local_x: (px - input.left).max(0.0),
                });
            }
        }
        if let (Some(footer), Some(spec)) = (self.footer, table.footer.as_ref()) {
            if footer.contains(point) {
                return if spec.can_add && self.add.contains(point) {
                    Some(TableHit::Add)
                } else if spec.can_remove && self.remove.contains(point) {
                    Some(TableHit::Remove)
                } else if spec.can_edit && self.edit.contains(point) {
                    Some(TableHit::Edit)
                } else if self.action.contains(point) {
                    Some(TableHit::Action)
                } else if self.done.contains(point) {
                    Some(TableHit::Done)
                } else {
                    None
                };
            }
        }
        if self.master.contains(point) {
            return self.groups.item_at(px, py).map(TableHit::Group);
        }
        if !self.detail.contains(point) {
            return None;
        }
        let index = self.lines.iter().position(|rect| rect.contains(point))?;
        match &table.lines[index] {
            Line::Row { cells, .. } => {
                for (column, cell) in cells.iter().enumerate() {
                    let Some(rect) = self.cell_rect(index, column) else {
                        continue;
                    };
                    let trailing = table.columns.get(column).is_some_and(|c| c.trailing);
                    if control_rect(cell, rect, trailing).is_some_and(|r| r.contains(point)) {
                        return Some(TableHit::Button {
                            line: index,
                            column,
                        });
                    }
                }
                let column = self
                    .columns
                    .iter()
                    .position(|(start, end)| px >= *start && px < *end);
                Some(TableHit::Row {
                    line: index,
                    column,
                })
            }
            Line::Notice { buttons, .. } => notice_buttons(self.lines[index], buttons)
                .iter()
                .position(|rect| rect.contains(point))
                .map(|button| TableHit::NoticeButton {
                    line: index,
                    button,
                }),
            Line::Form(form) => form.hit(self.lines[index], point),
        }
    }
}

/// Where each column starts and ends across `detail`. Trailing columns take
/// their widths from the right; the first takes what is left.
fn column_spans(columns: &[Column], detail: Rect) -> Vec<(f32, f32)> {
    let mut spans = Vec::with_capacity(columns.len());
    let mut right = detail.right - INSET;
    for column in columns.iter().skip(1).rev() {
        spans.push((right - column.width, right));
        right -= column.width + COLUMN_GAP;
    }
    spans.push((detail.left + INSET, right));
    spans.reverse();
    spans
}

/// The control a cell draws, where it draws one: a pill as wide as its keys,
/// an icon button or a push button, at the cell's trailing edge or, for a
/// pill in a leading column, its leading one.
fn control_rect(cell: &Cell, rect: Rect, trailing: bool) -> Option<Rect> {
    match cell {
        Cell::Keys { text, .. } => {
            let w = keys_pill_width(text).min(rect.width());
            let left = if trailing { rect.right - w } else { rect.left };
            Some(Rect::from_xywh(
                left,
                rect.center_y() - PILL_H / 2.0,
                w,
                PILL_H,
            ))
        }
        Cell::Icon { .. } => Some(Rect::from_xywh(
            rect.right - ICON_BUTTON,
            rect.center_y() - ICON_BUTTON / 2.0,
            ICON_BUTTON,
            ICON_BUTTON,
        )),
        Cell::Button(label) => Some(button_rect(rect, label)),
        _ => None,
    }
}

/// How wide a key pill holding `text` is.
pub(crate) fn keys_pill_width(text: &str) -> f32 {
    (KEYS.font().measure_str(text, None).0 + PILL_PAD * 2.0).max(PILL_MIN_W)
}

/// A key combination in its pill: the kit's own button grounds, the quiet
/// grey one or the accent while it listens.
pub(crate) fn draw_keys_pill(
    canvas: &Canvas,
    pill: Rect,
    text: &str,
    look: KeysLook,
    state: ButtonState,
    theme: &Theme,
) {
    let variant = match look {
        KeysLook::Listening => ButtonVariant::Primary,
        KeysLook::Set | KeysLook::Unset => ButtonVariant::Secondary,
    };
    let (ground, mut ink, _) = variant_colors(variant, state, theme);
    if look == KeysLook::Unset {
        ink = theme.text_secondary;
    }
    Button::new(crate::typography::ellipsize(
        &KEYS.font(),
        text,
        pill.width() - PILL_PAD * 2.0,
    ))
    .at(pill.left, pill.top)
    .with_size(pill.width(), pill.height())
    .with_corner_radius(pill.height() / 2.0)
    .with_padding(PILL_PAD, 0.0)
    .with_text_style(KEYS)
    .with_background(ground)
    .with_text_color(ink)
    .render(canvas);
}

/// A line's button in its cell: as wide as its label needs, at the cell's
/// trailing edge.
fn button_rect(cell: Rect, label: &str) -> Rect {
    let w = push_button::width(label).min(cell.width());
    Rect::from_xywh(
        cell.right - w,
        cell.center_y() - LINE_BUTTON_H / 2.0,
        w,
        LINE_BUTTON_H,
    )
}

/// A notice's buttons, from the trailing edge in, along its foot.
fn notice_buttons(line: Rect, labels: &[String]) -> Vec<Rect> {
    let mut right = line.right - INSET;
    let cy = line.bottom - 8.0 - LINE_BUTTON_H / 2.0;
    let mut rects: Vec<Rect> = labels
        .iter()
        .rev()
        .map(|label| {
            let w = push_button::width(label);
            let rect = Rect::from_xywh(right - w, cy - LINE_BUTTON_H / 2.0, w, LINE_BUTTON_H);
            right -= w + 8.0;
            rect
        })
        .collect();
    rects.reverse();
    rects
}

/// How the search field's live editor is styled: no box of its own, since
/// the table draws the field around it.
pub fn search_input_style(theme: &Theme) -> TextInputStyle {
    let mut style = TextInputStyle::with_theme(theme.clone());
    style.text_style = TEXT;
    style.horizontal_padding = 2.0;
    style.corner_radius = 0.0;
    style.focus_ring_width = 0.0;
    style.background = Color::TRANSPARENT;
    style.text_color = theme.text_primary;
    style.placeholder_color = theme.text_tertiary;
    style.caret_color = theme.accent;
    style
}

pub(crate) fn fill(color: Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    paint
}

fn stroke(color: Color, width: f32) -> Paint {
    let mut paint = fill(color);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(width);
    paint.set_stroke_cap(skia_safe::paint::Cap::Round);
    paint
}

/// `text` from `x`, centred on `cy`, cut with an ellipsis at `room`.
pub(crate) fn text(
    canvas: &Canvas,
    text: &str,
    x: f32,
    cy: f32,
    room: f32,
    style: TextStyle,
    color: Color,
) {
    if room <= 0.0 {
        return;
    }
    let shown = crate::typography::ellipsize(&style.font(), text, room);
    Label::new(shown)
        .with_style(style)
        .with_color(color)
        .centered_on(x, cy)
        .render(canvas);
}

/// The header and footer bars: a step darker than the card under them.
fn bar(theme: &Theme) -> Color {
    with_alpha_scaled(theme.fill_primary, 0.6)
}

/// `theme` for what is drawn on a selected row: white text on the accent.
fn on_accent(theme: &Theme) -> Theme {
    Theme {
        text_primary: Color::WHITE,
        text_secondary: Color::WHITE.with_a(0xC0),
        ..theme.clone()
    }
}

/// The table's outline and dividers: the text colour, faint, so they hold
/// against any ground the card is drawn on.
fn rule(theme: &Theme) -> Color {
    with_alpha_scaled(theme.text_primary, 0.14)
}

fn hairline(canvas: &Canvas, left: f32, right: f32, y: f32, theme: &Theme) {
    canvas.draw_line((left, y + 0.5), (right, y + 0.5), &stroke(rule(theme), 1.0));
}

/// The search field's magnifier, drawn in strokes where the glyph set is
/// not installed.
fn magnifier(canvas: &Canvas, center: Point, color: Color) {
    if crate::icons::draw_solar_glyph(
        canvas,
        "otto-pane-search-symbolic",
        center,
        SEARCH_GLYPH,
        color,
        crate::icons::LINEAR_STROKE_WIDTH,
    ) {
        return;
    }
    let paint = stroke(color, 1.5);
    canvas.draw_circle((center.x - 1.0, center.y - 1.0), 4.5, &paint);
    canvas.draw_line(
        (center.x + 2.4, center.y + 2.4),
        (center.x + 5.5, center.y + 5.5),
        &paint,
    );
}

fn footer_button(
    canvas: &Canvas,
    rect: Rect,
    enabled: bool,
    pressed: bool,
    plus: bool,
    theme: &Theme,
) {
    if pressed && enabled {
        canvas.draw_rrect(
            RRect::new_rect_xy(rect, 6.0, 6.0),
            &fill(theme.fill_tertiary),
        );
    }
    let color = if enabled {
        theme.text_primary
    } else {
        theme.text_tertiary
    };
    let paint = stroke(color, 1.6);
    let (cx, cy) = (rect.center_x(), rect.center_y());
    canvas.draw_line((cx - GLYPH / 2.0, cy), (cx + GLYPH / 2.0, cy), &paint);
    if plus {
        canvas.draw_line((cx, cy - GLYPH / 2.0), (cx, cy + GLYPH / 2.0), &paint);
    }
}

fn draw_search(
    canvas: &Canvas,
    field: Rect,
    input: Rect,
    search: &Search,
    live: Option<&TextInput>,
    theme: &Theme,
) {
    let rrect = RRect::new_rect_xy(field, 7.0, 7.0);
    if live.is_some() {
        crate::focus::draw_focus_ring(canvas, field, 7.0);
    }
    canvas.draw_rrect(rrect, &fill(theme.fill_quaternary));
    canvas.draw_rrect(rrect, &stroke(theme.fill_tertiary, 1.0));

    let value = live.map_or(search.value.as_str(), TextInput::value);
    magnifier(
        canvas,
        Point::new(field.left + SEARCH_GLYPH_W / 2.0 + 1.0, field.center_y()),
        if value.is_empty() {
            theme.text_secondary
        } else {
            theme.accent
        },
    );

    match live {
        Some(input_field) => {
            canvas.save();
            canvas.translate((input.left, input.top));
            input_field.render_at(canvas, input.width(), input.height());
            canvas.restore();
        }
        None if value.is_empty() => text(
            canvas,
            &search.placeholder,
            input.left + 2.0,
            input.center_y(),
            input.width() - 4.0,
            TEXT,
            theme.text_tertiary,
        ),
        None => text(
            canvas,
            value,
            input.left + 2.0,
            input.center_y(),
            input.width() - 4.0,
            TEXT,
            theme.text_primary,
        ),
    }

    if !value.is_empty() {
        let centre = Point::new(input.right + SEARCH_CLEAR_W / 2.0 - 2.0, field.center_y());
        canvas.draw_circle(centre, 7.0, &fill(theme.text_tertiary));
        let cross = stroke(theme.fill_quaternary.with_a(0xFF), 1.5);
        let arm = 2.75;
        canvas.draw_line(
            (centre.x - arm, centre.y - arm),
            (centre.x + arm, centre.y + arm),
            &cross,
        );
        canvas.draw_line(
            (centre.x - arm, centre.y + arm),
            (centre.x + arm, centre.y - arm),
            &cross,
        );
    }
}

/// How wide a cell's text is drawn, for one that is text.
fn text_width(cell: &Cell) -> Option<f32> {
    let (value, style) = match cell {
        Cell::Text(value) | Cell::Secondary(value) => (value, CELL),
        Cell::Titled { title, detail } => {
            let w = |text: &str, style: TextStyle| style.font().measure_str(text, None).0;
            return Some(w(title, CELL).max(w(detail, DETAIL)));
        }
        Cell::Keys { text, .. } => {
            return Some((KEYS.font().measure_str(text, None).0 + PILL_PAD * 2.0).max(PILL_MIN_W))
        }
        _ => return None,
    };
    Some(style.font().measure_str(value, None).0)
}

/// `value` in `rect`, from its leading edge or, for a trailing column, up to
/// its trailing edge.
fn cell_text(
    canvas: &Canvas,
    value: &str,
    rect: Rect,
    trailing: bool,
    style: TextStyle,
    color: Color,
) {
    let x = if trailing {
        let w = style.font().measure_str(value, None).0.min(rect.width());
        rect.right - w
    } else {
        rect.left
    };
    text(
        canvas,
        value,
        x,
        rect.center_y(),
        rect.right - x,
        style,
        color,
    );
}

fn draw_cell(
    canvas: &Canvas,
    cell: &Cell,
    rect: Rect,
    state: ButtonState,
    trailing: bool,
    theme: &Theme,
) {
    match cell {
        Cell::Empty => {}
        Cell::Text(value) => cell_text(canvas, value, rect, trailing, CELL, theme.text_primary),
        Cell::Secondary(value) => {
            cell_text(canvas, value, rect, trailing, CELL, theme.text_secondary);
        }
        Cell::Titled { title, detail } => {
            cell_text(
                canvas,
                title,
                rect.with_offset((0.0, -8.0)),
                trailing,
                CELL,
                theme.text_primary,
            );
            cell_text(
                canvas,
                detail,
                rect.with_offset((0.0, 9.0)),
                trailing,
                DETAIL,
                theme.text_secondary,
            );
        }
        Cell::Keys { text, look } => {
            if let Some(pill) = control_rect(cell, rect, trailing) {
                draw_keys_pill(canvas, pill, text, *look, state, theme);
            }
        }
        Cell::Icon { glyph, fallback } => {
            let Some(square) = control_rect(cell, rect, trailing) else {
                return;
            };
            let (ground, ink, _) = variant_colors(ButtonVariant::Ghost, state, theme);
            canvas.draw_rrect(
                RRect::new_rect_xy(square, ICON_BUTTON / 2.0, ICON_BUTTON / 2.0),
                &fill(ground),
            );
            let center = Point::new(square.center_x(), square.center_y());
            let stroke_width = crate::icons::LINEAR_STROKE_WIDTH;
            if !crate::icons::draw_solar_glyph(canvas, glyph, center, ICON_GLYPH, ink, stroke_width)
            {
                Label::new(*fallback)
                    .with_style(CELL)
                    .with_color(ink)
                    .centered_at(center.x, center.y)
                    .render(canvas);
            }
        }
        Cell::Button(label) => push_button::draw(
            canvas,
            button_rect(rect, label),
            label,
            PushButton::new(Role::Normal).pressed(state == ButtonState::Pressed),
            theme,
        ),
    }
}

/// The selected group's lines, clipped to `clip`.
fn draw_lines(
    canvas: &Canvas,
    layout: &TableLayout,
    table: &Table,
    state: &TableState,
    theme: &Theme,
    live: Live<'_>,
    clip: Rect,
) {
    let detail = layout.detail;
    canvas.save();
    canvas.clip_rect(clip, ClipOp::Intersect, true);

    if table.lines.is_empty() {
        let w = TEXT.font().measure_str(&table.empty, None).0;
        text(
            canvas,
            &table.empty,
            detail.center_x() - w / 2.0,
            detail.top + ROW_H,
            detail.width() - INSET * 2.0,
            TEXT,
            theme.text_secondary,
        );
    }

    // Every other row on a tinted ground; the selected one on the accent.
    let on_accent = on_accent(theme);
    let mut stripe = 0usize;
    for (index, (line, rect)) in table.lines.iter().zip(&layout.lines).enumerate() {
        if rect.bottom < clip.top || rect.top > clip.bottom {
            if matches!(line, Line::Row { .. }) {
                stripe += 1;
            }
            continue;
        }
        match line {
            Line::Row {
                cells,
                selected,
                hovered,
            } => {
                if *selected {
                    canvas.draw_rect(*rect, &fill(theme.accent));
                } else if stripe % 2 == 1 {
                    canvas.draw_rect(*rect, &fill(theme.fill_tertiary));
                }
                stripe += 1;
                for (column, cell) in cells.iter().enumerate() {
                    let Some(mut cell_rect) = layout.cell_rect(index, column) else {
                        continue;
                    };
                    let held = state.pressed
                        == Some(TableHit::Button {
                            line: index,
                            column,
                        });
                    let control = if held {
                        ButtonState::Pressed
                    } else if *hovered == Some(column) {
                        ButtonState::Hovered
                    } else {
                        ButtonState::Normal
                    };
                    let trailing = table.columns.get(column).is_some_and(|c| c.trailing);
                    // Leading text may run on to where the trailing text or
                    // pill after it starts, so a long label is cut only when
                    // the two would meet.
                    if !trailing {
                        let next = column + 1;
                        let next_trailing = table.columns.get(next).is_some_and(|c| c.trailing);
                        if let (true, Some(width), Some(next_rect)) = (
                            next_trailing,
                            cells.get(next).and_then(text_width),
                            layout.cell_rect(index, next),
                        ) {
                            cell_rect.right =
                                next_rect.right - width.min(next_rect.width()) - COLUMN_GAP;
                        }
                    }
                    let theme = if *selected { &on_accent } else { theme };
                    draw_cell(canvas, cell, cell_rect, control, trailing, theme);
                }
            }
            Line::Notice {
                text: message,
                buttons,
                default,
            } => {
                canvas.draw_rect(*rect, &fill(theme.accent_orange.with_a(0x1C)));
                let rects = notice_buttons(*rect, buttons);
                // The whole width for the question, the answers under it.
                let x = rect.left + INSET;
                text(
                    canvas,
                    message,
                    x,
                    rect.top + NOTICE_TEXT_Y,
                    rect.right - INSET - x,
                    styles::SUBHEADLINE,
                    theme.text_primary,
                );
                for (button, (label, bounds)) in buttons.iter().zip(&rects).enumerate() {
                    let role = if *default == Some(button) {
                        Role::Default
                    } else {
                        Role::Normal
                    };
                    let pressed = state.pressed
                        == Some(TableHit::NoticeButton {
                            line: index,
                            button,
                        });
                    push_button::draw(
                        canvas,
                        *bounds,
                        label,
                        PushButton::new(role).pressed(pressed),
                        theme,
                    );
                }
            }
            Line::Form(form) => form.draw(canvas, *rect, live.field, theme),
        }
    }
    canvas.restore();
}

/// Paint the lines on their own, in content coordinates, for a scroll pane
/// that holds them: the line at the top at y 0, the detail side's leading
/// edge at x 0. `layout` is the table's, unscrolled (`Table::offset` 0);
/// `band` is the part of the content to paint.
pub fn paint_lines(
    canvas: &Canvas,
    layout: &TableLayout,
    table: &Table,
    state: &TableState,
    theme: &Theme,
    live: Live<'_>,
    band: Rect,
) {
    let detail = layout.detail;
    canvas.save();
    canvas.translate((-detail.left, -detail.top));
    draw_lines(
        canvas,
        layout,
        table,
        state,
        theme,
        live,
        band.with_offset((detail.left, detail.top)),
    );
    canvas.restore();
}

/// Draw the card and everything in it.
///
/// `background` is the card's fill: pass the one the grouped lists around it
/// use. `live` holds the editors drawn in place of fields' resting text.
/// `group_icon` paints group `index`'s icon into a square with a tint, as
/// [`source_list::draw`]'s glyph callback does.
#[expect(
    clippy::too_many_arguments,
    reason = "a draw call over a caller-owned layout, state, theme, editors and glyph set"
)]
pub fn draw(
    canvas: &Canvas,
    layout: &TableLayout,
    table: &Table,
    state: &TableState,
    theme: &Theme,
    background: Color,
    live: Live<'_>,
    group_icon: impl FnMut(&Canvas, usize, Rect, Color),
) {
    draw_card(
        canvas, layout, table, state, theme, background, live, group_icon, true,
    );
}

/// [`draw`], all but the lines, for a table whose lines a scroll pane over
/// the detail side paints with [`paint_lines`].
#[expect(
    clippy::too_many_arguments,
    reason = "a draw call over a caller-owned layout, state, theme, editors and glyph set"
)]
pub fn draw_chrome(
    canvas: &Canvas,
    layout: &TableLayout,
    table: &Table,
    state: &TableState,
    theme: &Theme,
    background: Color,
    live: Live<'_>,
    group_icon: impl FnMut(&Canvas, usize, Rect, Color),
) {
    draw_card(
        canvas, layout, table, state, theme, background, live, group_icon, false,
    );
}

#[expect(
    clippy::too_many_arguments,
    reason = "draw and draw_chrome's arguments, and which of the two"
)]
fn draw_card(
    canvas: &Canvas,
    layout: &TableLayout,
    table: &Table,
    state: &TableState,
    theme: &Theme,
    background: Color,
    live: Live<'_>,
    mut group_icon: impl FnMut(&Canvas, usize, Rect, Color),
    lines: bool,
) {
    let card = RRect::new_rect_xy(layout.card, CARD_RADIUS, CARD_RADIUS);
    canvas.draw_rrect(card, &fill(background));
    canvas.save();
    canvas.clip_rrect(card, ClipOp::Intersect, true);

    let (left, right) = (layout.card.left, layout.card.right);

    if let (Some(band), Some(intro)) = (layout.intro, table.intro.as_ref()) {
        canvas.draw_rect(band, &fill(bar(theme)));
        text(
            canvas,
            intro,
            left + INSET,
            band.center_y(),
            band.width() - INSET * 2.0,
            TEXT,
            theme.text_secondary,
        );
        hairline(canvas, left, right, band.bottom - 1.0, theme);
    }

    if let (Some(field), Some(input), Some(search)) =
        (layout.search, layout.search_input, table.search.as_ref())
    {
        draw_search(canvas, field, input, search, live.search, theme);
        hairline(canvas, left, right, layout.master.top - 1.0, theme);
    }

    // The groups, on the sidebar's selection.
    let items = group_items(table);
    let groups_theme = Theme {
        material_selection_focused: theme.accent,
        ..theme.clone()
    };
    canvas.save();
    canvas.clip_rect(layout.master, None, true);
    source_list::draw(
        canvas,
        &layout.groups,
        &items,
        table.selected_group,
        &groups_theme,
        |canvas, index, slot, rect, tint| {
            if slot == GlyphSlot::Leading {
                group_icon(canvas, index, rect, tint);
            }
        },
    );
    canvas.restore();
    canvas.draw_line(
        (layout.master.right - 0.5, layout.master.top),
        (layout.master.right - 0.5, layout.master.bottom),
        &stroke(rule(theme), 1.0),
    );

    if lines {
        draw_lines(canvas, layout, table, state, theme, live, layout.detail);
    }

    if let (Some(footer), Some(spec)) = (layout.footer, table.footer.as_ref()) {
        canvas.draw_rect(footer, &fill(bar(theme)));
        hairline(canvas, left, right, footer.top, theme);
        footer_button(
            canvas,
            layout.add,
            spec.can_add,
            state.pressed == Some(TableHit::Add),
            true,
            theme,
        );
        footer_button(
            canvas,
            layout.remove,
            spec.can_remove,
            state.pressed == Some(TableHit::Remove),
            false,
            theme,
        );
        if let Some(label) = &spec.edit {
            push_button::draw(
                canvas,
                layout.edit,
                label,
                PushButton::new(Role::Normal)
                    .enabled(spec.can_edit)
                    .pressed(state.pressed == Some(TableHit::Edit)),
                theme,
            );
        }
        if let Some(label) = &spec.action {
            push_button::draw(
                canvas,
                layout.action,
                label,
                PushButton::new(Role::Normal).pressed(state.pressed == Some(TableHit::Action)),
                theme,
            );
        }
        if let Some(label) = &spec.done {
            push_button::draw(
                canvas,
                layout.done,
                label,
                PushButton::new(Role::Default).pressed(state.pressed == Some(TableHit::Done)),
                theme,
            );
        }
    }

    canvas.restore();
    canvas.draw_rrect(card, &stroke(rule(theme), 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(label: &str) -> Line {
        Line::Row {
            cells: vec![
                Cell::Text(label.into()),
                Cell::Keys {
                    text: "Ctrl+\u{2190}".into(),
                    look: KeysLook::Set,
                },
                Cell::Icon {
                    glyph: "edit-undo-symbolic",
                    fallback: "\u{21BA}",
                },
            ],
            selected: false,
            hovered: None,
        }
    }

    fn table() -> Table {
        Table {
            intro: Some("Click a shortcut, then press the new keys.".into()),
            search: Some(Search {
                placeholder: "Search".into(),
                value: "tile".into(),
            }),
            groups: vec![
                Group {
                    title: "Launch".into(),
                },
                Group {
                    title: "Windows".into(),
                },
            ],
            selected_group: Some(1),
            columns: vec![
                Column::new(0.0),
                Column::new(160.0).trailing(),
                Column::new(32.0),
            ],
            lines: vec![
                row("Tile window left"),
                Line::Notice {
                    text: "Already used".into(),
                    buttons: vec!["Cancel".into(), "Replace".into()],
                    default: Some(1),
                },
            ],
            offset: 0.0,
            empty: "Nothing".into(),
            footer: Some(Footer {
                can_add: true,
                can_remove: false,
                edit: Some("Edit…".into()),
                can_edit: true,
                action: Some("Restore Defaults".into()),
                done: Some("Done".into()),
            }),
        }
    }

    #[test]
    fn the_card_is_as_tall_as_its_parts_whatever_the_lines() {
        let t = table();
        let height = TableLayout::height_for(&t);
        assert_eq!(
            height,
            INTRO_H + SEARCH_BAND_H + ROW_H * VISIBLE_ROWS + FOOTER_H
        );
        let mut more = t.clone();
        more.lines = (0..30).map(|i| row(&format!("{i}"))).collect();
        assert_eq!(TableLayout::height_for(&more), height);

        let l = TableLayout::compute(&t, 10.0, 20.0, 700.0);
        assert_eq!(l.footer.unwrap().bottom, l.card.bottom);
        assert_eq!(l.lines[0].top, l.detail.top);
        assert_eq!(l.master.right, l.detail.left);
    }

    #[test]
    fn every_part_is_hit_where_it_is_laid_out() {
        let t = table();
        let l = TableLayout::compute(&t, 0.0, 0.0, 700.0);
        let at = |r: Rect| l.hit(&t, r.center_x(), r.center_y());
        assert_eq!(at(l.groups.item_rects[0]), Some(TableHit::Group(0)));
        // The pill is the keys' control; beside it, the cell is the row.
        let keys = l.cell_rect(0, 1).unwrap();
        assert_eq!(
            l.hit(&t, keys.right - 4.0, keys.center_y()),
            Some(TableHit::Button { line: 0, column: 1 })
        );
        assert_eq!(
            l.hit(&t, keys.left + 2.0, keys.center_y()),
            Some(TableHit::Row {
                line: 0,
                column: Some(1)
            })
        );
        let reset = l.cell_rect(0, 2).unwrap();
        assert_eq!(
            l.hit(&t, reset.right - 4.0, reset.center_y()),
            Some(TableHit::Button { line: 0, column: 2 })
        );
        let replace = notice_buttons(l.lines[1], &["Cancel".into(), "Replace".into()])[1];
        assert_eq!(
            at(replace),
            Some(TableHit::NoticeButton { line: 1, button: 1 })
        );
        assert_eq!(at(l.add), Some(TableHit::Add));
        // "−" does nothing while it cannot remove, so a press there is no hit.
        assert_eq!(at(l.remove), None);
        assert_eq!(at(l.edit), Some(TableHit::Edit));
        assert!(l.edit.left > l.remove.right && l.action.left > l.edit.right);
        assert_eq!(at(l.action), Some(TableHit::Action));
        assert_eq!(at(l.done), Some(TableHit::Done));
        assert!(l.action.left > l.remove.right);
        assert!(matches!(
            at(l.search_input.unwrap()),
            Some(TableHit::Search { .. })
        ));
        let field = l.search.unwrap();
        assert_eq!(
            l.hit(&t, field.right - 6.0, field.center_y()),
            Some(TableHit::ClearSearch)
        );
    }

    #[test]
    fn the_lines_scroll_inside_the_detail_side() {
        let mut t = table();
        t.lines = (0..20).map(|i| row(&format!("{i}"))).collect();
        let l = TableLayout::compute(&t, 0.0, 0.0, 700.0);
        assert_eq!(l.max_offset, 20.0 * ROW_H - l.detail.height());

        t.offset = ROW_H * 3.0;
        let l = TableLayout::compute(&t, 0.0, 0.0, 700.0);
        assert_eq!(
            l.hit(&t, l.columns[0].0 + 4.0, l.detail.top + 4.0),
            Some(TableHit::Row {
                line: 3,
                column: Some(0)
            })
        );
        // A line scrolled out of the window answers nothing there.
        assert_eq!(l.hit(&t, l.columns[0].0 + 4.0, l.lines[0].center_y()), None);

        // Past the end is the end.
        t.offset = 1.0e6;
        let l = TableLayout::compute(&t, 0.0, 0.0, 700.0);
        assert_eq!(l.lines[19].bottom, l.detail.bottom);
    }

    #[test]
    fn the_first_column_takes_what_the_others_leave() {
        let t = table();
        let l = TableLayout::compute(&t, 0.0, 0.0, 700.0);
        let (first, second, third) = (l.columns[0], l.columns[1], l.columns[2]);
        assert_eq!(third.1, 700.0 - INSET);
        assert_eq!(third.1 - third.0, 32.0);
        assert_eq!(second.1 - second.0, 160.0);
        assert!(first.1 <= second.0 - COLUMN_GAP + 0.01);
        assert_eq!(first.0, l.detail.left + INSET);
    }

    #[test]
    fn a_filled_table_gives_its_lines_the_height_left_over() {
        let t = table();
        let rect = Rect::from_xywh(0.0, 0.0, 700.0, 900.0);
        let l = TableLayout::fill(&t, rect);
        assert_eq!(l.card, rect);
        assert!(l.detail.height() > ROW_H * VISIBLE_ROWS);
        assert_eq!(l.footer.unwrap().bottom, rect.bottom);
        // Too short for its groups, it stays in the rect and clips them.
        let short = TableLayout::fill(&t, Rect::from_xywh(0.0, 0.0, 700.0, 160.0));
        assert_eq!(short.card.bottom, 160.0);
        assert!(short.master.height() < groups_h(&t));
    }

    #[test]
    fn a_form_line_hits_its_fields_choices_and_enabled_buttons_only() {
        let mut t = table();
        t.lines.insert(
            0,
            Line::Form(Form {
                rows: vec![
                    vec![
                        FormItem::Choice {
                            id: "kind",
                            labels: vec!["Run".into(), "Open".into()],
                            selected: Some(0),
                            width: Width::Fit,
                        },
                        FormItem::Field {
                            id: "name",
                            value: String::new(),
                            placeholder: "Name".into(),
                            width: Width::Fill,
                        },
                    ],
                    vec![FormItem::Button {
                        id: "add",
                        label: "Add".into(),
                        default: true,
                        enabled: false,
                    }],
                ],
            }),
        );
        let l = TableLayout::fill(&t, Rect::from_xywh(0.0, 0.0, 900.0, 600.0));
        let at = |id| {
            let r = l.form_rect(&t, id).unwrap();
            l.hit(&t, r.left + 4.0, r.center_y())
        };
        assert!(matches!(
            at("name"),
            Some(TableHit::Field { id: "name", .. })
        ));
        assert_eq!(
            at("kind"),
            Some(TableHit::Choice {
                id: "kind",
                index: 0
            })
        );
        // A disabled button is no target.
        assert!(!matches!(at("add"), Some(TableHit::FormButton(_))));
        // The form line is taller than a row and counts in the lines' length.
        assert!(content_length(&t) >= FORM_ROW_H * 2.0 + ROW_H);
    }
}
