//! Voice cleanup: no filter chain but `libpipewire-module-echo-cancel` with
//! the WebRTC canceller, reading what the default output plays as its echo
//! reference (`monitor.mode`). Its switches are the canceller's arguments,
//! fixed when it starts, so changing one makes it again. One that is off is
//! not made.

// Rust guideline compliant 2026-02-21

use super::plugins::{dirs_from, SPA_DIRS};
use super::{Effect, EffectKind, ParamSpec, Unit};
use crate::module::quoted;

/// The WebRTC echo canceller library, relative to the SPA plugin directory.
const AEC_WEBRTC: &str = "aec/libspa-aec-webrtc";

/// The module a voice cleanup, and its copy to listen to, is made with.
pub(super) const ECHO_CANCEL_MODULE: &str = "libpipewire-module-echo-cancel";

pub(super) const VOICE_PARAMS: [ParamSpec; 4] = [
    ParamSpec {
        key: "noise-suppression",
        port: "webrtc.noise_suppression",
        min: 0.0,
        max: 1.0,
        default: 1.0,
        unit: Unit::Switch,
    },
    // Sudden sounds such as keyboard clicks.
    ParamSpec {
        key: "transient-suppression",
        port: "webrtc.transient_suppression",
        min: 0.0,
        max: 1.0,
        default: 0.0,
        unit: Unit::Switch,
    },
    ParamSpec {
        key: "high-pass",
        port: "webrtc.high_pass_filter",
        min: 0.0,
        max: 1.0,
        default: 1.0,
        unit: Unit::Switch,
    },
    ParamSpec {
        key: "gain-control",
        port: "webrtc.gain_control",
        min: 0.0,
        max: 1.0,
        default: 0.0,
        unit: Unit::Switch,
    },
];

/// Whether PipeWire's WebRTC echo canceller is installed.
pub(super) fn has_webrtc() -> bool {
    dirs_from("SPA_PLUGIN_DIR", &SPA_DIRS)
        .into_iter()
        .any(|dir| dir.join(format!("{AEC_WEBRTC}.so")).is_file())
}

/// The arguments `libpipewire-module-echo-cancel` takes for a voice
/// cleanup: it records from its device, and apps record from its source.
pub(super) fn args(effect: &Effect) -> String {
    args_with(effect, &effect.stream_name(), &effect.node_name(), true)
}

/// The arguments for a copy of voice cleanup `effect` to listen to: the
/// same switches on the same microphone, recording into source `source`,
/// with no echo reference, since what it plays would be its own echo.
/// `None` for another kind, or when the canceller is not installed.
pub(super) fn listen_args(effect: &Effect, source: &str) -> Option<String> {
    (effect.kind == EffectKind::VoiceCleanup && has_webrtc())
        .then(|| args_with(effect, &format!("{source}.rec"), source, false))
}

fn args_with(effect: &Effect, capture: &str, source: &str, reference: bool) -> String {
    let name = quoted(&effect.name);
    let switches: Vec<String> = VOICE_PARAMS
        .iter()
        .map(|spec| format!("{} = {}", spec.port, effect.switch(spec)))
        .collect();
    // Unlinked, the reference reads as silence.
    let sink = if reference {
        String::new()
    } else {
        format!(
            "sink.props = {{ node.name = {} node.autoconnect = false }} ",
            quoted(&format!("{source}.reference"))
        )
    };
    format!(
        "{{ library.name = {AEC_WEBRTC} monitor.mode = true audio.channels = 1 \
         audio.position = [ MONO ] aec.args = {{ {} }} {sink}\
         capture.props = {{ node.name = {} node.description = {name} \
         target.object = {} node.passive = true \
         state.restore-target = false state.restore-props = false }} \
         source.props = {{ node.name = {} node.description = {name} \
         media.name = {name} priority.session = 0 }} }}",
        switches.join(" "),
        quoted(capture),
        quoted(&effect.device),
        quoted(source),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::chain::{controls, module};
    use crate::effects::EffectSide;
    use crate::routing::Routing;

    fn voice() -> Effect {
        let mut routing = Routing::default();
        let id = routing.add_effect(
            "Test FX",
            EffectKind::VoiceCleanup,
            EffectSide::Input,
            "dev",
        );
        routing.effect(&id).unwrap().clone()
    }

    #[test]
    fn a_voice_cleanup_is_the_echo_canceller_with_its_switches() {
        let mut voice = voice();
        voice.params.insert("gain-control".into(), 1.0);
        voice.params.insert("high-pass".into(), 0.0);
        assert_eq!(module(&voice), ECHO_CANCEL_MODULE);
        assert!(controls(&voice).is_empty());
        let args = args(&voice);
        assert!(
            args.contains("library.name = aec/libspa-aec-webrtc"),
            "{args}"
        );
        assert!(args.contains("monitor.mode = true"), "{args}");
        assert!(args.contains("webrtc.noise_suppression = true"), "{args}");
        assert!(args.contains("webrtc.high_pass_filter = false"), "{args}");
        assert!(args.contains("webrtc.gain_control = true"), "{args}");
        assert!(args.contains("target.object = \"dev\""), "{args}");
        assert!(
            args.contains(&format!("node.name = \"{}\"", voice.node_name())),
            "{args}"
        );
    }

    #[test]
    fn a_copy_to_listen_to_has_no_echo_reference() {
        let voice = voice();
        let copy = args_with(&voice, "copy.rec", "copy", false);
        assert!(copy.contains("node.name = \"copy\""), "{copy}");
        assert!(copy.contains("node.autoconnect = false"), "{copy}");
        assert!(!args(&voice).contains("sink.props"));
    }
}
