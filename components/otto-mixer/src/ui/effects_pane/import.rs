//! File dialogs and what they bring in: AutoEQ profiles, impulse
//! responses and EasyEffects presets.

use super::labels::{file_name, kind_label, plugin_label};
use super::*;

impl Ui {
    /// Ask for a file through the portal: an AutoEQ profile, an impulse
    /// response or an EasyEffects preset. The answer comes back in
    /// [`Ui::poll_import`].
    pub(super) fn open_file_dialog(&mut self, id: &str, what: ImportFor) {
        let request = match what {
            ImportFor::AutoEq => Request::open_file(t!("audio-effects-import-title")).filter(
                t!("audio-effects-import-filter"),
                &[Rule::Glob("*.txt".into())],
            ),
            ImportFor::Impulse => Request::open_file(t!("audio-effects-impulse-title")).filter(
                t!("audio-effects-impulse-filter"),
                &[
                    Rule::Glob("*.irs".into()),
                    Rule::Glob("*.wav".into()),
                    Rule::Glob("*.flac".into()),
                ],
            ),
            ImportFor::Preset => Request::open_file(t!("audio-effects-easyeffects-title")).filter(
                t!("audio-effects-easyeffects-filter"),
                &[Rule::Glob("*.json".into())],
            ),
        };
        let answer = Arc::clone(&self.effects.import);
        let id = id.to_string();
        let spawned = request
            .filter(t!("audio-effects-import-all"), &[Rule::Glob("*".into())])
            .spawn(move |outcome| {
                if let Ok(mut answer) = answer.lock() {
                    *answer = Some((id, what, outcome));
                }
            });
        if let Err(error) = spawned {
            tracing::warn!(%error, "could not open the file dialog");
        }
    }

    /// Apply an import the dialog answered; returns whether to redraw.
    pub fn poll_import(&mut self) -> bool {
        let answer = self.effects.import.lock().ok().and_then(|mut a| a.take());
        let Some((id, what, outcome)) = answer else {
            return false;
        };
        self.follow_routing_file();
        let path = match outcome {
            Outcome::Chosen(paths) => paths.into_iter().next(),
            Outcome::Dismissed => {
                tracing::debug!(?what, "the file dialog was dismissed");
                None
            }
            Outcome::Failed(why) => {
                tracing::warn!(why, "the file dialog failed");
                None
            }
        };
        let Some(path) = path else {
            // A preset still waiting for its impulse response is dropped.
            if what == ImportFor::Impulse && self.effects.pending_preset.take().is_some() {
                self.effects.note = Some(t!("audio-effects-easyeffects-stopped").to_string());
                return true;
            }
            return false;
        };
        match what {
            ImportFor::AutoEq => self.apply_autoeq(&id, &path),
            ImportFor::Preset => self.read_preset(&id, &path),
            ImportFor::Impulse => match self.effects.pending_preset.take() {
                Some((pending, preset)) if pending == id => {
                    self.apply_preset(&id, &preset, &path);
                }
                _ => {
                    if let Some(name) = self.copy_impulse(&path) {
                        self.change_effect(&id, false, |e| e.impulse = Some(name));
                        self.effects.note = None;
                    }
                }
            },
        }
        true
    }

    /// Copy the impulse response at `path` into Otto's data folder; its
    /// file name there, or `None` with a note saying why not.
    fn copy_impulse(&mut self, path: &Path) -> Option<String> {
        match import_impulse(path) {
            Ok(name) => Some(name),
            Err(error) => {
                tracing::warn!(%error, path = %path.display(), "could not copy the impulse response");
                self.effects.note = Some(t!("audio-effects-impulse-failed").to_string());
                None
            }
        }
    }

    /// Read the EasyEffects preset at `path` for the effect `id`, and apply
    /// it when its impulse response is found; otherwise ask for that file.
    fn read_preset(&mut self, id: &str, path: &Path) {
        let text = std::fs::metadata(path)
            .ok()
            .filter(|m| m.len() <= MAX_IMPORT_BYTES)
            .and_then(|_| std::fs::read_to_string(path).ok());
        let Some(text) = text else {
            self.effects.note = Some(t!("audio-effects-import-unreadable").to_string());
            return;
        };
        let preset = match parse_easyeffects(&text) {
            Ok(preset) => preset,
            Err(error) => {
                tracing::warn!(%error, path = %path.display(), "not a usable EasyEffects preset");
                self.effects.note = Some(t!("audio-effects-easyeffects-failed").to_string());
                return;
            }
        };
        match find_kernel(path, &preset.kernel) {
            Some(kernel) => self.apply_preset(id, &preset, &kernel),
            None => {
                tracing::debug!(
                    kernel = preset.kernel,
                    "the preset's impulse response is not beside it"
                );
                self.effects.note = Some(t_owned!(
                    "audio-effects-easyeffects-find-kernel",
                    file = file_name(&preset.kernel)
                ));
                self.effects.pending_preset = Some((id.to_string(), preset));
                self.open_file_dialog(id, ImportFor::Impulse);
            }
        }
    }

