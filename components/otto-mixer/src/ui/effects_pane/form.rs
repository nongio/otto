//! The New effect form: its kind, side and device.

use super::labels::{kind_about, kind_label, side_label};
use super::*;

impl Ui {
    pub(super) fn draw_new_form(&mut self, canvas: &Canvas, area: Rect, theme: &Theme) {
        let h = 44.0 + EffectKind::ALL.len() as f32 * FORM_KIND_H + 2.0 * FORM_ROW_H + 64.0;
        let card = Rect::from_xywh(area.left, area.top, area.width().min(620.0), h);
        let rr = RRect::new_rect_xy(card, 12.0, 12.0);
        canvas.draw_rrect(rr, &fill(graph_view::card_ground(theme)));
        canvas.draw_rrect(rr, &stroke(theme.hairline, 1.0));
        let left = card.left + 20.0;
        let inner_right = card.right - 20.0;
        card_heading(
            canvas,
            t!("audio-effects-new-heading"),
            left,
            card.top + 22.0,
            theme,
        );

        // The kinds, each with what it does or what it is missing.
        let mut y = card.top + 40.0;
        let supported = self.effects.supported.clone();
        for (kind, support) in supported {
            let row = Rect::from_xywh(left - 8.0, y, inner_right - left + 16.0, FORM_KIND_H - 4.0);
            let chosen = self.effects.form_kind == kind;
            let ready = support == Support::Ready;
            if chosen {
                let a = theme.accent;
                canvas.draw_rrect(
                    RRect::new_rect_xy(row, 8.0, 8.0),
                    &fill(Color::from_argb(0x1c, a.r(), a.g(), a.b())),
                );
            }
            let c = Point::new(row.left + 16.0, row.center_y());
            if chosen {
                canvas.draw_circle(c, 7.0, &fill(theme.accent));
                canvas.draw_circle(c, 2.6, &fill(Color::WHITE));
            } else {
                canvas.draw_circle(c, 7.0, &stroke(theme.fill_secondary, 1.5));
            }
            let ink = if ready {
                theme.text_primary
            } else {
                theme.text_tertiary
            };
            Label::new(kind_label(kind))
                .with_style(styles::SUBHEADLINE_EMPHASIZED)
                .with_color(ink)
                .centered_on(row.left + 34.0, row.top + 13.0)
                .render(canvas);
            let about = match &support {
                Support::Ready => kind_about(kind).to_string(),
                Support::Missing { package, .. } => {
                    t_owned!("audio-effects-missing", package = *package)
                }
            };
            let font = styles::SUBHEADLINE.font();
            Label::new(ellipsize(&font, &about, row.width() - 44.0))
                .with_style(styles::SUBHEADLINE)
                .with_color(if ready {
                    theme.text_secondary
                } else {
                    theme.accent_red
                })
                .centered_on(row.left + 34.0, row.top + 30.0)
                .render(canvas);
            if ready {
                self.targets
                    .push((row, Action::Effect(EffectAction::FormKind(kind))));
            }
            y += FORM_KIND_H;
        }

        let label_font = styles::BODY.font();
        let row_label = |canvas: &Canvas, text: &str, cy: f32| {
            Label::new(ellipsize(&label_font, text, FORM_LABEL_W - 8.0))
                .with_style(styles::BODY)
                .with_color(theme.text_secondary)
                .centered_on(left, cy)
                .render(canvas);
        };
        let control_left = left + FORM_LABEL_W;
        let control_w = (inner_right - control_left).min(360.0);

        // Output or input; noise suppression and voice cleanup are for
        // inputs only.
        let cy = y + FORM_ROW_H / 2.0;
        row_label(canvas, t!("audio-effects-side"), cy);
        let sides = [EffectSide::Output, EffectSide::Input];
        let labels: Vec<String> = sides.iter().map(|s| side_label(*s).to_string()).collect();
        let chosen = sides
            .iter()
            .position(|s| *s == self.effects.form_side)
            .unwrap_or(0);
        let track = Rect::from_xywh(
            control_left,
            cy - segmented::HEIGHT / 2.0,
            control_w,
            segmented::HEIGHT,
        );
        self.segments(
            canvas,
            track,
            &labels,
            chosen,
            &sides.map(|s| Action::Effect(EffectAction::FormSide(s))),
            theme,
        );
        y += FORM_ROW_H;

        // The device it sits on.
        let cy = y + FORM_ROW_H / 2.0;
        row_label(canvas, t!("audio-effects-device"), cy);
        let device = self.form_device();
        let text = device.as_deref().map_or_else(
            || t!("audio-effects-no-device").to_string(),
            |name| self.node_title(name),
        );
        let text = format!(
            "{}  ▾",
            ellipsize(&styles::BODY.font(), &text, control_w - 40.0)
        );
        let field = Rect::from_xywh(
            control_left,
            cy - push_button::HEIGHT / 2.0,
            control_w,
            push_button::HEIGHT,
        );
        self.button(
            canvas,
            field,
            &text,
            Action::Effect(EffectAction::FormDeviceMenu),
            true,
            theme,
        );

        // Add, and Cancel when there is an effect to go back to.
        let add = t!("audio-effects-add");
        let w = push_button::width(add);
        let button = Rect::from_xywh(
            inner_right - w,
            card.bottom - 20.0 - push_button::HEIGHT,
            w,
            push_button::HEIGHT,
        );
        let ready = device.is_some() && support(self.effects.form_kind) == Support::Ready;
        self.role_button(
            canvas,
            button,
            add,
            Action::Effect(EffectAction::Create),
            ready,
            ButtonRole::Default,
            theme,
        );
        if !self.routing.effects().is_empty() {
            let cancel = t!("audio-effects-cancel");
            let cw = push_button::width(cancel);
            self.button(
                canvas,
                Rect::from_xywh(button.left - 8.0 - cw, button.top, cw, push_button::HEIGHT),
                cancel,
                Action::Effect(EffectAction::CancelNew),
                true,
                theme,
            );
        }
    }

    /// The devices a new effect of the chosen side can sit on, by
    /// `node.name`: the default first, then the rest by name.
    pub(super) fn device_choices(&self) -> Vec<String> {
        let side = self.effects.form_side;
        let endpoint = match side {
            EffectSide::Output => Endpoint::Output,
            EffectSide::Input => Endpoint::Input,
        };
        let default = self.graph.default_name(endpoint).map(str::to_string);
        let mut nodes: Vec<(String, String)> = self
            .graph
            .nodes()
            .filter(|n| match side {
                EffectSide::Output => n.media_class() == "Audio/Sink",
                EffectSide::Input => n.media_class().starts_with("Audio/Source"),
            })
            .map(|n| (n.title().to_string(), n.name().to_string()))
            .filter(|(_, name)| !name.is_empty())
            .collect();
        nodes.sort();
        let mut names: Vec<String> = nodes.into_iter().map(|(_, name)| name).collect();
        if let Some(default) = default {
            if let Some(at) = names.iter().position(|n| *n == default) {
                let first = names.remove(at);
                names.insert(0, first);
            }
        }
        names
    }

    /// The device the form will use: the one picked, else the default.
    pub(super) fn form_device(&self) -> Option<String> {
        let choices = self.device_choices();
        self.effects
            .form_device
            .clone()
            .filter(|d| choices.contains(d))
            .or_else(|| choices.into_iter().next())
    }
}
