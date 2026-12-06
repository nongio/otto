//! Listening to an input effect: what it makes, played on the default
//! output, so a person hears the effect on their own voice.
//!
//! A loopback records the effect's source and plays it. A voice cleanup is
//! not listened to directly: it cancels what the default output plays, and
//! the loopback would be playing the person's own voice, so it would cancel
//! that too. A copy of it with no echo reference is made instead, on the
//! same microphone with the same switches, and listened to.

// Rust guideline compliant 2026-02-21

use pipewire as pw;

use super::voice::{self, ECHO_CANCEL_MODULE};
use super::{Effect, EffectKind, EffectSide, EFFECT_PREFIX};
use crate::module::{quoted, LoadedModule};

const LOOPBACK_MODULE: &str = "libpipewire-module-loopback";

/// The effect listened to on one connection, if any, and what plays it.
///
/// Must be dropped, or [`Listening::clear`]ed, before the context it loaded
/// modules into.
#[derive(Default)]
pub(crate) struct Listening {
    effect: Option<Effect>,
    /// The voice cleanup's copy, if one was made.
    copy: Option<LoadedModule>,
    loopback: Option<LoadedModule>,
}

impl Listening {
    /// Listen to `effect`, an input effect that is on, or to nothing. One
    /// that is off is not made, so there is nothing to listen to. A change
    /// to the effect, or a loopback whose effect went, makes it again.
    pub(crate) fn sync(&mut self, context: &pw::context::ContextRc, effect: Option<&Effect>) {
        let effect = effect.filter(|e| e.side == EffectSide::Input && e.enabled && e.is_placed());
        let playing = self.loopback.as_ref().is_some_and(LoadedModule::is_alive)
            && self.copy.as_ref().is_none_or(LoadedModule::is_alive);
        if self.effect.as_ref() == effect && (effect.is_none() || playing) {
            return;
        }
        self.clear();
        let Some(effect) = effect else { return };
        self.effect = Some(effect.clone());
        let mut source = effect.node_name();
        if effect.kind == EffectKind::VoiceCleanup {
            let copy = format!("{EFFECT_PREFIX}{}.listen", effect.id);
            let Some(args) = voice::listen_args(effect, &copy) else {
                return;
            };
            self.copy = crate::module::load(context, ECHO_CANCEL_MODULE, &args);
            if self.copy.is_none() {
                return;
            }
            source = copy;
        }
        tracing::info!(id = effect.id, "listening to an effect");
        self.loopback =
            crate::module::load(context, LOOPBACK_MODULE, &loopback_args(effect, &source));
    }

    /// Stop listening.
    pub(crate) fn clear(&mut self) {
        // The loopback goes before the copy it records.
        self.loopback = None;
        self.copy = None;
        self.effect = None;
    }
}

/// The arguments of the loopback from `source` to the default output.
fn loopback_args(effect: &Effect, source: &str) -> String {
    let name = quoted(&effect.name);
    // When the source goes, the loopback goes too, rather than play the
    // default microphone.
    format!(
        "{{ node.description = {name} audio.channels = 1 audio.position = [ MONO ] \
         capture.props = {{ node.name = {} target.object = {} \
         node.dont-reconnect = true node.dont-fallback = true \
         state.restore-target = false state.restore-props = false }} \
         playback.props = {{ node.name = {} media.name = {name} \
         state.restore-target = false state.restore-props = false }} }}",
        quoted(&format!("{source}.loop")),
        quoted(source),
        quoted(&format!("{EFFECT_PREFIX}{}.listen-play", effect.id)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routing::Routing;

    #[test]
    fn the_loopback_records_the_source_and_never_falls_back() {
        let mut routing = Routing::default();
        let id = routing.add_effect(
            "Mic",
            EffectKind::NoiseSuppression,
            EffectSide::Input,
            "dev",
        );
        let effect = routing.effect(&id).unwrap();
        let args = loopback_args(effect, &effect.node_name());
        assert!(
            args.contains(&format!("target.object = \"{}\"", effect.node_name())),
            "{args}"
        );
        assert!(args.contains("node.dont-fallback = true"), "{args}");
    }
}
