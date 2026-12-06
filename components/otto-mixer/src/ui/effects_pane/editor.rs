//! The editor of the shown effect: its header, the chain line, the
//! parameter sliders and the bands that say what is missing.

use super::hints::{draw_hint, hint_lines, row_height};
use super::labels::{about_effect, file_name, param_hint, param_label, param_text};
use super::levels::levels_height;
use super::*;

impl Ui {
    pub(super) fn draw_editor(
        &mut self,
        canvas: &Canvas,
        area: Rect,
        effect: &Effect,
        theme: &Theme,
    ) {
        // The title, and the controls on its right, from the right edge in.
        let cy = area.top + 14.0;
        let mut right = area.right;
        let remove = t!("audio-effects-remove");
        let w = push_button::width(remove);
        right -= w;
        self.button(
            canvas,
            Rect::from_xywh(
                right,
                cy - push_button::HEIGHT / 2.0,
                w,
                push_button::HEIGHT,
            ),
            remove,
            Action::Effect(EffectAction::Remove),
            true,
            theme,
        );
        right -= 20.0 + toggle::WIDTH;
        let switch = Rect::from_xywh(
            right,
            cy - toggle::HEIGHT / 2.0,
            toggle::WIDTH,
            toggle::HEIGHT,
        );
        toggle::draw(
            canvas,
            switch,
            toggle::knob_fraction_for(effect.enabled),
            ToggleInteraction::Normal,
            theme,
        );
        let on = t!("audio-effects-on");
        let on_w = styles::SUBHEADLINE.font().measure_str(on, None).0;
        Label::new(on)
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_primary)
            .centered_on(right - 8.0 - on_w, cy)
            .render(canvas);
        self.targets.push((
            Rect::from_ltrb(right - 8.0 - on_w, switch.top, switch.right, switch.bottom),
            Action::Effect(EffectAction::Toggle),
        ));
        right -= 8.0 + on_w + 20.0;
        if effect.kind == EffectKind::Equaliser {
            let import = t!("audio-effects-import");
            let w = push_button::width(import);
            right -= w;
            self.button(
                canvas,
                Rect::from_xywh(
                    right,
                    cy - push_button::HEIGHT / 2.0,
                    w,
                    push_button::HEIGHT,
                ),
                import,
                Action::Effect(EffectAction::Import),
                true,
                theme,
            );
            let preset = effect
                .preset
                .clone()
                .unwrap_or_else(|| t!("audio-effects-preset-custom").to_string());
            let font = styles::BODY.font();
            let preset = ellipsize(&font, &preset, 160.0);
            let w = push_button::width(&format!("{preset}  ▾"));
            right -= 8.0 + w;
            self.button(
                canvas,
                Rect::from_xywh(
                    right,
                    cy - push_button::HEIGHT / 2.0,
                    w,
                    push_button::HEIGHT,
                ),
                &format!("{preset}  ▾"),
                Action::Effect(EffectAction::PresetMenu),
                true,
                theme,
            );
            right -= 12.0;
        }
        if effect.kind == EffectKind::SpeakerCorrection {
            let import = t!("audio-effects-import-easyeffects");
            let w = push_button::width(import);
            right -= w;
            self.button(
                canvas,
                Rect::from_xywh(
                    right,
                    cy - push_button::HEIGHT / 2.0,
                    w,
                    push_button::HEIGHT,
                ),
                import,
                Action::Effect(EffectAction::ImportPreset),
                true,
                theme,
            );
            right -= 12.0;
        }
        let font = styles::TITLE_2_EMPHASIZED.font();
        Label::new(ellipsize(
            &font,
            &effect.name,
            (right - area.left - 12.0).max(40.0),
        ))
        .with_style(styles::TITLE_2_EMPHASIZED)
        .with_color(theme.text_primary)
        .centered_on(area.left, cy)
        .render(canvas);

        let mut y = area.top + 40.0;
        self.draw_chain(
            canvas,
            Point::new(area.left, y + STEP_H / 2.0),
            area.right,
            effect,
            theme,
        );
        y += STEP_H + 18.0;

        if let Support::Missing { package, .. } = support(effect.kind) {
            let band = Rect::from_ltrb(area.left, y, area.right, y + NOTICE_H);
            draw_missing(
                canvas,
                band,
                &t_owned!("audio-effects-missing-made", package = package),
                theme,
            );
            y += NOTICE_H + 16.0;
        }

        if effect.kind == EffectKind::SpeakerCorrection && !self.effects.previewing {
            let gone = effect.impulse_path().filter(|path| !path.is_file());
            if let Some(path) = gone {
                let file = file_name(&path.to_string_lossy());
                let band = Rect::from_ltrb(area.left, y, area.right, y + NOTICE_H);
                draw_missing(
                    canvas,
                    band,
                    &t_owned!("audio-effects-impulse-gone", file = file),
                    theme,
                );
                y += NOTICE_H + 16.0;
            }
        }

