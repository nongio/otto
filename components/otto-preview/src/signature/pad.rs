//! The pad a new signature is drawn on: a card over the window, with
//! paper, a line to sign on, and Clear, Cancel and Done.

// Rust guideline compliant 2026-02-21

use otto_kit::components::label::Label;
use otto_kit::components::push_button::{self, Press, PushButton, Role};
use otto_kit::prelude::*;
use otto_kit::skia::{Contains, PaintCap, PaintJoin, PaintStyle, PathBuilder, Point};
use otto_kit::typography::styles;

use super::{CardAction, Ink, Signature, MARGIN, TITLE_H};

/// The drawing area on the pad, in points.
const PAD_W: f32 = 440.0;
const PAD_H: f32 = 170.0;
/// How far a stroke's points must be apart to be kept, in points.
const STEP: f32 = 1.5;
/// The pen's width on the pad, in points.
pub(super) const PEN_WIDTH: f32 = 2.2;
/// The ink on the pad.
const PEN: Color = Color::from_rgb(0x12, 0x1F, 0x5A);

/// The pad's buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Control {
    Clear,
    Cancel,
    Done,
}

impl Control {
    fn label(self) -> String {
        match self {
            Self::Clear => otto_kit::t_owned!("studio-signature-clear"),
            Self::Cancel => otto_kit::t_owned!("studio-signature-cancel"),
            Self::Done => otto_kit::t_owned!("studio-signature-done"),
        }
    }
}

/// The pad a signature is drawn on: a card over the window.
#[derive(Debug, Clone, Default)]
pub struct Pad {
    strokes: Vec<Vec<(f32, f32)>>,
    drawing: bool,
    press: Press<Control>,
}

/// Where the pad's parts are for a window of `size`.
struct PadLayout {
    card: Rect,
    area: Rect,
    clear: Rect,
    cancel: Rect,
    done: Rect,
}

fn layout((width, height): (f32, f32)) -> PadLayout {
    let pad_w = PAD_W.min(width - 4.0 * MARGIN).max(160.0);
    let card_w = pad_w + 2.0 * MARGIN;
    let card_h = TITLE_H + PAD_H + push_button::HEIGHT + 3.0 * MARGIN;
    let card = Rect::from_xywh(
        (width - card_w) / 2.0,
        ((height - card_h) / 2.0).max(MARGIN),
        card_w,
        card_h,
    );
    let area = Rect::from_xywh(
        card.left + MARGIN,
        card.top + MARGIN + TITLE_H,
        pad_w,
        PAD_H,
    );
    let (y, h) = (area.bottom + MARGIN, push_button::HEIGHT);
    let wide = |control: Control| push_button::width(&control.label());
    let done_w = wide(Control::Done);
    let done = Rect::from_xywh(card.right - MARGIN - done_w, y, done_w, h);
    let cancel_w = wide(Control::Cancel);
    let cancel = Rect::from_xywh(done.left - 8.0 - cancel_w, y, cancel_w, h);
    let clear = Rect::from_xywh(card.left + MARGIN, y, wide(Control::Clear), h);
    PadLayout {
        card,
        area,
        clear,
        cancel,
        done,
    }
}

impl PadLayout {
    fn control_at(&self, at: Point) -> Option<Control> {
        [
            (Control::Clear, self.clear),
            (Control::Cancel, self.cancel),
            (Control::Done, self.done),
        ]
        .into_iter()
        .find(|(_, rect)| rect.contains(at))
        .map(|(control, _)| control)
    }

    fn rect(&self, control: Control) -> Rect {
        match control {
            Control::Clear => self.clear,
            Control::Cancel => self.cancel,
            Control::Done => self.done,
        }
    }
}

impl Pad {
    /// The signature drawn so far, if anything has been.
    pub fn signature(&self) -> Option<Signature> {
        (!self.strokes.is_empty()).then(|| Signature {
            strokes: self.strokes.clone(),
        })
    }

    /// A press anywhere in a window of `size`: a stroke on the paper, a
    /// button held, or a cancel outside the card.
    pub fn press(&mut self, size: (f32, f32), at: Point) -> CardAction {
        let layout = layout(size);
        if layout.area.contains(at) {
            self.strokes
                .push(vec![(at.x - layout.area.left, at.y - layout.area.top)]);
            self.drawing = true;
            return CardAction::None;
        }
        if self.press.press(layout.control_at(at)) {
            return CardAction::None;
        }
        if !layout.card.contains(at) {
            return CardAction::Close;
        }
        CardAction::None
    }

    /// The pointer moved. Returns whether the pad changed.
    pub fn motion(&mut self, size: (f32, f32), at: Point) -> bool {
        if self.press.is_held() {
            return self.press.motion(layout(size).control_at(at));
        }
        if !self.drawing {
            return false;
        }
        let area = layout(size).area;
        let point = (
            (at.x - area.left).clamp(0.0, area.width()),
            (at.y - area.top).clamp(0.0, area.height()),
        );
        let Some(stroke) = self.strokes.last_mut() else {
            return false;
        };
        let last = stroke.last().copied().unwrap_or(point);
        if (point.0 - last.0).hypot(point.1 - last.1) < STEP {
            return false;
        }
        stroke.push(point);
        true
    }

