//! The command palette an app opens over its own window: a search field, the
//! commands or places that match it, and a line of key hints.
//!
//! This is the *in-app* palette — Files' Ctrl+P, the settings search. It sits
//! on the window it belongs to, so it is drawn compact and in the app's own
//! type: one line per row, the accent for the selection, shortcuts and where a
//! thing lives in a quieter grey at the row's end. The desktop's overlays (the
//! launcher, agent sessions) are system UI and have their own rows in
//! [`item_list`](super::item_list).
//!
//! Like every component here it only draws. The host owns the query's
//! [`TextInput`](super::text_input::TextInput), the matches, the selection and
//! any scrolling, and asks [`PaletteLayout`] where things are to hit-test them.
//!
//! The card is laid out from three bands:
//!
//! ```text
//! ┌───────────────────────────────────────────┐
//! │ ╭───────────────────────────────────────╮ │  field band: an inset well
//! │ │ 🔍 query                              │ │  with a magnifier, the text
//! │ ╰───────────────────────────────────────╯ │  input drawn inside it
//! │  Heading                                  │
//! │ ▌Selected row              Ctrl+Shift+N ▐ │  list band: rows, scrolling
//! │  Row › argument            ~/Documents  › │  past `max_rows`
//! ├───────────────────────────────────────────┤
//! │                   Open ↵   Go to Folder ⇥ │  footer: key hints
//! └───────────────────────────────────────────┘
//! ```
// Rust guideline compliant 2026-02-21

use skia_safe::{Canvas, Color, Contains, Paint, PaintStyle, PathBuilder, Point, RRect, Rect};

use crate::components::floating_card::{self, Frost};
use crate::components::label::Label;
use crate::components::text_input::TextInputStyle;
use crate::corners;
use crate::prelude::Renderable;
use crate::theme::Theme;
use crate::typography::{styles, TextStyle};

/// The card's width, when the window has room for it.
pub const WIDTH: f32 = 560.0;
/// The narrowest the card gets on a small window.
pub const MIN_WIDTH: f32 = 240.0;
/// Height of the band the field sits in.
pub const FIELD_BAND_H: f32 = 52.0;
/// Height of one row.
pub const ROW_H: f32 = 32.0;
/// Height of a group's heading.
pub const HEADING_H: f32 = 28.0;
/// Height of the key-hint footer.
pub const FOOTER_H: f32 = 34.0;
/// Room around the list, inside the card.
pub const PAD: f32 = 6.0;
/// How many rows show before the list scrolls. Past this a card stops reading
/// as a card and starts to be the window.
pub const MAX_ROWS: usize = 10;

/// The card's corner radius, before the desktop's rounding preference.
const CARD_RADIUS: f32 = 12.0;
/// The selection's corner radius. Kept well short of a pill: a fully rounded
/// highlight reads as a button, not as a place in a list.
const ROW_RADIUS: f32 = 6.0;
/// The field well's inset from the card's edges and its corner radius.
const WELL_INSET: f32 = 8.0;
const WELL_RADIUS: f32 = 8.0;
/// Where the magnifier sits in the well, and the room the text starts after.
const GLYPH_X: f32 = 14.0;
const TEXT_X: f32 = 34.0;
/// How far a row's text sits in from its highlight's edge.
const TEXT_INSET: f32 = 10.0;
/// Side of a row's icon.
const ICON: f32 = 16.0;
/// The gap between an icon and the title after it.
const ICON_GAP: f32 = 10.0;

/// The type of a row's title.
pub const TITLE: TextStyle = styles::TITLE_3;
/// The type of everything quieter in a row: its argument, where it lives, its
/// shortcut.
pub const DETAIL: TextStyle = styles::BODY;
/// The type of a group's heading.
pub const HEADING: TextStyle = styles::FOOTNOTE_EMPHASIZED;
/// The type of the footer's hints.
pub const HINT: TextStyle = styles::FOOTNOTE;

/// Draws a row's icon centred in a square, in the colour given — which is the
/// title's, so an icon turns white on the selection with the text beside it.
pub type IconPainter<'a> = &'a dyn Fn(&Canvas, Rect, Color);

/// What kind of line a row is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    /// Something that can be picked.
    Item,
    /// A group's name over the rows under it. Never highlighted.
    Heading,
}