    /// Apply an EasyEffects preset to the speaker correction `id`, with the
    /// impulse response at `kernel`: the file, the high-pass and the gain,
    /// and its limiter as a Limiter after the effect.
    fn apply_preset(&mut self, id: &str, preset: &EasyEffects, kernel: &Path) {
        let Some(name) = self.copy_impulse(kernel) else {
            return;
        };
        let highpass = preset.highpass;
        let gain = preset.gain;
        let file = name.clone();
        self.change_effect(id, false, |e| {
            e.impulse = Some(name);
            e.highpass = highpass.is_some();
            if let Some(freq) = highpass {
                e.params.insert("highpass-freq".into(), freq);
            }
            e.params.insert("gain".into(), gain);
        });
        let mut skipped: Vec<String> = preset.skipped.iter().map(|p| plugin_label(p)).collect();
        let mut limited = false;
        if let Some(limiter) = preset.limiter {
            if support(EffectKind::Limiter) == Support::Ready {
                limited = self.limiter_after(id, |e| {
                    e.params.insert("input-gain".into(), limiter.input_gain);
                    e.params.insert("limit".into(), limiter.limit);
                    e.params.insert("release".into(), limiter.release);
                });
            } else {
                skipped.push(plugin_label("limiter"));
            }
        }
        let imported = if limited {
            t_owned!("audio-effects-easyeffects-imported-limiter", file = file)
        } else {
            t_owned!("audio-effects-easyeffects-imported", file = file)
        };
        self.effects.note = Some(if skipped.is_empty() {
            imported
        } else {
            t_owned!(
                "audio-effects-easyeffects-skipped",
                imported = imported,
                skipped = skipped.join(", ")
            )
        });
    }

    /// Set the Limiter right after the effect `id` with `change`, adding one
    /// when there is none; `false` when there is no effect `id`.
    fn limiter_after(&mut self, id: &str, change: impl FnOnce(&mut Effect)) -> bool {
        let Some(effect) = self.routing.effect(id) else {
            return false;
        };
        let existing = self
            .effect_named(&effect.device)
            .filter(|under| under.kind == EffectKind::Limiter)
            .map(|under| under.id.clone());
        let limiter = match existing {
            Some(limiter) => limiter,
            None => {
                let name = self.free_effect_name(kind_label(EffectKind::Limiter));
                let Some(limiter) = self
                    .routing
                    .add_effect_after(id, &name, EffectKind::Limiter)
                else {
                    return false;
                };
                limiter
            }
        };
        self.routing.update_effect(&limiter, change);
        self.save_routing_file();
        true
    }

    /// Read the AutoEQ profile at `path` into the equaliser `id`.
    fn apply_autoeq(&mut self, id: &str, path: &Path) {
        let text = std::fs::metadata(path)
            .ok()
            .filter(|m| m.len() <= MAX_IMPORT_BYTES)
            .and_then(|_| std::fs::read_to_string(path).ok());
        let parsed = text.as_deref().map(parse_autoeq);
        match parsed {
            Some(Ok(eq)) => {
                let name = path
                    .file_stem()
                    .map(|s| {
                        s.to_string_lossy()
                            .trim_end_matches(" ParametricEQ")
                            .to_string()
                    })
                    .unwrap_or_default();
                let count = eq.bands.len();
                self.change_effect(id, false, |e| {
                    e.preamp = eq.preamp;
                    e.bands = eq.bands;
                    e.preset = Some(t_owned!("audio-effects-preset-autoeq", name = name));
                });
                self.effects.band = None;
                self.effects.note = Some(if eq.skipped == 0 {
                    t_owned!("audio-effects-imported", count = count)
                } else {
                    t_owned!(
                        "audio-effects-imported-skipped",
                        count = count,
                        skipped = eq.skipped
                    )
                });
            }
            Some(Err(error)) => {
                tracing::warn!(%error, path = %path.display(), "not an AutoEQ profile");
                self.effects.note = Some(t!("audio-effects-import-failed").to_string());
            }
            None => {
                self.effects.note = Some(t!("audio-effects-import-unreadable").to_string());
            }
        }
    }
}
