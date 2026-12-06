//! A speaker correction's editor: its impulse response file, high-pass
//! and gain.

use super::labels::{file_name, kind_about, param_label};
use super::*;

impl Ui {
    /// A speaker correction: its impulse response file, the high-pass and
    /// the output gain, then what the last import said.
    pub(super) fn draw_speaker(
        &mut self,
        canvas: &Canvas,
        area: Rect,
        effect: &Effect,
        theme: &Theme,
    ) {
        let specs = effect.kind.params();
        let (gain, highpass) = (specs[0], specs[1]);
        let card = Rect::from_xywh(area.left, area.top, area.width(), 20.0 + 3.0 * PARAM_ROW_H);
        let rr = RRect::new_rect_xy(card, 12.0, 12.0);
        canvas.draw_rrect(rr, &fill(graph_view::card_ground(theme)));
        canvas.draw_rrect(rr, &stroke(theme.hairline, 1.0));
        let label_w = 170.0;
        let row_cy = |row: usize| card.top + 10.0 + PARAM_ROW_H * (row as f32 + 0.5);
        let label = |canvas: &Canvas, text: &str, cy: f32| {
            let font = styles::BODY.font();
            Label::new(ellipsize(&font, text, label_w - 12.0))
                .with_style(styles::BODY)
                .with_color(theme.text_primary)
                .centered_on(card.left + 18.0, cy)
                .render(canvas);
        };
        let rule = |canvas: &Canvas, row: usize| {
            let y = row_cy(row) + PARAM_ROW_H / 2.0;
            canvas.draw_line(
                Point::new(card.left + 18.0, y),
                Point::new(card.right - 18.0, y),
                &stroke(theme.hairline, 1.0),
            );
        };
        let dragging = match self.effects.drag {
            Some(EffectDrag::Param { index, .. }) => Some(index),
            _ => None,
        };

        // The impulse response file, and Choose File….
        let cy = row_cy(0);
        label(canvas, t!("audio-effects-impulse"), cy);
        let choose = t!("audio-effects-choose-file");
        let w = push_button::width(choose);
        let button = Rect::from_xywh(
            card.right - 18.0 - w,
            cy - push_button::HEIGHT / 2.0,
            w,
            push_button::HEIGHT,
        );
        self.button(
            canvas,
            button,
            choose,
            Action::Effect(EffectAction::ChooseImpulse),
            true,
            theme,
        );
        let (file, ink) = match &effect.impulse {
            Some(name) => (file_name(name), theme.text_primary),
            None => (
                t!("audio-effects-impulse-none").to_string(),
                theme.text_secondary,
            ),
        };
        let left = card.left + 18.0 + label_w;
        let font = styles::BODY.font();
        Label::new(ellipsize(
            &font,
            &file,
            (button.left - 12.0 - left).max(40.0),
        ))
        .with_style(styles::BODY)
        .with_color(ink)
        .centered_on(left, cy)
        .render(canvas);
        rule(canvas, 0);

        // The high-pass: its switch, then its frequency.
        let cy = row_cy(1);
        label(canvas, t!("audio-effects-param-highpass"), cy);
        let switch = Rect::from_xywh(
            left,
            cy - toggle::HEIGHT / 2.0,
            toggle::WIDTH,
            toggle::HEIGHT,
        );
        toggle::draw(
            canvas,
            switch,
            toggle::knob_fraction_for(effect.highpass),
            ToggleInteraction::Normal,
            theme,
        );
        self.targets
            .push((switch, Action::Effect(EffectAction::Highpass)));
        let track = Rect::from_ltrb(
            switch.right + 16.0,
            cy - slider::KNOB_RADIUS,
            card.right - 18.0 - PARAM_READOUT_W,
            cy + slider::KNOB_RADIUS,
        );
        self.param_slider(
            canvas,
            track,
            1,
            &highpass,
            effect,
            effect.highpass,
            dragging == Some(1),
            theme,
        );
        rule(canvas, 1);

        // The output gain.
        let cy = row_cy(2);
        label(canvas, param_label(effect.kind, &gain), cy);
        let track = Rect::from_ltrb(
            left,
            cy - slider::KNOB_RADIUS,
            card.right - 18.0 - PARAM_READOUT_W,
            cy + slider::KNOB_RADIUS,
        );
        self.param_slider(
            canvas,
            track,
            0,
            &gain,
            effect,
            true,
            dragging == Some(0),
            theme,
        );

        let mut lines = Vec::new();
        let font = styles::SUBHEADLINE.font();
        if let Some(note) = &self.effects.note {
            lines.extend(wrap(&font, note, area.width(), 3));
        }
        lines.extend(wrap(&font, kind_about(effect.kind), area.width(), 3));
        for (i, line) in lines.iter().enumerate() {
            Label::new(line)
                .with_style(styles::SUBHEADLINE)
                .with_color(theme.text_secondary)
                .centered_on(area.left, card.bottom + 20.0 + i as f32 * 16.0)
                .render(canvas);
        }
    }
}
