//! The list of effects beside the editor, by the device each sits on.

use super::labels::kind_label;
use super::*;

impl Ui {
    pub(super) fn draw_effect_list(&mut self, canvas: &Canvas, list: Rect, theme: &Theme) {
        canvas.draw_rect(list, &fill(panel_ground(theme)));
        canvas.draw_line(
            Point::new(list.right, list.top),
            Point::new(list.right, list.bottom),
            &stroke(theme.hairline, 1.0),
        );
        let shown = (!self.effects.creating)
            .then(|| self.shown_effect().map(|e| e.id))
            .flatten();
        let effects = self.routing.effects().to_vec();
        let left = list.left + 12.0;
        let width = list.width() - 24.0;
        let mut y = list.top + 16.0;
        for (side, heading) in [
            (EffectSide::Output, t!("audio-effects-outputs")),
            (EffectSide::Input, t!("audio-effects-inputs")),
        ] {
            card_heading(canvas, heading, left + 12.0, y + 8.0, theme);
            y += 22.0;
            let mut any = false;
            for (index, effect) in effects.iter().enumerate().filter(|(_, e)| e.side == side) {
                any = true;
                let item = Rect::from_xywh(left, y, width, ITEM_H);
                let selected = shown.as_deref() == Some(effect.id.as_str());
                if selected {
                    let rr = RRect::new_rect_xy(item, 10.0, 10.0);
                    let a = theme.accent;
                    canvas.draw_rrect(rr, &fill(Color::from_argb(0x22, a.r(), a.g(), a.b())));
                    canvas.draw_rrect(
                        rr,
                        &stroke(Color::from_argb(0x66, a.r(), a.g(), a.b()), 1.0),
                    );
                }
                let font = styles::SUBHEADLINE_EMPHASIZED.font();
                Label::new(ellipsize(&font, &effect.name, width - 24.0))
                    .with_style(styles::SUBHEADLINE_EMPHASIZED)
                    .with_color(theme.text_primary)
                    .centered_on(item.left + 12.0, item.top + 17.0)
                    .render(canvas);
                let font = styles::SUBHEADLINE.font();
                Label::new(ellipsize(&font, &self.effect_caption(effect), width - 24.0))
                    .with_style(styles::SUBHEADLINE)
                    .with_color(theme.text_secondary)
                    .centered_on(item.left + 12.0, item.top + 35.0)
                    .render(canvas);
                self.targets
                    .push((item, Action::Effect(EffectAction::Select(index))));
                y += ITEM_H + 4.0;
            }
            if !any {
                Label::new(t!("audio-effects-none"))
                    .with_style(styles::SUBHEADLINE)
                    .with_color(theme.text_tertiary)
                    .centered_on(left + 12.0, y + 10.0)
                    .render(canvas);
                y += 24.0;
            }
            y += 14.0;
        }

        let label = t!("audio-effects-new");
        let button = Rect::from_xywh(
            left,
            list.bottom - 16.0 - push_button::HEIGHT,
            width,
            push_button::HEIGHT,
        );
        self.button(
            canvas,
            button,
            label,
            Action::Effect(EffectAction::New),
            !self.effects.creating,
            theme,
        );
    }

    /// An effect's kind and where it sits, as the list shows it.
    fn effect_caption(&self, effect: &Effect) -> String {
        let place = match self.effect_named(&effect.device) {
            Some(under) => t_owned!("audio-effects-after", name = under.name.clone()),
            None if !effect.is_placed() => t!("audio-effects-not-in-use").to_string(),
            None => self.node_title(&effect.device),
        };
        let caption = t_owned!(
            "audio-effects-caption",
            kind = kind_label(effect.kind),
            place = place
        );
        if effect.enabled {
            caption
        } else {
            t_owned!("audio-effects-caption-off", caption = caption)
        }
    }

    /// The effect whose node is called `name`.
    pub(super) fn effect_named(&self, name: &str) -> Option<&Effect> {
        name.strip_prefix(EFFECT_PREFIX)
            .and_then(|id| self.routing.effect(id))
    }

    /// What a node called `name` is shown as, whether it exists now or not.
    pub(super) fn node_title(&self, name: &str) -> String {
        if let Some(effect) = self.effect_named(name) {
            return effect.name.clone();
        }
        self.graph
            .nodes()
            .find(|n| n.name() == name)
            .map_or_else(|| name.to_string(), |n| n.title().to_string())
    }
}
