//! The output and input cards: the default radio, the volume, an input's
//! level and what each card says under them.

use super::*;
use crate::ui::effects_pane::EffectAction;

impl Ui {
    /// A grid of device cards from `y`; returns where the next group starts.
    #[expect(clippy::too_many_arguments, reason = "the grid's place and size")]
    pub(super) fn draw_device_grid(
        &mut self,
        canvas: &Canvas,
        devices: &[DeviceRow],
        left: f32,
        width: f32,
        columns: usize,
        y: f32,
        theme: &Theme,
    ) -> f32 {
        let card_w = (width - (columns - 1) as f32 * GAP) / columns as f32;
        let mut top = y;
        for row in devices.chunks(columns) {
            let row_h = row.iter().map(DeviceRow::card_h).fold(0.0, f32::max);
            for (col, device) in row.iter().enumerate() {
                let rect = Rect::from_xywh(left + col as f32 * (card_w + GAP), top, card_w, row_h);
                self.draw_device_row(canvas, rect, device, theme);
            }
            top += row_h + GAP;
        }
        y + grid_height(devices, columns)
    }

    fn draw_device_row(&mut self, canvas: &Canvas, rect: Rect, device: &DeviceRow, theme: &Theme) {
        draw_card(canvas, rect, theme);
        let left = rect.left + CARD_PAD;
        let right = rect.right - CARD_PAD;

        // A radio before the name: the default is the one chosen, and
        // pressing the radio or the name makes another the default.
        let cy = rect.top + 26.0;
        let dot = Rect::from_xywh(left, cy - radio::SIZE / 2.0, radio::SIZE, radio::SIZE);
        let action = Action::Mixer(MixerAction::Default(device.id));
        let interaction = if self.pressed == Some(action) {
            RadioInteraction::Pressed
        } else {
            RadioInteraction::Normal
        };
        radio::draw(canvas, dot, device.default, interaction, theme);
        let title_left = dot.right + 10.0;
        let title_font = styles::HEADLINE_EMPHASIZED.font();
        let title = ellipsize(&title_font, &device.title, (right - title_left).max(0.0));
        let title_w = title_font.measure_str(&title, None).0;
        Label::new(title)
            .with_style(styles::HEADLINE_EMPHASIZED)
            .with_color(theme.text_primary)
            .centered_on(title_left, cy)
            .render(canvas);
        if !device.default {
            self.targets.push((
                Rect::from_ltrb(
                    dot.left - 4.0,
                    cy - 12.0,
                    title_left + title_w + 4.0,
                    cy + 12.0,
                ),
                action,
            ));
        }
        let kind_font = styles::SUBHEADLINE.font();
        Label::new(ellipsize(&kind_font, device.kind, right - left))
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_secondary)
            .centered_on(left, rect.top + 46.0)
            .render(canvas);

        let row = Rect::from_ltrb(left, rect.top + 64.0, right, rect.top + 92.0);
        self.volume_controls(canvas, row, device.id, device.volume.as_ref(), theme);

        // An input's level, under its volume slider, while the card is in
        // view.
        let meter = Rect::from_ltrb(
            left + MUTE_W + 12.0,
            rect.top + 96.0,
            right - READOUT_W,
            rect.top + 96.0 + level_meter::THICKNESS,
        );
        if device.endpoint == Endpoint::Input && meter.intersects(self.mixer_viewport()) {
            // Through effects, what apps hear over the microphone in grey.
            if let Some(processed) = &device.processed {
                self.draw_level_against(canvas, meter, processed, &device.name, theme);
            } else {
                let live = !device.volume.as_ref().is_some_and(|v| v.mute);
                self.draw_level(canvas, meter, &device.name, live, theme);
            }
        }

