//! An input effect's levels card: the microphone over the cleaned sound,
//! Listen, and a noise suppressor's Mic open / Muted dot. An effect that is
//! off is not made, so its card has the microphone alone.

use super::hints::{draw_hint, hint_lines, row_height};
use super::*;

/// The label column of the card's rows.
const LABEL_W: f32 = 170.0;

impl Ui {
    /// An input effect's levels before and after, and Listen, which plays
    /// it on the default output while the editor is shown. The microphone
    /// is the device under the whole chain; while the effect is off there
    /// is no cleaned sound and nothing to listen to.
    pub(super) fn draw_input_levels(
        &mut self,
        canvas: &Canvas,
        card: Rect,
        effect: &Effect,
        theme: &Theme,
    ) {
        let rr = RRect::new_rect_xy(card, 12.0, 12.0);
        canvas.draw_rrect(rr, &fill(graph_view::card_ground(theme)));
        canvas.draw_rrect(rr, &stroke(theme.hairline, 1.0));
        let mic = self
            .routing
            .device_under(&effect.node_name())
            .unwrap_or_else(|| effect.device.clone());
        let mut top = card.top + 10.0;
        let cy = top + PARAM_ROW_H / 2.0;
        row_label(canvas, card, cy, t!("audio-effects-level-in"), theme);
        let meter = meter_rect(card, cy, 0.0);
        self.draw_level(canvas, meter, &mic, true, theme);
        top += PARAM_ROW_H;
        // Made as the service makes it: on what it sits on, past effects
        // that are off. `None` while it is off.
        let Some(made) = self
            .routing
            .made_effects()
            .into_iter()
            .find(|e| e.id == effect.id)
        else {
            return;
        };
        hairline(canvas, card, top, theme);

        let node = made.node_name();
        let cy = top + PARAM_ROW_H / 2.0;
        row_label(canvas, card, cy, t!("audio-effects-level-out"), theme);
        let gate = made.kind == EffectKind::NoiseSuppression;
        let meter = meter_rect(card, cy, if gate { GATE_W } else { 0.0 });
        self.draw_level_against(canvas, meter, &node, &mic, theme);
        if gate {
            if let Some(open) = mic_open(self.graph.level(&mic), self.graph.level(&node)) {
                draw_gate(canvas, meter.right + 16.0, cy, open, theme);
            }
        }
        let hint = cleaned_hint_lines(card.width());
        draw_hint(canvas, card.left + 18.0, top, &hint, theme);
        top += row_height(&hint);
        hairline(canvas, card, top, theme);

        let cy = top + PARAM_ROW_H / 2.0;
        row_label(canvas, card, cy, t!("audio-effects-listen"), theme);
        let switch = Rect::from_xywh(
            card.left + 18.0 + LABEL_W,
            cy - toggle::HEIGHT / 2.0,
            toggle::WIDTH,
            toggle::HEIGHT,
        );
        let on = self.effects.listening.as_deref() == Some(effect.id.as_str());
        toggle::draw(
            canvas,
            switch,
            toggle::knob_fraction_for(on),
            ToggleInteraction::Normal,
            theme,
        );
        self.targets
            .push((switch, Action::Effect(EffectAction::Listen)));
        let hint_left = switch.right + 12.0;
        Label::new(ellipsize(
            &styles::SUBHEADLINE.font(),
            t!("audio-effects-listen-hint"),
            (card.right - 18.0 - hint_left).max(0.0),
        ))
        .with_style(styles::SUBHEADLINE)
        .with_color(theme.text_secondary)
        .centered_on(hint_left, cy)
        .render(canvas);
        if on {
            self.listen = Some(made);
        }
    }
}

/// A row's label, centred on `cy`.
fn row_label(canvas: &Canvas, card: Rect, cy: f32, text: &str, theme: &Theme) {
    Label::new(ellipsize(&styles::SUBHEADLINE.font(), text, LABEL_W - 12.0))
        .with_style(styles::SUBHEADLINE)
        .with_color(theme.text_primary)
        .centered_on(card.left + 18.0, cy)
        .render(canvas);
}

/// The meter of the row centred on `cy`, leaving `trailing` at its end.
fn meter_rect(card: Rect, cy: f32, trailing: f32) -> Rect {
    Rect::from_ltrb(
        card.left + 18.0 + LABEL_W,
        cy - level_meter::THICKNESS / 2.0,
        card.right - 18.0 - trailing,
        cy + level_meter::THICKNESS / 2.0,
    )
}

/// The hairline between two rows, at `y`.
fn hairline(canvas: &Canvas, card: Rect, y: f32, theme: &Theme) {
    canvas.draw_line(
        Point::new(card.left + 18.0, y),
        Point::new(card.right - 18.0, y),
        &stroke(theme.hairline, 1.0),
    );
}

/// The Cleaned row's hint across a levels card `width` wide.
fn cleaned_hint_lines(width: f32) -> Vec<String> {
    hint_lines(Some(t!("audio-effects-hint-cleaned")), width - 36.0)
}

/// The height of the levels card on an editor `width` wide: the
/// Microphone, Cleaned and Listen rows, the Cleaned row grown for its hint,
/// or the Microphone row alone while the effect is off.
pub(super) fn levels_height(width: f32, on: bool) -> f32 {
    if on {
        20.0 + 2.0 * PARAM_ROW_H + row_height(&cleaned_hint_lines(width))
    } else {
        20.0 + PARAM_ROW_H
    }
}

/// Below this linear peak (-60 dBFS) the microphone is taken as silent, and
/// the Mic open / Muted indicator says nothing.
const SILENT_MIC: f32 = 0.001;

/// How far, in dB, the cleaned level must fall under the microphone's for a
/// noise suppressor to count as muted. RNNoise's gate takes sound down far
/// more than this, while a voice let through loses only a few dB.
const MUTED_DROP_DB: f32 = 24.0;

/// Whether a noise suppressor lets the microphone through, from the linear
/// peaks of the microphone and of the cleaned sound; `None` while the
/// microphone is silent.
fn mic_open(mic: f32, out: f32) -> Option<bool> {
    if mic < SILENT_MIC {
        return None;
    }
    if out <= 0.0 {
        return Some(false);
    }
    let drop_db = 20.0 * (mic / out).log10();
    Some(drop_db <= MUTED_DROP_DB)
}

/// A dot and Mic open or Muted, starting at `left` and centred on `cy`.
fn draw_gate(canvas: &Canvas, left: f32, cy: f32, open: bool, theme: &Theme) {
    let (dot, text) = if open {
        (theme.accent_green, t!("audio-effects-gate-open"))
    } else {
        (theme.fill_primary, t!("audio-effects-gate-closed"))
    };
    canvas.draw_circle(Point::new(left + 4.0, cy), 4.0, &fill(dot));
    let font = styles::SUBHEADLINE.font();
    Label::new(ellipsize(&font, text, GATE_W - 30.0))
        .with_style(styles::SUBHEADLINE)
        .with_color(theme.text_secondary)
        .centered_on(left + 14.0, cy)
        .render(canvas);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gate_reads_muted_once_the_cleaned_level_drops_far_under_the_mic() {
        assert_eq!(mic_open(0.0005, 0.0), None);
        assert_eq!(mic_open(0.5, 0.4), Some(true));
        // 20 dB under: still a voice let through.
        assert_eq!(mic_open(0.5, 0.05), Some(true));
        // 40 dB under, or nothing at all: muted.
        assert_eq!(mic_open(0.5, 0.005), Some(false));
        assert_eq!(mic_open(0.5, 0.0), Some(false));
    }
}