        if effect.side == EffectSide::Input && effect.is_placed() {
            let height = levels_height(area.width(), effect.enabled);
            let card = Rect::from_xywh(area.left, y, area.width(), height);
            self.draw_input_levels(canvas, card, effect, theme);
            y = card.bottom + 16.0;
        }

        let rest = Rect::from_ltrb(area.left, y, area.right, area.bottom);
        match effect.kind {
            EffectKind::Equaliser => self.draw_equaliser(canvas, rest, effect, theme),
            EffectKind::SpeakerCorrection => self.draw_speaker(canvas, rest, effect, theme),
            _ => self.draw_params(canvas, rest, effect, theme),
        }
    }

    /// One parameter's slider on `track` and its readout after it. An
    /// inactive one is drawn but takes no presses.
    #[expect(clippy::too_many_arguments, reason = "one call shape for every slider")]
    pub(super) fn param_slider(
        &mut self,
        canvas: &Canvas,
        track: Rect,
        index: usize,
        spec: &ParamSpec,
        effect: &Effect,
        active: bool,
        pressed: bool,
        theme: &Theme,
    ) {
        let value = effect.param(spec);
        let interaction = if pressed {
            SliderInteraction::Pressed
        } else {
            SliderInteraction::Normal
        };
        if !active {
            canvas.save_layer_alpha(None, 0x66);
        }
        slider::draw(
            canvas,
            track,
            value,
            spec.min,
            spec.max,
            None,
            interaction,
            theme,
        );
        if !active {
            canvas.restore();
        }
        Label::new(param_text(spec, value))
            .with_style(styles::SUBHEADLINE)
            .with_color(if active {
                theme.text_secondary
            } else {
                theme.text_tertiary
            })
            .centered_on(track.right + 16.0, track.center_y())
            .render(canvas);
        if active {
            self.targets.push((
                track.with_outset((slider::KNOB_RADIUS, 6.0)),
                Action::Effect(EffectAction::Param(index)),
            ));
        }
    }

    /// The chain the effect is part of, as the sound flows: the apps on it,
    /// the effect, then the effects and the device it plays on; reversed for
    /// an input.
    fn draw_chain(
        &mut self,
        canvas: &Canvas,
        start: Point,
        right: f32,
        effect: &Effect,
        theme: &Theme,
    ) {
        let mut steps: Vec<(String, Step)> = Vec::new();
        let apps = self.apps_on(effect);
        if apps.is_empty() {
            steps.push((t!("audio-effects-chain-no-apps").to_string(), Step::App));
        } else {
            steps.extend(apps.into_iter().map(|a| (a, Step::App)));
        }
        steps.push((effect.name.clone(), Step::This));
        let mut device = effect.device.clone();
        // Bounded, so a hand-edited file that loops cannot hang the window.
        for _ in 0..8 {
            match self.effect_named(&device) {
                Some(under) => {
                    steps.push((under.name.clone(), Step::Other));
                    device.clone_from(&under.device);
                }
                None => {
                    steps.push((self.node_title(&device), Step::Other));
                    break;
                }
            }
        }
        if effect.side == EffectSide::Input {
            steps.reverse();
        }

        let font = styles::SUBHEADLINE.font();
        let mut x = start.x;
        let mut previous: Option<Step> = None;
        for (text, step) in &steps {
            match previous {
                // Apps side by side, not one after the other.
                Some(Step::App) if *step == Step::App => x += 6.0,
                Some(_) => {
                    if x + 26.0 > right {
                        break;
                    }
                    draw_arrow(canvas, Point::new(x + 4.0, start.y), x + 22.0, theme);
                    x += 26.0;
                }
                None => {}
            }
            previous = Some(*step);
            let own = *step == Step::This;
            let text = ellipsize(&font, text, 180.0);
            let w = font.measure_str(&text, None).0 + 16.0;
            if x + w > right {
                break;
            }
            let chip = Rect::from_xywh(x, start.y - STEP_H / 2.0, w, STEP_H);
            let rr = RRect::new_rect_xy(chip, 6.0, 6.0);
            let (ground, ink) = if own {
                (theme.accent, Color::WHITE)
            } else {
                (theme.fill_quaternary, theme.text_primary)
            };
            canvas.draw_rrect(rr, &fill(ground));
            Label::new(text)
                .with_style(if own {
                    styles::SUBHEADLINE_EMPHASIZED
                } else {
                    styles::SUBHEADLINE
                })
                .with_color(ink)
                .centered_at(chip.center_x(), chip.center_y())
                .render(canvas);
            x += w;
        }
    }

    /// The apps whose streams go through `effect` now, at most three.
    fn apps_on(&self, effect: &Effect) -> Vec<String> {
        let name = effect.node_name();
        let Some(node) = self.graph.nodes().find(|n| n.name() == name) else {
            return Vec::new();
        };
        let mut apps: Vec<String> = Vec::new();
        for link in self.graph.links() {
            let other = match effect.side {
                EffectSide::Output if link.input_node == node.id => link.output_node,
                EffectSide::Input if link.output_node == node.id => link.input_node,
                _ => continue,
            };
            let Some(stream) = self.graph.node(other) else {
                continue;
            };
            // A filter's own stream, or a level meter: no app.
            if !stream.is_stream()
                || stream.prop("node.link-group").is_some()
                || stream.prop("stream.monitor") == Some("true")
            {
                continue;
            }
            let app = stream.app().unwrap_or_else(|| stream.title()).to_string();
            if !apps.contains(&app) {
                apps.push(app);
            }
        }
        apps.truncate(3);
        apps
    }

    fn draw_params(&mut self, canvas: &Canvas, area: Rect, effect: &Effect, theme: &Theme) {
        let specs = effect.kind.params();
        let hint_w = area.width() - 36.0;
        let hints: Vec<Vec<String>> = specs
            .iter()
            .map(|spec| hint_lines(param_hint(effect.kind, spec), hint_w))
            .collect();
        let h = 20.0 + hints.iter().map(|lines| row_height(lines)).sum::<f32>();
        let card = Rect::from_xywh(area.left, area.top, area.width(), h);
        let rr = RRect::new_rect_xy(card, 12.0, 12.0);
        canvas.draw_rrect(rr, &fill(graph_view::card_ground(theme)));
        canvas.draw_rrect(rr, &stroke(theme.hairline, 1.0));
        let label_w = 170.0;
        let dragging = match self.effects.drag {
            Some(EffectDrag::Param { index, .. }) => Some(index),
            _ => None,
        };
        let mut top = card.top + 10.0;
        for (index, spec) in specs.iter().enumerate() {
            let cy = top + PARAM_ROW_H / 2.0;
            let font = styles::SUBHEADLINE.font();
            Label::new(ellipsize(
                &font,
                param_label(effect.kind, spec),
                label_w - 12.0,
            ))
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_primary)
            .centered_on(card.left + 18.0, cy)
            .render(canvas);
            if spec.unit == Unit::Switch {
                let switch = Rect::from_xywh(
                    card.left + 18.0 + label_w,
                    cy - toggle::HEIGHT / 2.0,
                    toggle::WIDTH,
                    toggle::HEIGHT,
                );
                toggle::draw(
                    canvas,
                    switch,
                    toggle::knob_fraction_for(effect.switch(spec)),
                    ToggleInteraction::Normal,
                    theme,
                );
                self.targets
                    .push((switch, Action::Effect(EffectAction::Switch(index))));
            } else {
                let track = Rect::from_ltrb(
                    card.left + 18.0 + label_w,
                    cy - slider::KNOB_RADIUS,
                    card.right - 18.0 - PARAM_READOUT_W,
                    cy + slider::KNOB_RADIUS,
                );
                self.param_slider(
                    canvas,
                    track,
                    index,
                    spec,
                    effect,
                    true,
                    dragging == Some(index),
                    theme,
                );
            }
            draw_hint(canvas, card.left + 18.0, top, &hints[index], theme);
            top += row_height(&hints[index]);
            if index + 1 < specs.len() {
                let y = top;
                canvas.draw_line(
                    Point::new(card.left + 18.0, y),
                    Point::new(card.right - 18.0, y),
                    &stroke(theme.hairline, 1.0),
                );
            }
        }
        let font = styles::SUBHEADLINE.font();
        let mut y = card.bottom + 20.0;
        if let Some(about) = about_effect(effect.kind) {
            for line in wrap(&font, about, area.width(), 3) {
                Label::new(line)
                    .with_style(styles::SUBHEADLINE)
                    .with_color(theme.text_secondary)
                    .centered_on(area.left, y)
                    .render(canvas);
                y += TEXT_LINE_H;
            }
        }
    }
}