        Label::new(ellipsize(&kind_font, &device.line, right - left))
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_secondary)
            .centered_on(left, rect.top + 116.0)
            .render(canvas);
        self.draw_effect_rows(canvas, rect, &device.effects, theme);
    }

    /// The effects under an input card, each with its On switch.
    fn draw_effect_rows(
        &mut self,
        canvas: &Canvas,
        rect: Rect,
        effects: &[EffectRow],
        theme: &Theme,
    ) {
        let left = rect.left + CARD_PAD;
        let right = rect.right - CARD_PAD;
        let font = styles::SUBHEADLINE.font();
        for (i, effect) in effects.iter().enumerate() {
            let top = rect.top + DEVICE_CARD_H - 2.0 + i as f32 * EFFECT_ROW_H;
            canvas.draw_line(
                Point::new(left, top),
                Point::new(right, top),
                &stroke(theme.hairline, 1.0),
            );
            let cy = top + EFFECT_ROW_H / 2.0;
            let switch = Rect::from_xywh(
                right - toggle::WIDTH,
                cy - toggle::HEIGHT / 2.0,
                toggle::WIDTH,
                toggle::HEIGHT,
            );
            Label::new(ellipsize(
                &font,
                &effect.name,
                (switch.left - 12.0 - left).max(0.0),
            ))
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_primary)
            .centered_on(left, cy)
            .render(canvas);
            toggle::draw(
                canvas,
                switch,
                toggle::knob_fraction_for(effect.enabled),
                ToggleInteraction::Normal,
                theme,
            );
            self.targets
                .push((switch, Action::Effect(EffectAction::Enable(effect.index))));
        }
    }

    /// A mute button, a volume slider and its percentage across `row`.
    pub(super) fn volume_controls(
        &mut self,
        canvas: &Canvas,
        row: Rect,
        node: u32,
        volume: Option<&Volume>,
        theme: &Theme,
    ) {
        let cy = row.center_y();
        let muted = volume.is_some_and(|v| v.mute);
        let mute = Rect::from_xywh(row.left, cy - MUTE_W / 2.0, MUTE_W, MUTE_W);
        draw_speaker(
            canvas,
            mute,
            muted,
            self.pressed == Some(Action::Mixer(MixerAction::Mute(node))),
            theme,
        );
        if volume.is_some() {
            self.targets
                .push((mute, Action::Mixer(MixerAction::Mute(node))));
        }
        let track = Rect::from_ltrb(
            mute.right + 12.0 + slider::KNOB_RADIUS,
            cy - 10.0,
            row.right - READOUT_W - slider::KNOB_RADIUS,
            cy + 10.0,
        );
        let value = match self.mixer.live {
            Some((live, value)) if live == node => value,
            _ => volume.map_or(0.0, Volume::linear),
        };
        let interaction = if volume.is_none() {
            SliderInteraction::Disabled
        } else if matches!(self.mixer.drag, Some(MixerDrag::Volume { node: n, .. }) if n == node) {
            SliderInteraction::Pressed
        } else {
            SliderInteraction::Normal
        };
        if muted {
            canvas.save_layer_alpha(None, 0x80);
        }
        slider::draw(canvas, track, value, 0.0, 1.0, None, interaction, theme);
        if muted {
            canvas.restore();
        }
        let readout = if volume.is_some() {
            t_owned!(
                "audio-effects-percent",
                value = (value * 100.0).round() as u32
            )
        } else {
            "–".to_string()
        };
        let font = styles::SUBHEADLINE.font();
        let w = font.measure_str(&readout, None).0;
        Label::new(readout)
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_secondary)
            .centered_on(row.right - w, cy)
            .render(canvas);
        if volume.is_some() {
            self.targets.push((
                track.with_outset((slider::KNOB_RADIUS, 6.0)),
                Action::Mixer(MixerAction::Volume(node)),
            ));
        }
    }
}

/// A mute button: a speaker, struck through while muted.
fn draw_speaker(canvas: &Canvas, rect: Rect, muted: bool, pressed: bool, theme: &Theme) {
    let rr = RRect::new_rect_xy(rect, 6.0, 6.0);
    canvas.draw_rrect(
        rr,
        &fill(if pressed {
            theme.fill_tertiary
        } else {
            theme.fill_quaternary
        }),
    );
    let tint = if muted {
        theme.text_tertiary
    } else {
        theme.text_primary
    };
    let glyph = rect.with_inset((5.0, 5.0));
    draw_pane_glyph_fallback(canvas, Pane::Mixer, glyph, tint);
    if muted {
        let mut paint = stroke(theme.accent_red, 1.6);
        paint.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
        canvas.draw_line(
            Point::new(glyph.left, glyph.top),
            Point::new(glyph.right, glyph.bottom),
            &paint,
        );
    }
}
