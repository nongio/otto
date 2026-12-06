//! Where effects sit: adding, moving and removing them on devices and on
//! each other, the chains they make, and which of them the service makes.

use std::collections::BTreeMap;

use super::{finite_or, flat_bands, Effect, EffectKind, EffectSide, MAX_BANDS, MAX_GAIN};
use crate::routing::Routing;

impl Routing {
    /// The effects, in the order they were added.
    #[must_use]
    pub fn effects(&self) -> &[Effect] {
        &self.effects
    }

    /// The effect `id`.
    #[must_use]
    pub fn effect(&self, id: &str) -> Option<&Effect> {
        self.effects.iter().find(|e| e.id == id)
    }

    /// Change the effect `id` with `change`; the bands and values are kept
    /// in range afterwards. `false` when there is none or nothing changed.
    pub fn update_effect(&mut self, id: &str, change: impl FnOnce(&mut Effect)) -> bool {
        let Some(effect) = self.effects.iter_mut().find(|e| e.id == id) else {
            return false;
        };
        let before = effect.clone();
        change(effect);
        effect.bands.truncate(MAX_BANDS);
        for band in &mut effect.bands {
            *band = band.clamped();
        }
        effect.preamp = finite_or(effect.preamp, 0.0).clamp(-MAX_GAIN, MAX_GAIN);
        *effect != before
    }

    /// Add an effect of `kind` on `device`, called `name`; returns its id. A
    /// new equaliser starts flat.
    pub fn add_effect(
        &mut self,
        name: &str,
        kind: EffectKind,
        side: EffectSide,
        device: &str,
    ) -> String {
        let taken: Vec<&str> = self.effects.iter().map(|e| e.id.as_str()).collect();
        let id = crate::virtual_devices::id_for(name, &taken);
        let bands = if kind == EffectKind::Equaliser {
            flat_bands()
        } else {
            Vec::new()
        };
        self.effects.push(Effect {
            id: id.clone(),
            name: name.trim().to_string(),
            kind,
            side,
            device: device.to_string(),
            enabled: true,
            preamp: 0.0,
            bands,
            preset: None,
            params: BTreeMap::new(),
            impulse: None,
            highpass: false,
        });
        id
    }

    /// Add an effect of `kind`, called `name`, after the effect `id` as the
    /// sound flows: it sits on `id`'s device and `id` moves onto it. Returns
    /// its id, or `None` when there is no effect `id`.
    pub fn add_effect_after(&mut self, id: &str, name: &str, kind: EffectKind) -> Option<String> {
        let (side, device) = {
            let effect = self.effect(id)?;
            (effect.side, effect.device.clone())
        };
        let added = self.add_effect(name, kind, side, &device);
        let node = self.effect(&added)?.node_name();
        self.update_effect(id, |e| e.device = node);
        Some(added)
    }

    /// The node an app plays to for its sound to reach `device` through the
    /// output effects on it: the top effect of its chain that is on, or the
    /// device itself when none is.
    #[must_use]
    pub fn output_entry(&self, device: &str) -> String {
        let chain = self.output_chain(device);
        chain
            .iter()
            .find(|e| e.enabled)
            .map_or_else(|| device.to_string(), |e| e.node_name())
    }

    /// The output effects sound passes on its way to `device`, from the
    /// apps' end to the device's.
    #[must_use]
    pub fn output_chain(&self, device: &str) -> Vec<&Effect> {
        let mut chain: Vec<&Effect> = Vec::new();
        let mut at = device.to_string();
        // Bounded, so a hand-edited file that loops cannot hang anyone.
        for _ in 0..8 {
            let Some(effect) = self
                .effects
                .iter()
                .find(|e| e.side == EffectSide::Output && e.device == at && !chain.contains(e))
            else {
                break;
            };
            at = effect.node_name();
            chain.push(effect);
        }
        chain.reverse();
        chain
    }

    /// Move the effect `id` onto `device`, right before it: what sat on the
    /// effect moves onto where the effect was, and what sat on `device`
    /// moves onto the effect. An empty `device` takes the effect out of its
    /// chain and keeps it unmade. `false` when there is no effect `id` or it
    /// is there already.
    pub fn move_effect(&mut self, id: &str, device: &str) -> bool {
        let Some(moved) = self.effect(id).cloned() else {
            return false;
        };
        if moved.device == device {
            return false;
        }
        let node = moved.node_name();
        for effect in &mut self.effects {
            if effect.id != id && effect.device == node {
                effect.device.clone_from(&moved.device);
            }
        }
        if !device.is_empty() {
            for effect in &mut self.effects {
                if effect.id != id && effect.side == moved.side && effect.device == device {
                    effect.device.clone_from(&node);
                }
            }
        }
        self.update_effect(id, |e| e.device = device.to_string())
    }