/// A band saying what is missing, without a button.
pub(in crate::ui) fn draw_missing(canvas: &Canvas, band: Rect, text: &str, theme: &Theme) {
    let tint = theme.accent_red;
    canvas.draw_rrect(
        RRect::new_rect_xy(band, 10.0, 10.0),
        &fill(Color::from_argb(0x26, tint.r(), tint.g(), tint.b())),
    );
    let font = styles::SUBHEADLINE.font();
    Label::new(ellipsize(&font, text, band.width() - 32.0))
        .with_style(styles::SUBHEADLINE)
        .with_color(theme.text_primary)
        .centered_on(band.left + 16.0, band.center_y())
        .render(canvas);
}

/// The arrow between two steps of the chain line, from `from` to `to_x`.
pub(in crate::ui) fn draw_arrow(canvas: &Canvas, from: Point, to_x: f32, theme: &Theme) {
    let mut paint = stroke(theme.text_tertiary, 1.4);
    paint.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    paint.set_stroke_join(otto_kit::skia::paint::Join::Round);
    canvas.draw_line(from, Point::new(to_x, from.y), &paint);
    let mut head = PathBuilder::new();
    head.move_to((to_x - 3.5, from.y - 3.5));
    head.line_to((to_x, from.y));
    head.line_to((to_x - 3.5, from.y + 3.5));
    canvas.draw_path(&head.detach(), &paint);
}