/// One line of the list, ready to draw.
pub struct PaletteRow<'a> {
    pub kind: RowKind,
    pub title: &'a str,
    /// Drawn before the title.
    pub icon: Option<IconPainter<'a>>,
    /// The rest of the title's phrase, dimmer and right after it: the
    /// argument a command asks for ("Go to Path *path*"), or the group a
    /// ranked row came from.
    pub badge: Option<&'a str>,
    /// Where the thing lives — a path, "Appearance › Accent". At the row's
    /// end, cropped first when the row is short of room.
    pub detail: Option<&'a str>,
    /// The chord the command is also bound to. Hard against the row's end.
    pub shortcut: Option<&'a str>,
    /// The command opens a further step rather than acting at once.
    pub chevron: bool,
    /// Indices of the title's characters the query matched, drawn in the
    /// accent so the list says why each row is there.
    pub marks: &'a [usize],
}

impl<'a> PaletteRow<'a> {
    /// A pickable row with nothing but its title.
    pub fn item(title: &'a str) -> Self {
        Self {
            kind: RowKind::Item,
            title,
            icon: None,
            badge: None,
            detail: None,
            shortcut: None,
            chevron: false,
            marks: &[],
        }
    }

    /// A group's heading.
    pub fn heading(title: &'a str) -> Self {
        Self {
            kind: RowKind::Heading,
            ..Self::item(title)
        }
    }

    pub fn with_icon(mut self, icon: IconPainter<'a>) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_badge(mut self, badge: &'a str) -> Self {
        self.badge = Some(badge);
        self
    }

    pub fn with_detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    pub fn with_shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    pub fn with_chevron(mut self) -> Self {
        self.chevron = true;
        self
    }

    pub fn with_marks(mut self, marks: &'a [usize]) -> Self {
        self.marks = marks;
        self
    }

    /// How tall the row is.
    pub fn height(&self) -> f32 {
        match self.kind {
            RowKind::Item => ROW_H,
            RowKind::Heading => HEADING_H,
        }
    }
}

/// A key hint in the footer: what pressing `key` does.
#[derive(Debug, Clone, Copy)]
pub struct Hint<'a> {
    pub label: &'a str,
    pub key: &'a str,
}

/// Where everything in the card is, in the coordinates of the canvas it is
/// drawn on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaletteLayout {
    pub card: Rect,
    /// The inset well the field is drawn in.
    pub well: Rect,
    /// Where the host draws the query's text input: the well, less the
    /// magnifier's room.
    pub field: Rect,
    /// The list's viewport. Empty when there is nothing under the field.
    pub list: Rect,
    /// The footer's band, when there is one.
    pub footer: Option<Rect>,
}

impl PaletteLayout {
    /// Lay the card out with its top-left corner at `origin`, `width` wide,
    /// for a list `content_h` tall (see [`content_height`]) — or a message in
    /// its place when `content_h` is zero and `message` is set — with a footer
    /// or not.
    ///
    /// The card grows downwards, so the field stays where it is as the list
    /// under it changes.
    pub fn new(origin: Point, width: f32, content_h: f32, message: bool, footer: bool) -> Self {
        let width = width.max(MIN_WIDTH);
        let list_h = if content_h > 0.0 {
            content_h.min(MAX_ROWS as f32 * ROW_H)
        } else if message {
            ROW_H
        } else {
            0.0
        };
        let body = if list_h > 0.0 {
            list_h + PAD * 2.0
        } else {
            0.0
        };
        let footer_h = if footer && body > 0.0 { FOOTER_H } else { 0.0 };
        let card = Rect::from_xywh(origin.x, origin.y, width, FIELD_BAND_H + body + footer_h);
        let well = Rect::from_ltrb(
            card.left + WELL_INSET,
            card.top + WELL_INSET,
            card.right - WELL_INSET,
            card.top + FIELD_BAND_H - WELL_INSET,
        );
        let field = Rect::from_ltrb(well.left + TEXT_X, well.top, well.right - 8.0, well.bottom);
        let list = Rect::from_xywh(
            card.left + PAD,
            card.top + FIELD_BAND_H + PAD,
            width - PAD * 2.0,
            list_h,
        );
        let footer = (footer_h > 0.0)
            .then(|| Rect::from_ltrb(card.left, card.bottom - FOOTER_H, card.right, card.bottom));
        Self {
            card,
            well,
            field,
            list,
            footer,
        }
    }