    /// Remove the effect `id`. An effect that sat on it moves onto the
    /// device it sat on, so a chain stays whole. `false` when there is none.
    pub fn remove_effect(&mut self, id: &str) -> bool {
        let Some(at) = self.effects.iter().position(|e| e.id == id) else {
            return false;
        };
        let removed = self.effects.remove(at);
        let node = removed.node_name();
        for effect in &mut self.effects {
            if effect.device == node {
                effect.device.clone_from(&removed.device);
            }
        }
        true
    }

    /// Turn the effect `id` on or off. Off keeps its settings, but nothing
    /// is made for it until it is on again. `false` when there is no effect
    /// `id` or it already was.
    pub fn set_effect_enabled(&mut self, id: &str, enabled: bool) -> bool {
        self.update_effect(id, |e| e.enabled = enabled)
    }

    /// The effects that are made: the placed ones that are on. One that
    /// sits on an effect that is off sits on what that one sits on instead.
    #[must_use]
    pub fn made_effects(&self) -> Vec<Effect> {
        made_effects(&self.effects)
    }

    /// The device under the effect whose node is `node`, past every effect
    /// it sits on; `None` when `node` is no effect's.
    #[must_use]
    pub fn device_under(&self, node: &str) -> Option<String> {
        device_under(&self.effects, node)
    }

    /// The placed effects that sit on `device`, straight or through other
    /// effects, in the order they were added.
    #[must_use]
    pub fn effects_on(&self, device: &str) -> Vec<&Effect> {
        self.effects
            .iter()
            .filter(|e| {
                e.is_placed()
                    && device_under(&self.effects, &e.node_name()).as_deref() == Some(device)
            })
            .collect()
    }
}

/// The effects of `effects` that are made: the placed ones that are on. One
/// that sits on an effect that is off sits on what that one sits on instead,
/// so a chain with an effect turned off still reaches its device.
#[must_use]
pub(crate) fn made_effects(effects: &[Effect]) -> Vec<Effect> {
    effects
        .iter()
        .filter(|e| e.enabled && e.is_placed())
        .map(|effect| {
            let mut made = effect.clone();
            // Bounded, so a hand-edited file that loops cannot hang anyone.
            for _ in 0..8 {
                match effects
                    .iter()
                    .find(|e| !e.enabled && e.node_name() == made.device)
                {
                    Some(off) => made.device.clone_from(&off.device),
                    None => break,
                }
            }
            made
        })
        .collect()
}

