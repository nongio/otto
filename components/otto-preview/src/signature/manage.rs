//! The card listing the kept signatures, each with a button to delete it.

// Rust guideline compliant 2026-02-21

use otto_kit::components::label::Label;
use otto_kit::components::push_button::{self, Press, PushButton, Role};
use otto_kit::prelude::*;
use otto_kit::skia::{Contains, Point};
use otto_kit::typography::styles;

use super::{CardAction, Store, MARGIN, TITLE_H};

/// The card's width.
const CARD_W: f32 = 440.0;
/// A signature's row.
const ROW_H: f32 = 60.0;
/// The signature drawn in its row.
const INK_W: f32 = 200.0;
const INK_H: f32 = 44.0;

/// The card's buttons: a row's Delete, or Done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Control {
    Delete(usize),
    Done,
}

/// The card's state.
#[derive(Debug, Clone, Default)]
pub struct Manage {
    press: Press<Control>,
}

/// Where the card's parts are for a window of `size` and `rows` signatures.
struct Layout {
    card: Rect,
    /// The rows that fit, in order.
    rows: Vec<Rect>,
    done: Rect,
}

fn layout((width, height): (f32, f32), count: usize) -> Layout {
    let card_w = CARD_W.min(width - 2.0 * MARGIN).max(300.0);
    let room = (height - 2.0 * MARGIN - TITLE_H - push_button::HEIGHT - 3.0 * MARGIN).max(ROW_H);
    let fits = ((room / ROW_H).floor() as usize).max(1);
    let shown = count.min(fits);
    let list_h = shown.max(1) as f32 * ROW_H;
    let card_h = TITLE_H + list_h + push_button::HEIGHT + 3.0 * MARGIN;
    let card = Rect::from_xywh(
        ((width - card_w) / 2.0).round(),
        ((height - card_h) / 2.0).max(MARGIN).round(),
        card_w,
        card_h,
    );
    let top = card.top + MARGIN + TITLE_H;
    let rows = (0..shown)
        .map(|index| {
            Rect::from_xywh(
                card.left + MARGIN,
                top + index as f32 * ROW_H,
                card_w - 2.0 * MARGIN,
                ROW_H,
            )
        })
        .collect();
    let done_w = push_button::width(&done_label());
    let done = Rect::from_xywh(
        card.right - MARGIN - done_w,
        card.bottom - MARGIN - push_button::HEIGHT,
        done_w,
        push_button::HEIGHT,
    );
    Layout { card, rows, done }
}

fn done_label() -> String {
    otto_kit::t_owned!("studio-signature-done")
}

fn delete_label() -> String {
    otto_kit::t_owned!("studio-manage-delete")
}

impl Layout {
    /// A row's Delete button, at its end.
    fn delete(&self, index: usize) -> Option<Rect> {
        let row = self.rows.get(index)?;
        let w = push_button::width(&delete_label());
        Some(Rect::from_xywh(
            row.right - w,
            row.center_y() - push_button::HEIGHT / 2.0,
            w,
            push_button::HEIGHT,
        ))
    }

    fn control_at(&self, at: Point) -> Option<Control> {
        if self.done.contains(at) {
            return Some(Control::Done);
        }
        (0..self.rows.len())
            .find(|index| self.delete(*index).is_some_and(|rect| rect.contains(at)))
            .map(Control::Delete)
    }
}

impl Manage {
    /// A press anywhere in a window of `size`.
    pub fn press(&mut self, size: (f32, f32), at: Point, store: &Store) -> CardAction {
        let layout = layout(size, store.list().len());
        if self.press.press(layout.control_at(at)) || layout.card.contains(at) {
            return CardAction::None;
        }
        CardAction::Close
    }

    /// The pointer moved. Returns whether the card changed.
    pub fn motion(&mut self, size: (f32, f32), at: Point, store: &Store) -> bool {
        self.press
            .motion(layout(size, store.list().len()).control_at(at))
    }

    /// The button went up at `at`.
    pub fn release(&mut self, size: (f32, f32), at: Point, store: &Store) -> CardAction {
        let layout = layout(size, store.list().len());
        match self.press.release(layout.control_at(at)) {
            Some(Control::Done) => CardAction::Close,
            Some(Control::Delete(index)) => {
                store.list().get(index).map_or(CardAction::None, |saved| {
                    CardAction::Delete(saved.id.clone())
                })
            }
            None => CardAction::None,
        }
    }

    /// Paint the card over a window of `size`.
    pub fn draw(&self, canvas: &Canvas, size: (f32, f32), theme: &Theme, store: &Store) {
        let layout = layout(size, store.list().len());
        super::draw_ground(canvas, size, layout.card, theme);
        super::draw_title(
            canvas,
            otto_kit::t_owned!("studio-manage-title"),
            layout.card,
            theme,
        );
        let held = self.press.shown();
        let mut rule = Paint::default();
        rule.set_color(theme.hairline());
        rule.set_stroke_width(Theme::HAIRLINE_WIDTH);
        if store.is_empty() {
            let top = layout.card.top + MARGIN + TITLE_H;
            Label::new(otto_kit::t_owned!("studio-manage-empty"))
                .with_style(styles::BODY)
                .with_color(theme.text_secondary)
                .centered_at(layout.card.center_x(), top + ROW_H / 2.0)
                .render(canvas);
        }
        for (index, (row, saved)) in layout.rows.iter().zip(store.list()).enumerate() {
            let ink = Rect::from_xywh(row.left, row.center_y() - INK_H / 2.0, INK_W, INK_H);
            saved.ink.draw(canvas, ink, theme.text_primary);
            if let Some(delete) = layout.delete(index) {
                push_button::draw(
                    canvas,
                    delete,
                    &delete_label(),
                    PushButton::new(Role::Normal).pressed(held == Some(Control::Delete(index))),
                    theme,
                );
            }
            if index + 1 < layout.rows.len() {
                canvas.draw_line((row.left, row.bottom), (row.right, row.bottom), &rule);
            }
        }
        push_button::draw(
            canvas,
            layout.done,
            &done_label(),
            PushButton::new(Role::Default).pressed(held == Some(Control::Done)),
            theme,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signature::{Ink, Signature};

    #[test]
    fn delete_names_its_rows_signature_and_done_closes() {
        let home = tempfile::tempdir().unwrap();
        let mut store = Store::at(home.path().join("signatures"), None);
        let squiggle = || {
            Ink::Strokes(Signature {
                strokes: vec![vec![(0.0, 0.0), (40.0, 10.0)]],
            })
        };
        store.add(squiggle()).unwrap();
        let second = store.add(squiggle()).unwrap();
        let size = (900.0, 700.0);
        let mut manage = Manage::default();
        let delete = layout(size, 2).delete(1).unwrap();
        let at = Point::new(delete.center_x(), delete.center_y());
        manage.press(size, at, &store);
        let CardAction::Delete(id) = manage.release(size, at, &store) else {
            panic!("a delete");
        };
        assert_eq!(id, second);
        let done = layout(size, 2).done;
        let at = Point::new(done.center_x(), done.center_y());
        manage.press(size, at, &store);
        assert!(matches!(
            manage.release(size, at, &store),
            CardAction::Close
        ));
    }
}
