//! The app streams' rows and the During calls card.

use super::*;

impl Ui {
    pub(super) fn draw_apps(
        &mut self,
        canvas: &Canvas,
        card: Rect,
        streams: &[Stream],
        theme: &Theme,
    ) {
        draw_card(canvas, card, theme);
        let left = card.left + CARD_PAD;
        let right = card.right - CARD_PAD;
        if streams.is_empty() {
            caption(
                canvas,
                t!("audio-mixer-nothing-playing"),
                left,
                card.top + 4.0 + APP_ROW_H / 2.0,
                theme,
            );
            return;
        }
        let scale = canvas.local_to_device_as_3x3().scale_x().abs().max(1.0);
        for (index, stream) in streams.iter().enumerate() {
            let top = card.top + 4.0 + index as f32 * APP_ROW_H;
            let cy = top + APP_ROW_H / 2.0;
            if index > 0 {
                canvas.draw_line(
                    Point::new(left, top),
                    Point::new(right, top),
                    &stroke(theme.hairline, 1.0),
                );
            }
            let icon = Rect::from_xywh(left, cy - APP_ICON / 2.0, APP_ICON, APP_ICON);
            draw_app_icon(canvas, icon, stream, scale, theme);

            // From the right: the picker, the volume, then the names.
            let picker = Rect::from_xywh(
                right - PICKER_W,
                cy - dropdown::HEIGHT / 2.0,
                PICKER_W,
                dropdown::HEIGHT,
            );
            let menu = Action::Mixer(MixerAction::OutputMenu(stream.id));
            let interaction = if self.menu_open == Some(menu) {
                DropdownInteraction::Open
            } else if self.pressed == Some(menu) {
                DropdownInteraction::Pressed
            } else {
                DropdownInteraction::Normal
            };
            dropdown::draw(
                canvas,
                picker,
                &self.picker_label(stream),
                interaction,
                theme,
            );
            self.targets.push((picker, menu));

            // The slider gives way first in a narrow window, so the app's
            // name keeps room to be read.
            let fixed = MUTE_W + 12.0 + READOUT_W + 2.0 * slider::KNOB_RADIUS;
            let spare = picker.left - 20.0 - fixed - (icon.right + 12.0 + MIN_NAME_W);
            let slider_w = spare.clamp(MIN_APP_SLIDER_W, APP_SLIDER_W);
            let volume_row = Rect::from_xywh(
                picker.left - 20.0 - fixed - slider_w,
                cy - 14.0,
                fixed + slider_w,
                28.0,
            );
            self.volume_controls(canvas, volume_row, stream.id, stream.volume.as_ref(), theme);

            let text_left = icon.right + 12.0;
            let text_w = (volume_row.left - 16.0 - text_left).max(0.0);
            let name_font = styles::BODY_EMPHASIZED.font();
            let sub_font = styles::SUBHEADLINE.font();
            let two_lines = stream.media.is_some();
            Label::new(ellipsize(&name_font, &stream.app, text_w))
                .with_style(styles::BODY_EMPHASIZED)
                .with_color(theme.text_primary)
                .centered_on(text_left, if two_lines { cy - 9.0 } else { cy })
                .render(canvas);
            if let Some(media) = &stream.media {
                Label::new(ellipsize(&sub_font, media, text_w))
                    .with_style(styles::SUBHEADLINE)
                    .with_color(theme.text_secondary)
                    .centered_on(text_left, cy + 10.0)
                    .render(canvas);
            }
        }
    }

    /// What a stream's output picker shows: its output, or the default's
    /// while it follows the default.
    fn picker_label(&self, stream: &Stream) -> String {
        let output = self.output_of(stream).map(|n| n.title().to_string());
        match (&stream.target, output) {
            (Some(_), Some(title)) => title,
            (None, Some(title)) => t_owned!("audio-mixer-default-output", name = title),
            (_, None) => t!("audio-mixer-follow-default").to_string(),
        }
    }

    pub(super) fn draw_calls(&mut self, canvas: &Canvas, card: Rect, theme: &Theme) {
        draw_card(canvas, card, theme);
        let left = card.left + CARD_PAD;
        let right = card.right - CARD_PAD;
        let calls = &self.routing.calls;
        let on = calls.lower_others;
        let switch = Rect::from_xywh(
            right - toggle::WIDTH,
            card.top + 28.0 - toggle::HEIGHT / 2.0,
            toggle::WIDTH,
            toggle::HEIGHT,
        );
        let action = Action::Mixer(MixerAction::CallsToggle);
        let interaction = if self.pressed == Some(action) {
            ToggleInteraction::Pressed
        } else {
            ToggleInteraction::Normal
        };
        toggle::draw(
            canvas,
            switch,
            toggle::knob_fraction_for(on),
            interaction,
            theme,
        );
        self.targets.push((switch, action));
        let font = styles::BODY.font();
        Label::new(ellipsize(
            &font,
            t!("audio-mixer-calls-lower"),
            switch.left - left - 12.0,
        ))
        .with_style(styles::BODY)
        .with_color(theme.text_primary)
        .centered_on(left, card.top + 28.0)
        .render(canvas);

        let cy = card.top + 70.0;
        let track = Rect::from_ltrb(
            left + slider::KNOB_RADIUS,
            cy - 10.0,
            (right - READOUT_W - slider::KNOB_RADIUS).min(left + 360.0),
            cy + 10.0,
        );
        let level = calls.fraction();
        let interaction = if !on {
            SliderInteraction::Disabled
        } else if matches!(self.mixer.drag, Some(MixerDrag::CallsLevel { .. })) {
            SliderInteraction::Pressed
        } else {
            SliderInteraction::Normal
        };
        slider::draw(canvas, track, level, 0.0, 1.0, None, interaction, theme);
        Label::new(t_owned!(
            "audio-effects-percent",
            value = calls.level.min(100)
        ))
        .with_style(styles::SUBHEADLINE)
        .with_color(if on {
            theme.text_secondary
        } else {
            theme.text_tertiary
        })
        .centered_on(track.right + slider::KNOB_RADIUS + 12.0, cy)
        .render(canvas);
        if on {
            self.targets.push((
                track.with_outset((slider::KNOB_RADIUS, 6.0)),
                Action::Mixer(MixerAction::CallsLevel),
            ));
        }
    }
}

/// An app's icon from the person's theme, or its initial in a circle.
fn draw_app_icon(canvas: &Canvas, rect: Rect, stream: &Stream, scale: f32, theme: &Theme) {
    let lower = stream.app.to_lowercase();
    let mut names: Vec<&str> = Vec::new();
    if let Some(icon) = &stream.icon {
        names.push(icon);
    }
    if let Some(binary) = &stream.binary {
        names.push(binary);
    }
    names.push(&lower);
    let px = (rect.width() * scale).round() as i32;
    if let Some(image) =
        otto_kit::icons::cached_icon_chain_at(&names, px, otto_kit::icons::FULL_COLOUR_SIZE)
    {
        otto_kit::icons::draw_icon(canvas, &image, rect, &Paint::default());
        return;
    }
    canvas.draw_circle(
        Point::new(rect.center_x(), rect.center_y()),
        rect.width() / 2.0,
        &fill(theme.fill_tertiary),
    );
    let initial: String = stream
        .app
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default();
    Label::new(initial)
        .with_style(styles::HEADLINE_EMPHASIZED)
        .with_color(theme.text_primary)
        .centered_at(rect.center_x(), rect.center_y())
        .render(canvas);
}