fn device_under(effects: &[Effect], node: &str) -> Option<String> {
    let mut effect = effects.iter().find(|e| e.node_name() == node)?;
    for _ in 0..8 {
        match effects.iter().find(|e| e.node_name() == effect.device) {
            Some(below) => effect = below,
            None => break,
        }
    }
    Some(effect.device.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::{MAX_Q, MIN_FREQ};

    #[test]
    fn a_new_equaliser_starts_flat_and_others_have_no_bands() {
        let mut routing = Routing::default();
        let eq = routing.add_effect(
            "Headphone EQ",
            EffectKind::Equaliser,
            EffectSide::Output,
            "hp",
        );
        let lim = routing.add_effect("Limiter", EffectKind::Limiter, EffectSide::Output, "hp");
        assert_eq!(eq, "headphone-eq");
        let eq = routing.effect(&eq).unwrap();
        assert_eq!(eq.bands, flat_bands());
        assert_eq!(eq.node_name(), "otto-effect.headphone-eq");
        assert_eq!(eq.stream_name(), "otto-effect.headphone-eq.play");
        assert!(routing.effect(&lim).unwrap().bands.is_empty());
    }

    #[test]
    fn removing_an_effect_keeps_the_chain_whole() {
        let mut routing = Routing::default();
        let eq = routing.add_effect("EQ", EffectKind::Equaliser, EffectSide::Output, "hp");
        let node = routing.effect(&eq).unwrap().node_name();
        let lim = routing.add_effect("Limiter", EffectKind::Limiter, EffectSide::Output, &node);
        assert!(routing.remove_effect(&eq));
        assert!(!routing.remove_effect(&eq));
        assert_eq!(routing.effect(&lim).unwrap().device, "hp");
    }

    #[test]
    fn updates_stay_in_range() {
        let mut routing = Routing::default();
        let eq = routing.add_effect("EQ", EffectKind::Equaliser, EffectSide::Output, "hp");
        assert!(routing.update_effect(&eq, |e| {
            e.bands[0].freq = 1.0;
            e.bands[0].gain = f32::NAN;
            e.bands[0].q = 99.0;
            e.preamp = -100.0;
            e.bands.extend(std::iter::repeat_n(flat_bands()[1], 20));
        }));
        let effect = routing.effect(&eq).unwrap();
        assert_eq!(effect.bands.len(), MAX_BANDS);
        assert_eq!(effect.bands[0].freq, MIN_FREQ);
        assert_eq!(effect.bands[0].gain, 0.0);
        assert_eq!(effect.bands[0].q, MAX_Q);
        assert_eq!(effect.preamp, -MAX_GAIN);
        assert!(!routing.update_effect(&eq, |_| {}));
        assert!(!routing.update_effect("none", |e| e.enabled = false));
    }

    #[test]
    fn a_tuning_moves_between_devices_and_its_chains_stay_whole() {
        let mut routing = Routing::default();
        let eq = routing.add_effect("EQ", EffectKind::Equaliser, EffectSide::Output, "hp");
        let lim = routing
            .add_effect_after(&eq, "Limiter", EffectKind::Limiter)
            .unwrap();
        // apps -> EQ -> Limiter -> hp
        let names = |r: &Routing, d: &str| -> Vec<String> {
            r.output_chain(d).iter().map(|e| e.id.clone()).collect()
        };
        assert_eq!(names(&routing, "hp"), vec![eq.clone(), lim.clone()]);
        assert_eq!(routing.output_entry("hp"), "otto-effect.eq");
        assert_eq!(routing.output_entry("spk"), "spk");

        // To the speakers: the limiter stays on the headphones.
        assert!(routing.move_effect(&eq, "spk"));
        assert_eq!(names(&routing, "hp"), vec![lim.clone()]);
        assert_eq!(names(&routing, "spk"), vec![eq.clone()]);
        assert!(!routing.move_effect(&eq, "spk"));

        // Taken off: kept, but on no device.
        assert!(routing.move_effect(&eq, ""));
        assert!(!routing.effect(&eq).unwrap().is_placed());
        assert!(names(&routing, "spk").is_empty());
    }

    #[test]
    fn an_effect_added_after_another_takes_its_place_before_the_device() {
        let mut routing = Routing::default();
        let sc = routing.add_effect(
            "S",
            EffectKind::SpeakerCorrection,
            EffectSide::Output,
            "spk",
        );
        let lim = routing
            .add_effect_after(&sc, "Limiter", EffectKind::Limiter)
            .unwrap();
        let lim = routing.effect(&lim).unwrap().clone();
        assert_eq!(lim.device, "spk");
        assert_eq!(routing.effect(&sc).unwrap().device, lim.node_name());
        assert_eq!(
            routing.add_effect_after("none", "L", EffectKind::Limiter),
            None
        );
    }

    #[test]
    fn an_effect_turned_off_is_not_made_and_its_chain_skips_it() {
        let mut routing = Routing::default();
        let first =
            routing.add_effect("NS", EffectKind::NoiseSuppression, EffectSide::Input, "mic");
        // The limiter sits on the microphone, and the suppressor on it.
        let after = routing
            .add_effect_after(&first, "Limiter", EffectKind::Limiter)
            .unwrap();
        let after_node = routing.effect(&after).unwrap().node_name();
        assert_eq!(routing.made_effects().len(), 2);
        assert!(routing.set_effect_enabled(&after, false));
        assert!(!routing.set_effect_enabled(&after, false));
        let made = routing.made_effects();
        assert_eq!(made.len(), 1);
        assert_eq!(made[0].id, first);
        assert_eq!(made[0].device, "mic");
        // Off keeps its place and settings.
        assert_eq!(routing.effect(&first).unwrap().device, after_node);
        assert!(routing.set_effect_enabled(&after, true));
        assert_eq!(routing.made_effects().len(), 2);
    }

    #[test]
    fn an_effect_node_leads_to_its_device_and_the_device_lists_its_effects() {
        let mut routing = Routing::default();
        let low = routing.add_effect("NS", EffectKind::NoiseSuppression, EffectSide::Input, "mic");
        let top = routing
            .add_effect_after(&low, "Limiter", EffectKind::Limiter)
            .unwrap();
        let top_node = routing.effect(&top).unwrap().node_name();
        assert_eq!(routing.device_under(&top_node).as_deref(), Some("mic"));
        assert_eq!(routing.device_under("mic"), None);
        let on: Vec<&str> = routing
            .effects_on("mic")
            .iter()
            .map(|e| e.id.as_str())
            .collect();
        assert_eq!(on, [low.as_str(), top.as_str()]);
        assert!(routing.effects_on("other").is_empty());
    }

    #[test]
    fn an_app_plays_to_the_top_output_effect_that_is_on() {
        let mut routing = Routing::default();
        let eq = routing.add_effect("EQ", EffectKind::Equaliser, EffectSide::Output, "hp");
        let limiter = routing
            .add_effect_after(&eq, "Limiter", EffectKind::Limiter)
            .unwrap();
        let eq_node = routing.effect(&eq).unwrap().node_name();
        routing.set_effect_enabled(&eq, false);
        let limiter_node = routing.effect(&limiter).unwrap().node_name();
        assert_eq!(routing.output_entry("hp"), limiter_node);
        routing.set_effect_enabled(&limiter, false);
        assert_eq!(routing.output_entry("hp"), "hp");
        routing.set_effect_enabled(&eq, true);
        assert_eq!(routing.output_entry("hp"), eq_node);
    }
}