    /// The button went up at `at`: a stroke ends, or the held button acts
    /// if the pointer is still on it.
    pub fn release(&mut self, size: (f32, f32), at: Point) -> CardAction {
        if std::mem::take(&mut self.drawing) {
            // A click is a dot.
            if let Some(stroke) = self.strokes.last_mut() {
                if stroke.len() == 1 {
                    let (x, y) = stroke[0];
                    stroke.push((x + 0.5, y + 0.5));
                }
            }
            return CardAction::None;
        }
        match self.press.release(layout(size).control_at(at)) {
            Some(Control::Clear) => {
                self.strokes.clear();
                CardAction::None
            }
            Some(Control::Cancel) => CardAction::Close,
            Some(Control::Done) => match self.signature() {
                Some(signature) => CardAction::Keep(Ink::Strokes(signature)),
                None => CardAction::None,
            },
            None => CardAction::None,
        }
    }

    /// Paint the pad over a window of `size`.
    pub fn draw(&self, canvas: &Canvas, size: (f32, f32), theme: &Theme) {
        let layout = layout(size);
        super::draw_ground(canvas, size, layout.card, theme);
        super::draw_title(
            canvas,
            otto_kit::t_owned!("studio-signature-title"),
            layout.card,
            theme,
        );

        // The paper, with a line to sign on.
        super::draw_paper(canvas, layout.area);
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        let line_y = layout.area.bottom - 36.0;
        paint.set_style(PaintStyle::Stroke);
        paint.set_stroke_width(1.0);
        paint.set_color(Color::from_argb(70, 0, 0, 0));
        canvas.draw_line(
            (layout.area.left + 24.0, line_y),
            (layout.area.right - 24.0, line_y),
            &paint,
        );
        if self.strokes.is_empty() {
            Label::new(otto_kit::t_owned!("studio-signature-hint"))
                .with_style(styles::FOOTNOTE)
                .with_color(Color::from_argb(110, 0, 0, 0))
                .with_width(layout.area.width())
                .centered_on(layout.area.left + 24.0, line_y + 14.0)
                .render(canvas);
        }

        let mut ink = Paint::default();
        ink.set_anti_alias(true);
        ink.set_style(PaintStyle::Stroke);
        ink.set_stroke_width(PEN_WIDTH);
        ink.set_stroke_cap(PaintCap::Round);
        ink.set_stroke_join(PaintJoin::Round);
        ink.set_color(PEN);
        for stroke in &self.strokes {
            let mut path = PathBuilder::new();
            for (index, (x, y)) in stroke.iter().enumerate() {
                let at = (layout.area.left + x, layout.area.top + y);
                if index == 0 {
                    path.move_to(at);
                } else {
                    path.line_to(at);
                }
            }
            canvas.draw_path(&path.detach(), &ink);
        }

        let drawn = !self.strokes.is_empty();
        let held = self.press.shown();
        for (control, role, enabled) in [
            (Control::Clear, Role::Normal, drawn),
            (Control::Cancel, Role::Normal, true),
            (Control::Done, Role::Default, drawn),
        ] {
            push_button::draw(
                canvas,
                layout.rect(control),
                &control.label(),
                PushButton::new(role)
                    .pressed(held == Some(control))
                    .enabled(enabled),
                theme,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pad_draws_clears_and_is_done() {
        let size = (900.0, 700.0);
        let area = layout(size).area;
        let mut pad = Pad::default();
        // Done does nothing with nothing drawn.
        let done = layout(size).done;
        let on_done = Point::new(done.center_x(), done.center_y());
        let click = |pad: &mut Pad, at: Point| {
            pad.press(size, at);
            pad.release(size, at)
        };
        assert!(matches!(click(&mut pad, on_done), CardAction::None));
        let start = Point::new(area.left + 10.0, area.top + 10.0);
        assert!(matches!(pad.press(size, start), CardAction::None));
        let end = Point::new(area.left + 40.0, area.top + 30.0);
        assert!(pad.motion(size, end));
        pad.release(size, end);
        assert_eq!(pad.signature().unwrap().strokes[0].len(), 2);
        // A press on Done let go elsewhere takes it back.
        pad.press(size, on_done);
        assert!(pad.motion(size, Point::new(2.0, 2.0)));
        assert!(matches!(
            pad.release(size, Point::new(2.0, 2.0)),
            CardAction::None
        ));
        assert!(matches!(
            click(&mut pad, on_done),
            CardAction::Keep(Ink::Strokes(_))
        ));
        let clear = layout(size).clear;
        click(&mut pad, Point::new(clear.center_x(), clear.center_y()));
        assert!(pad.signature().is_none());
        // Outside the card is a cancel.
        assert!(matches!(
            pad.press(size, Point::new(2.0, 2.0)),
            CardAction::Close
        ));
    }
}