    /// Where row `index` of `rows` is, scrolled by `offset`, in canvas
    /// coordinates. It may lie outside [`Self::list`] when scrolled out of it.
    pub fn row_rect(&self, rows: &[PaletteRow<'_>], index: usize, offset: f32) -> Rect {
        let top: f32 = rows[..index].iter().map(PaletteRow::height).sum();
        Rect::from_xywh(
            self.list.left,
            self.list.top + top - offset,
            self.list.width(),
            rows[index].height(),
        )
    }

    /// Which pickable row is under `point`, with the list scrolled by
    /// `offset`. `None` for a heading, the field, or outside the list.
    pub fn row_at(&self, rows: &[PaletteRow<'_>], point: Point, offset: f32) -> Option<usize> {
        if !self.list.contains(point) {
            return None;
        }
        (0..rows.len()).find(|&index| {
            rows[index].kind == RowKind::Item && self.row_rect(rows, index, offset).contains(point)
        })
    }
}

/// How tall `rows` are laid end to end, before the viewport caps them.
pub fn content_height(rows: &[PaletteRow<'_>]) -> f32 {
    rows.iter().map(PaletteRow::height).sum()
}

/// The least the list has to scroll from `offset` for `row` — in the list's
/// own, unscrolled coordinates — to be wholly inside a viewport `viewport_h`
/// tall. Arrowing through a long list then moves it a row at a time.
pub fn reveal(row: Rect, viewport_h: f32, offset: f32) -> f32 {
    if row.top < offset {
        row.top
    } else if row.bottom > offset + viewport_h {
        row.bottom - viewport_h
    } else {
        offset
    }
}

/// The card's corner radius, square on a desktop set without rounded corners.
pub fn card_radius() -> f32 {
    corners::radius(CARD_RADIUS)
}

/// The style for the query's text input, drawn into [`PaletteLayout::field`]:
/// no box of its own, since the well is it.
pub fn field_style(theme: &Theme) -> TextInputStyle {
    let mut style = TextInputStyle::with_theme(theme.clone());
    style.text_style = TITLE;
    style.background = Color::TRANSPARENT;
    style.focus_ring_width = 0.0;
    style.horizontal_padding = 0.0;
    style.corner_radius = 0.0;
    style.placeholder_color = theme.text_secondary;
    style
}

/// Draw the card, its outline, the field's well and the footer — everything
/// but the field's text and the rows, which the host draws after with its
/// text input and [`draw_rows`].
pub fn draw_card(
    canvas: &Canvas,
    layout: &PaletteLayout,
    frost: Frost,
    theme: &Theme,
    hints: &[Hint<'_>],
) {
    let radius = card_radius();
    floating_card::draw(canvas, layout.card, radius, frost, theme);
    draw_outline(canvas, layout.card, radius, theme);

    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(well_color(theme));
    let well_radius = corners::radius(WELL_RADIUS);
    canvas.draw_rrect(
        RRect::new_rect_xy(layout.well, well_radius, well_radius),
        &paint,
    );
    draw_magnifier(
        canvas,
        Point::new(layout.well.left + GLYPH_X, layout.well.center_y()),
        theme.text_secondary,
    );

    if let Some(footer) = layout.footer {
        draw_footer(canvas, footer, theme, hints);
    }
}

/// Draw `message` where the list goes — that nothing matched, or why the last
/// command failed.
pub fn draw_message(canvas: &Canvas, layout: &PaletteLayout, message: &str, theme: &Theme) {
    Label::new(message)
        .with_style(DETAIL)
        .with_color(theme.text_secondary)
        .centered_on(layout.list.left + TEXT_INSET, layout.list.top + ROW_H / 2.0)
        .render(canvas);
}

/// Draw `rows` into the list's viewport, scrolled by `offset`, with row
/// `selected` lit.
pub fn draw_rows(
    canvas: &Canvas,
    layout: &PaletteLayout,
    rows: &[PaletteRow<'_>],
    selected: Option<usize>,
    offset: f32,
    theme: &Theme,
) {
    canvas.save();
    canvas.clip_rect(layout.list, None, Some(true));
    for (index, row) in rows.iter().enumerate() {
        let rect = layout.row_rect(rows, index, offset);
        if rect.bottom < layout.list.top || rect.top > layout.list.bottom {
            continue;
        }
        draw_row(canvas, rect, row, selected == Some(index), theme);
    }
    canvas.restore();
}

/// Draw one row filling `rect`. For a host that lays its own rows out — a row
/// kind of its own among the palette's — and wants the rest to match.
pub fn draw_row(canvas: &Canvas, rect: Rect, row: &PaletteRow<'_>, selected: bool, theme: &Theme) {
    if row.kind == RowKind::Heading {
        Label::new(row.title)
            .with_style(HEADING)
            .with_color(theme.text_secondary)
            .centered_on(rect.left + TEXT_INSET, rect.center_y() + 3.0)
            .render(canvas);
        return;
    }
    if selected {
        draw_selection(canvas, rect, theme);
    }
    let colors = RowColors::new(selected, theme);

    let mut x = rect.left + TEXT_INSET;
    if let Some(icon) = row.icon {
        let square = Rect::from_xywh(x, rect.center_y() - ICON / 2.0, ICON, ICON);
        icon(canvas, square, colors.icon);
        x += ICON + ICON_GAP;
    }

    // The row's end, filled from the outside in: the chevron, the shortcut,
    // then where the thing lives in whatever room is left.
    let mut right = rect.right - TEXT_INSET;
    if row.chevron {
        draw_chevron(
            canvas,
            Point::new(right - 3.0, rect.center_y()),
            colors.detail,
        );
        right -= 6.0 + 10.0;
    }
    if let Some(shortcut) = row.shortcut {
        let advance = DETAIL.font().measure_str(shortcut, None).0;
        Label::new(shortcut)
            .with_style(DETAIL)
            .with_color(colors.detail)
            .centered_on(right - advance, rect.center_y())
            .render(canvas);
        right -= advance + 14.0;
    }

    let title_font = TITLE.font();
    let title_w = title_font.measure_str(row.title, None).0;
    let badge_w = row
        .badge
        .map(|badge| 8.0 + title_font.measure_str(badge, None).0)
        .unwrap_or(0.0);
    if let Some(detail) = row.detail {
        // Whatever the title and badge leave, less a gap: the title is what
        // the row is, so it is the detail that gives way.
        let room = right - (x + title_w + badge_w + 24.0);
        if room > 40.0 {
            let font = DETAIL.font();
            let text = ellipsize(&font, detail, room);
            let advance = font.measure_str(&text, None).0;
            Label::new(text)
                .with_style(DETAIL)
                .with_color(colors.detail)
                .centered_on(right - advance, rect.center_y())
                .render(canvas);
        }
    }

    canvas.save();
    canvas.clip_rect(
        Rect::from_ltrb(x, rect.top, right.max(x), rect.bottom),
        None,
        Some(true),
    );
    draw_marked_title(canvas, row, x, rect.center_y(), &colors);
    if let Some(badge) = row.badge {
        Label::new(badge)
            .with_style(TITLE)
            .with_color(colors.detail)
            .centered_on(x + title_w + 8.0, rect.center_y())
            .render(canvas);
    }
    canvas.restore();
}

/// Fill `rect` as the selected row.
pub fn draw_selection(canvas: &Canvas, rect: Rect, theme: &Theme) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(theme.accent);
    let radius = corners::radius(ROW_RADIUS);
    canvas.draw_rrect(RRect::new_rect_xy(rect, radius, radius), &paint);
}

/// The colours of a row's parts, on the card or on the selection.
pub struct RowColors {
    pub title: Color,
    pub detail: Color,
    pub icon: Color,
    pub mark: Color,
}

impl RowColors {
    pub fn new(selected: bool, theme: &Theme) -> Self {
        if selected {
            Self {
                title: Color::WHITE,
                detail: Color::from_argb(0xD0, 0xFF, 0xFF, 0xFF),
                icon: Color::WHITE,
                mark: Color::WHITE,
            }
        } else {
            Self {
                title: theme.text_primary,
                detail: theme.text_secondary,
                icon: theme.text_secondary,
                mark: theme.accent,
            }
        }
    }
}

/// The outline around the card, outside its lit edge: what keeps a light card
/// distinct from a light window under it without leaning on the shadow.
fn draw_outline(canvas: &Canvas, card: Rect, radius: f32, theme: &Theme) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(Theme::HAIRLINE_WIDTH);
    paint.set_color(outline_color(theme));
    let half = Theme::HAIRLINE_WIDTH / 2.0;
    canvas.draw_rrect(
        RRect::new_rect_xy(card.with_inset((half, half)), radius - half, radius - half),
        &paint,
    );
}

fn is_dark(theme: &Theme) -> bool {
    theme.text_primary.r() > 0x80
}

/// The card's outline: a grey hairline in light, a dark one in dark — where a
/// light line would read as a glow rather than an edge.
fn outline_color(theme: &Theme) -> Color {
    if is_dark(theme) {
        Color::from_argb(0x99, 0x00, 0x00, 0x00)
    } else {
        Color::from_argb(0x47, 0x00, 0x00, 0x00)
    }
}

/// The field's well: a shade off the card, enough to say "type here".
fn well_color(theme: &Theme) -> Color {
    if is_dark(theme) {
        Color::from_argb(0x1A, 0xFF, 0xFF, 0xFF)
    } else {
        Color::from_argb(0x0F, 0x00, 0x00, 0x00)
    }
}

fn draw_footer(canvas: &Canvas, footer: Rect, theme: &Theme, hints: &[Hint<'_>]) {
    let mut line = Paint::default();
    line.set_color(divider_color(theme));
    line.set_stroke_width(Theme::HAIRLINE_WIDTH);
    canvas.draw_line(
        Point::new(footer.left, footer.top + 0.5),
        Point::new(footer.right, footer.top + 0.5),
        &line,
    );

    // Right-aligned, in the order given: the first hint is the furthest left.
    let font = HINT.font();
    let mut right = footer.right - 12.0;
    for hint in hints.iter().rev() {
        let key_w = font.measure_str(hint.key, None).0.max(10.0) + 10.0;
        let cap = Rect::from_xywh(right - key_w, footer.center_y() - 9.0, key_w, 18.0);
        draw_keycap(canvas, cap, hint.key, theme);
        let label_w = font.measure_str(hint.label, None).0;
        Label::new(hint.label)
            .with_style(HINT)
            .with_color(theme.text_secondary)
            .centered_on(cap.left - 6.0 - label_w, footer.center_y())
            .render(canvas);
        right = cap.left - 6.0 - label_w - 18.0;
    }
}

fn divider_color(theme: &Theme) -> Color {
    if is_dark(theme) {
        Color::from_argb(0x1F, 0xFF, 0xFF, 0xFF)
    } else {
        Color::from_argb(0x17, 0x00, 0x00, 0x00)
    }
}

/// A key's name on a small outlined cap.
fn draw_keycap(canvas: &Canvas, cap: Rect, key: &str, theme: &Theme) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(Theme::HAIRLINE_WIDTH);
    paint.set_color(if is_dark(theme) {
        Color::from_argb(0x3D, 0xFF, 0xFF, 0xFF)
    } else {
        Color::from_argb(0x33, 0x00, 0x00, 0x00)
    });
    let radius = corners::radius(4.0);
    canvas.draw_rrect(
        RRect::new_rect_xy(cap.with_inset((0.5, 0.5)), radius, radius),
        &paint,
    );
    Label::new(key)
        .with_style(HINT)
        .with_color(theme.text_secondary)
        .centered_at(cap.center_x(), cap.center_y())
        .render(canvas);
}

/// The title, with the characters in its marks drawn in the mark's colour —
/// one run per stretch of the same colour.
fn draw_marked_title(canvas: &Canvas, row: &PaletteRow<'_>, x: f32, cy: f32, colors: &RowColors) {
    if row.marks.is_empty() || colors.mark == colors.title {
        Label::new(row.title)
            .with_style(TITLE)
            .with_color(colors.title)
            .centered_on(x, cy)
            .render(canvas);
        return;
    }
    let font = TITLE.font();
    let mut x = x;
    let mut run = String::new();
    let mut run_marked = false;
    let flush = |run: &mut String, marked: bool, x: &mut f32| {
        if run.is_empty() {
            return;
        }
        Label::new(run.as_str())
            .with_style(TITLE)
            .with_color(if marked { colors.mark } else { colors.title })
            .centered_on(*x, cy)
            .render(canvas);
        *x += font.measure_str(run.as_str(), None).0;
        run.clear();
    };
    for (at, c) in row.title.chars().enumerate() {
        let marked = row.marks.contains(&at);
        if marked != run_marked {
            flush(&mut run, run_marked, &mut x);
            run_marked = marked;
        }
        run.push(c);
    }
    flush(&mut run, run_marked, &mut x);
}

/// A magnifying glass centred on `c`.
fn draw_magnifier(canvas: &Canvas, c: Point, color: Color) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(1.6);
    paint.set_stroke_cap(skia_safe::paint::Cap::Round);
    paint.set_color(color);
    canvas.draw_circle(Point::new(c.x - 1.0, c.y - 1.0), 5.0, &paint);
    canvas.draw_line(
        Point::new(c.x + 2.6, c.y + 2.6),
        Point::new(c.x + 6.0, c.y + 6.0),
        &paint,
    );
}

/// A ›, its point at `tip`.
fn draw_chevron(canvas: &Canvas, tip: Point, color: Color) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(1.6);
    paint.set_stroke_cap(skia_safe::paint::Cap::Round);
    paint.set_stroke_join(skia_safe::paint::Join::Round);
    paint.set_color(color);
    let mut path = PathBuilder::new();
    path.move_to((tip.x - 4.0, tip.y - 5.0));
    path.line_to(tip);
    path.line_to((tip.x - 4.0, tip.y + 5.0));
    canvas.draw_path(&path.detach(), &paint);
}

/// `text` cut to fit `width`, with an ellipsis where it was cut.
fn ellipsize(font: &skia_safe::Font, text: &str, width: f32) -> String {
    if font.measure_str(text, None).0 <= width {
        return text.to_string();
    }
    let ellipsis = "…";
    let room = width - font.measure_str(ellipsis, None).0;
    let mut out = String::new();
    for c in text.chars() {
        out.push(c);
        if font.measure_str(&out, None).0 > room {
            out.pop();
            break;
        }
    }
    out.push_str(ellipsis);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<PaletteRow<'static>> {
        vec![
            PaletteRow::heading("Go"),
            PaletteRow::item("Home"),
            PaletteRow::item("Documents"),
        ]
    }

