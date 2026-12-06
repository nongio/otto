//! The section's pop-ups, presses, drags, scrolls and actions.

use super::*;

impl Ui {
    /// Open the output picker `action` asks for; `false` when it asks for
    /// none.
    pub(in crate::ui) fn open_mixer_menu(
        &mut self,
        action: Action,
        rect: Rect,
        serial: u32,
    ) -> bool {
        let Action::Mixer(MixerAction::OutputMenu(id)) = action else {
            return false;
        };
        let Some(stream) = self
            .graph
            .streams(Endpoint::Output)
            .into_iter()
            .find(|s| s.id == id)
        else {
            return true;
        };
        let outputs = self.mixer_devices(Endpoint::Output);
        let current = self.output_of(&stream).map(|n| n.id);
        let mut options = vec![t!("audio-mixer-follow-default").to_string()];
        let mut choices = vec![Action::Mixer(MixerAction::Move {
            stream: id,
            to: None,
        })];
        let mut selected = stream.target.is_none().then_some(0);
        for output in &outputs {
            if stream.target.is_some() && current == Some(output.id) {
                selected = Some(options.len());
            }
            options.push(output.title.clone());
            choices.push(Action::Mixer(MixerAction::Move {
                stream: id,
                to: Some(output.id),
            }));
        }
        let always = t_owned!("audio-mixer-always-here", app = stream.app.clone());
        let ruled = self.routing.rule(&stream.app).is_some();
        options.push(if ruled {
            format!("✓ {always}")
        } else {
            always
        });
        choices.push(Action::Mixer(MixerAction::AlwaysHere(id)));
        self.menu_choices = choices;
        self.menu_open = Some(action);
        self.menu_request = Some(MenuRequest {
            rect,
            serial,
            options,
            selected,
        });
        true
    }

    /// Start a slider drag for `action` pressed at `p`; `false` for a
    /// control that acts on release instead.
    pub(in crate::ui) fn press_mixer(&mut self, action: Action, rect: Rect, p: Point) -> bool {
        let track = rect.with_inset((slider::KNOB_RADIUS, 6.0));
        let drag = match action {
            Action::Mixer(MixerAction::Volume(node)) => MixerDrag::Volume { node, track },
            Action::Mixer(MixerAction::CallsLevel) => MixerDrag::CallsLevel { track },
            _ => return false,
        };
        self.mixer.drag = Some(drag);
        self.drag_mixer(p);
        true
    }

    /// Follow a slider drag of this section; `false` when there is none.
    pub(in crate::ui) fn drag_mixer(&mut self, p: Point) -> bool {
        match self.mixer.drag {
            Some(MixerDrag::Volume { node, track }) => {
                let value = slider::value_at(track, 0.0, 1.0, None, p.x);
                self.set_node_volume(node, value);
                true
            }
            Some(MixerDrag::CallsLevel { track }) => {
                let value = slider::value_at(track, 0.0, 1.0, Some(0.05), p.x);
                self.routing.calls.level = (value * 100.0).round() as u32;
                self.mixer.unsaved = true;
                true
            }
            None => false,
        }
    }

    /// End a slider drag of this section; `true` when one ended.
    pub(in crate::ui) fn release_mixer(&mut self) -> bool {
        if self.mixer.drag.take().is_none() {
            return false;
        }
        if std::mem::take(&mut self.mixer.unsaved) {
            self.save_routing_file();
        }
        true
    }

    /// Scroll over the section: a volume slider steps, anything else
    /// scrolls the cards.
    pub(in crate::ui) fn scroll_mixer(
        &mut self,
        p: Point,
        dy: f32,
        discrete: bool,
        stop: bool,
    ) -> bool {
        if let Some(Action::Mixer(MixerAction::Volume(node))) = self.target_at(p) {
            if stop {
                return false;
            }
            let current = self.graph.volume(node).map_or(0.0, Volume::linear);
            // A wheel notch steps 5 %, as the top bar's indicator does.
            let step = if discrete {
                0.05 * dy.signum()
            } else {
                dy / 400.0
            };
            self.set_node_volume(node, (current - step).clamp(0.0, 1.0));
            return true;
        }
        if !self.mixer_viewport().contains(p) {
            return false;
        }
        if stop {
            self.mixer.scroll.on_wheel_end();
            return true;
        }
        if discrete {
            self.mixer.scroll.on_wheel_discrete(dy)
        } else {
            self.mixer.scroll.on_wheel(dy)
        }
    }

    fn set_node_volume(&mut self, node: u32, value: f32) {
        let current = self.graph.volume(node).map(Volume::linear);
        if current.is_some_and(|c| (c - value).abs() < LIVE_TOLERANCE / 4.0) {
            return;
        }
        self.mixer.live = Some((node, value));
        self.connection.set_volume(node, value);
    }

    /// Forget a value asked for once the server reports one.
    pub(in crate::ui) fn settle_mixer(&mut self, node: u32) {
        if self.mixer.drag.is_none() && self.mixer.live.is_some_and(|(n, _)| n == node) {
            self.mixer.live = None;
        }
    }

    pub(in crate::ui) fn run_mixer(&mut self, action: MixerAction) {
        match action {
            MixerAction::Default(id) => {
                let Some(node) = self.graph.node(id) else {
                    return;
                };
                let endpoint = if Endpoint::Output.matches(node) {
                    Endpoint::Output
                } else {
                    Endpoint::Input
                };
                self.connection.set_default(endpoint, node.name());
            }
            MixerAction::Mute(id) => {
                let muted = self.graph.volume(id).is_some_and(|v| v.mute);
                self.connection.set_mute(id, !muted);
            }
            MixerAction::Move { stream, to } => self.move_stream(stream, to),
            MixerAction::AlwaysHere(id) => {
                let Some(stream) = self
                    .graph
                    .streams(Endpoint::Output)
                    .into_iter()
                    .find(|s| s.id == id)
                else {
                    return;
                };
                let changed = if self.routing.rule(&stream.app).is_some() {
                    self.routing.remove_rule(&stream.app)
                } else {
                    let output = stream
                        .target
                        .as_ref()
                        .and_then(|_| self.output_of(&stream))
                        .map(|n| n.name().to_string());
                    self.routing.set_rule(&stream.app, output)
                };
                if changed {
                    self.save_routing_file();
                }
            }
            MixerAction::CallsToggle => {
                self.routing.calls.lower_others = !self.routing.calls.lower_others;
                self.save_routing_file();
            }
            // Dragged, or opened on the press.
            MixerAction::Volume(_) | MixerAction::CallsLevel | MixerAction::OutputMenu(_) => {}
        }
    }

    /// Move `stream` onto output node `to` now, through the tuning on it,
    /// or back to following the default. An app with a rule keeps its rule
    /// in step, so the tick in the picker stays true.
    fn move_stream(&mut self, stream: u32, to: Option<u32>) {
        let output = to
            .and_then(|id| self.graph.node(id))
            .map(|n| n.name().to_string());
        let target = output
            .as_deref()
            .map(|name| self.routing.output_entry(name));
        self.connection.set_target(stream, target.as_deref());
        let app = self
            .graph
            .streams(Endpoint::Output)
            .into_iter()
            .find(|s| s.id == stream)
            .map(|s| s.app);
        if let Some(app) = app {
            if self.routing.rule(&app).is_some() && self.routing.set_rule(&app, output) {
                self.save_routing_file();
            }
        }
    }
}
