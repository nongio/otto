//! The section's pop-ups, presses, drags, scrolls and actions.

use super::labels::{band_label, kind_label};
use super::plot::{db_at, field_value, freq_at, new_band, scrubbed, set_field};
use super::*;

impl Ui {
    /// Open the pop-up `action` asks for; `false` when it asks for none.
    pub(in crate::ui) fn open_effect_menu(
        &mut self,
        action: Action,
        rect: Rect,
        serial: u32,
    ) -> bool {
        let Action::Effect(effect_action) = action else {
            return false;
        };
        let (options, choices, selected): (Vec<String>, Vec<Action>, Option<usize>) =
            match effect_action {
                EffectAction::FormDeviceMenu => {
                    let names = self.device_choices();
                    let current = self.form_device();
                    let selected = names.iter().position(|n| Some(n) == current.as_ref());
                    let options = names.iter().map(|n| self.node_title(n)).collect();
                    let choices = (0..names.len())
                        .map(|i| Action::Effect(EffectAction::FormDevice(i)))
                        .collect();
                    self.effects.device_choices = names;
                    (options, choices, selected)
                }
                EffectAction::PresetMenu => (
                    vec![
                        t!("audio-effects-preset-flat").to_string(),
                        t!("audio-effects-preset-import").to_string(),
                    ],
                    vec![
                        Action::Effect(EffectAction::Flat),
                        Action::Effect(EffectAction::Import),
                    ],
                    None,
                ),
                EffectAction::BandTypeMenu(band) => {
                    let current = self
                        .shown_effect()
                        .and_then(|e| e.bands.get(band).map(|b| b.kind));
                    (
                        BandType::ALL
                            .iter()
                            .map(|t| band_label(*t).to_string())
                            .collect(),
                        BandType::ALL
                            .iter()
                            .map(|t| Action::Effect(EffectAction::BandType(band, *t)))
                            .collect(),
                        BandType::ALL.iter().position(|t| Some(*t) == current),
                    )
                }
                _ => return false,
            };
        if options.is_empty() {
            return true;
        }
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

    /// Start a drag for `action` pressed at `p`; `false` for a control that
    /// acts on release instead.
    pub(in crate::ui) fn press_effect(&mut self, action: Action, rect: Rect, p: Point) -> bool {
        let Action::Effect(action) = action else {
            return false;
        };
        let Some(effect) = self.shown_effect() else {
            return false;
        };
        match action {
            EffectAction::Point(band) => {
                self.effects.band = Some(band);
                self.effects.drag = Some(EffectDrag::Point(band));
                true
            }
            EffectAction::Scrub(band, field) => {
                let start = match field {
                    Field::Preamp => effect.preamp,
                    _ => {
                        let Some(b) = effect.bands.get(band) else {
                            return false;
                        };
                        self.effects.band = Some(band);
                        match field {
                            Field::Freq => b.freq,
                            Field::Gain => b.gain,
                            _ => b.q,
                        }
                    }
                };
                self.effects.drag = Some(EffectDrag::Scrub {
                    band,
                    field,
                    from_x: p.x,
                    start,
                });
                AppContext::set_cursor_shape(CursorShape::EwResize);
                true
            }
            EffectAction::Param(index) => {
                let track = rect.with_inset((slider::KNOB_RADIUS, 6.0));
                self.effects.drag = Some(EffectDrag::Param { index, track });
                self.drag_effect(p);
                true
            }
            _ => false,
        }
    }

    /// Follow a drag of this section; `false` when there is none.
    pub(in crate::ui) fn drag_effect(&mut self, p: Point) -> bool {
        let Some(drag) = self.effects.drag else {
            return false;
        };
        let Some(effect) = self.shown_effect() else {
            return false;
        };
        let id = effect.id.clone();
        match drag {
            EffectDrag::Point(band) => {
                let plot = self.effects.plot;
                let freq = freq_at(plot, p.x.clamp(plot.left, plot.right));
                let gain = db_at(plot, self.effects.range, p.y.clamp(plot.top, plot.bottom));
                self.change_effect(&id, true, |e| {
                    if let Some(b) = e.bands.get_mut(band) {
                        b.freq = freq;
                        if b.kind.has_gain() {
                            b.gain = (gain * 10.0).round() / 10.0;
                        }
                    }
                    e.preset = None;
                });
            }
            EffectDrag::Scrub {
                band,
                field,
                from_x,
                start,
            } => {
                let dx = p.x - from_x;
                self.change_effect(&id, true, |e| {
                    set_field(e, band, field, scrubbed(field, start, dx))
                });
            }
            EffectDrag::Param { index, track } => {
                let Some(spec) = effect.kind.params().get(index).copied() else {
                    return false;
                };
                let value = slider::value_at(track, spec.min, spec.max, None, p.x);
                self.change_effect(&id, true, |e| {
                    e.params.insert(spec.key.to_string(), value);
                });
            }
        }
        true
    }

    /// End a drag of this section; `true` when one ended.
    pub(in crate::ui) fn release_effect(&mut self) -> bool {
        let Some(drag) = self.effects.drag.take() else {
            return false;
        };
        if matches!(drag, EffectDrag::Scrub { .. }) {
            AppContext::set_cursor_shape(CursorShape::Default);
        }
        self.flush_effects();
        true
    }

    /// Scroll over the section: a band's point or the plot changes the
    /// band's width, a scrubbed value moves, a slider steps.
    pub(in crate::ui) fn scroll_effects(
        &mut self,
        p: Point,
        dy: f32,
        discrete: bool,
        stop: bool,
    ) -> bool {
        if stop {
            self.flush_effects();
            return false;
        }
        let Some(effect) = self.shown_effect() else {
            return false;
        };
        let id = effect.id.clone();
        let target = self.target_at(p);
        let changed = match target {
            Some(Action::Effect(EffectAction::Point(band) | EffectAction::Band(band))) => {
                self.effects.band = Some(band);
                self.change_effect(&id, true, |e| {
                    if let Some(b) = e.bands.get_mut(band) {
                        b.q = (b.q * (-dy * Q_PER_POINT).exp()).clamp(MIN_Q, MAX_Q);
                    }
                    e.preset = None;
                });
                true
            }
            Some(Action::Effect(EffectAction::Plot)) => match self.effects.band {
                Some(band) => {
                    self.change_effect(&id, true, |e| {
                        if let Some(b) = e.bands.get_mut(band) {
                            b.q = (b.q * (-dy * Q_PER_POINT).exp()).clamp(MIN_Q, MAX_Q);
                        }
                        e.preset = None;
                    });
                    true
                }
                None => false,
            },
            Some(Action::Effect(EffectAction::Scrub(band, field))) => {
                let current = field_value(&effect, band, field);
                self.change_effect(&id, true, |e| {
                    set_field(e, band, field, scrubbed(field, current, -dy));
                });
                true
            }
            Some(Action::Effect(EffectAction::Param(index))) => {
                let Some(spec) = effect.kind.params().get(index).copied() else {
                    return false;
                };
                let step = (spec.max - spec.min) / 200.0;
                let value = (effect.param(&spec) - dy * step).clamp(spec.min, spec.max);
                self.change_effect(&id, true, |e| {
                    e.params.insert(spec.key.to_string(), value);
                });
                true
            }
            _ => false,
        };
        if changed && discrete {
            self.flush_effects();
        }
        changed
    }

    // -----------------------------------------------------------------------
    // Actions

    /// Change the effect `id`. Its controls are set on its node at once; the
    /// routing file is written now, or with `live` when the drag or scroll
    /// ends.
    pub(in crate::ui) fn change_effect(
        &mut self,
        id: &str,
        live: bool,
        change: impl FnOnce(&mut Effect),
    ) {
        if !self.routing.update_effect(id, change) {
            return;
        }
        if let Some(effect) = self.routing.effect(id) {
            self.connection.set_effect_controls(effect);
        }
        if live {
            self.effects.unsaved = true;
        } else {
            self.effects.unsaved = false;
            self.save_routing_file();
        }
    }

    /// Turn the effect `id` on or off and save. Off, the service makes
    /// nothing for it, so there are no controls to set.
    fn toggle_effect(&mut self, id: &str) {
        let on = self.routing.effect(id).is_some_and(|e| !e.enabled);
        self.flush_effects();
        if self.routing.set_effect_enabled(id, on) {
            self.save_routing_file();
        }
    }

    /// Write a change heard live but not saved yet.
    pub(in crate::ui) fn flush_effects(&mut self) {
        if std::mem::take(&mut self.effects.unsaved) {
            self.save_routing_file();
        }
    }

    pub(in crate::ui) fn run_effect(&mut self, action: EffectAction) {
        let shown = self.shown_effect();
        let id = shown.as_ref().map(|e| e.id.clone()).unwrap_or_default();
        match action {
            EffectAction::Select(index) => {
                if let Some(effect) = self.routing.effects().get(index) {
                    if self.effects.selected.as_deref() != Some(effect.id.as_str()) {
                        self.effects.band = None;
                        self.effects.note = None;
                    }
                    self.effects.selected = Some(effect.id.clone());
                    self.effects.creating = false;
                }
            }
            EffectAction::New => {
                self.effects.creating = true;
                self.effects.supported = supported();
                self.effects.form_device = None;
            }
            EffectAction::CancelNew => self.effects.creating = false,
            EffectAction::FormKind(kind) => {
                self.effects.form_kind = kind;
                if kind.input_only() && self.effects.form_side != EffectSide::Input {
                    self.effects.form_side = EffectSide::Input;
                    self.effects.form_device = None;
                }
            }
            EffectAction::FormSide(side) => {
                if self.effects.form_kind.input_only() {
                    return;
                }
                if self.effects.form_side != side {
                    self.effects.form_side = side;
                    self.effects.form_device = None;
                }
            }
            EffectAction::FormDevice(index) => {
                self.effects.form_device = self.effects.device_choices.get(index).cloned();
            }
            EffectAction::Create => self.create_effect(),
            EffectAction::Toggle => self.toggle_effect(&id),
            EffectAction::Enable(index) => {
                if let Some(id) = self.routing.effects().get(index).map(|e| e.id.clone()) {
                    self.toggle_effect(&id);
                }
            }
            EffectAction::Remove => {
                if self.routing.remove_effect(&id) {
                    self.save_routing_file();
                }
                self.effects.selected = None;
                self.effects.band = None;
                self.effects.note = None;
            }
            EffectAction::Flat => {
                self.change_effect(&id, false, |e| {
                    e.preamp = 0.0;
                    e.bands = flat_bands();
                    e.preset = Some(t!("audio-effects-preset-flat").to_string());
                });
                self.effects.band = None;
                self.effects.note = None;
            }
            EffectAction::Import => self.open_file_dialog(&id, ImportFor::AutoEq),
            EffectAction::ChooseImpulse => {
                self.effects.pending_preset = None;
                self.open_file_dialog(&id, ImportFor::Impulse);
            }
            EffectAction::ImportPreset => self.open_file_dialog(&id, ImportFor::Preset),
            EffectAction::Highpass => self.change_effect(&id, false, |e| e.highpass = !e.highpass),
            EffectAction::Listen => {
                let on = self.effects.listening.as_deref() == Some(id.as_str());
                self.effects.listening = (!on).then(|| id.clone());
            }
            EffectAction::Switch(index) => {
                let Some(spec) = shown
                    .as_ref()
                    .and_then(|e| e.kind.params().get(index).copied())
                else {
                    return;
                };
                self.change_effect(&id, false, |e| {
                    let on = e.switch(&spec);
                    e.params
                        .insert(spec.key.to_string(), if on { 0.0 } else { 1.0 });
                });
            }
            EffectAction::Band(band) => self.effects.band = Some(band),
            EffectAction::BandType(band, kind) => self.change_effect(&id, false, |e| {
                if let Some(b) = e.bands.get_mut(band) {
                    b.kind = kind;
                }
                e.preset = None;
            }),
            EffectAction::RemoveBand(band) => {
                self.change_effect(&id, false, |e| {
                    if band < e.bands.len() {
                        e.bands.remove(band);
                    }
                    e.preset = None;
                });
                self.effects.band = None;
            }
            EffectAction::AddBand => {
                let Some(effect) = shown else {
                    return;
                };
                let band = new_band(&effect.bands);
                self.change_effect(&id, false, |e| {
                    e.bands.push(band);
                    e.preset = None;
                });
                self.effects.band = Some(effect.bands.len());
            }
            EffectAction::Plot => self.effects.band = None,
            // Opened on the press, by `open_effect_menu`, or dragged.
            EffectAction::FormDeviceMenu
            | EffectAction::PresetMenu
            | EffectAction::BandTypeMenu(_)
            | EffectAction::Point(_)
            | EffectAction::Scrub(..)
            | EffectAction::Param(_) => {}
        }
    }

    /// Show the effect `id` in the editor.
    pub(in crate::ui) fn select_effect(&mut self, id: &str) {
        self.effects.selected = Some(id.to_string());
        self.effects.creating = false;
        self.effects.band = None;
        self.effects.note = None;
    }

    fn create_effect(&mut self) {
        let Some(device) = self.form_device() else {
            return;
        };
        let kind = self.effects.form_kind;
        let name = self.free_effect_name(kind_label(kind));
        let id = self
            .routing
            .add_effect(&name, kind, self.effects.form_side, &device);
        self.save_routing_file();
        self.effects.selected = Some(id);
        self.effects.creating = false;
        self.effects.band = None;
        self.effects.note = None;
    }

    /// `base`, or `base 2`, `base 3`… when an effect has that name.
    pub(super) fn free_effect_name(&self, base: &str) -> String {
        let taken = |name: &str| self.routing.effects().iter().any(|e| e.name == name);
        let mut name = base.to_string();
        let mut n = 2;
        while taken(&name) {
            name = format!("{base} {n}");
            n += 1;
        }
        name
    }
}