    #[test]
    fn the_card_grows_down_from_the_field() {
        let rows = rows();
        let empty = PaletteLayout::new(Point::new(10.0, 20.0), 500.0, 0.0, false, true);
        let full = PaletteLayout::new(
            Point::new(10.0, 20.0),
            500.0,
            content_height(&rows),
            false,
            true,
        );
        assert_eq!(empty.card.height(), FIELD_BAND_H);
        assert_eq!(empty.footer, None);
        assert_eq!(empty.well, full.well);
        assert_eq!(
            full.card.height(),
            FIELD_BAND_H + HEADING_H + 2.0 * ROW_H + PAD * 2.0 + FOOTER_H
        );
    }

    #[test]
    fn a_long_list_scrolls_past_max_rows() {
        let many: Vec<_> = (0..40).map(|_| PaletteRow::item("x")).collect();
        let layout = PaletteLayout::new(
            Point::new(0.0, 0.0),
            500.0,
            content_height(&many),
            false,
            false,
        );
        assert_eq!(layout.list.height(), MAX_ROWS as f32 * ROW_H);
    }

    #[test]
    fn headings_are_not_hit() {
        let rows = rows();
        let layout = PaletteLayout::new(
            Point::new(0.0, 0.0),
            500.0,
            content_height(&rows),
            false,
            false,
        );
        let heading = layout.row_rect(&rows, 0, 0.0);
        let home = layout.row_rect(&rows, 1, 0.0);
        assert_eq!(
            layout.row_at(
                &rows,
                Point::new(heading.center_x(), heading.center_y()),
                0.0
            ),
            None
        );
        assert_eq!(
            layout.row_at(&rows, Point::new(home.center_x(), home.center_y()), 0.0),
            Some(1)
        );
    }

    #[test]
    fn reveal_moves_the_least() {
        let row = Rect::from_xywh(0.0, 320.0, 100.0, 32.0);
        assert_eq!(reveal(row, 320.0, 0.0), 32.0);
        assert_eq!(reveal(row, 320.0, 100.0), 100.0);
        assert_eq!(
            reveal(Rect::from_xywh(0.0, 0.0, 100.0, 32.0), 320.0, 50.0),
            0.0
        );
    }
}
