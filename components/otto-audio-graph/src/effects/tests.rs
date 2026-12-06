//! The effects model's own tests: values, files and impulse responses.

use super::*;
use crate::routing::Routing;

#[test]
fn missing_params_read_as_their_defaults() {
    let mut routing = Routing::default();
    let id = routing.add_effect("C", EffectKind::Compressor, EffectSide::Output, "hp");
    let spec = EffectKind::Compressor.params()[0];
    let effect = routing.effect(&id).unwrap();
    assert_eq!(effect.param(&spec), spec.default);
    routing.update_effect(&id, |e| {
        e.params.insert(spec.key.into(), spec.max + 100.0);
    });
    assert_eq!(routing.effect(&id).unwrap().param(&spec), spec.max);
}

#[test]
fn the_file_keeps_effects_and_old_files_still_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("routing.toml");
    let mut routing = Routing::default();
    routing.add_virtual("Mix", crate::VirtualKind::Output, 2);
    let eq = routing.add_effect("EQ", EffectKind::Equaliser, EffectSide::Output, "hp");
    routing.update_effect(&eq, |e| e.preamp = -3.5);
    let ns = routing.add_effect(
        "Mic",
        EffectKind::NoiseSuppression,
        EffectSide::Input,
        "mic",
    );
    routing.update_effect(&ns, |e| {
        e.params.insert("threshold".into(), 80.0);
        e.enabled = false;
    });
    routing.save_to(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("[[effect]]"), "{text}");
    assert!(text.contains("[[effect.band]]"), "{text}");
    let back = Routing::load_from(&path).unwrap();
    assert_eq!(back.effects(), routing.effects());

    let old: Routing =
        toml::from_str("version = 1\n[[virtual]]\nid = \"a\"\nname = \"A\"\nkind = \"output\"\n")
            .unwrap();
    assert!(old.effects().is_empty());
    let bare: Routing = toml::from_str(
        "[[effect]]\nid = \"l\"\nname = \"L\"\nkind = \"limiter\"\nside = \"output\"\ndevice = \"hp\"\n",
    )
    .unwrap();
    assert!(bare.effects()[0].enabled);
}

#[test]
fn a_speaker_correction_keeps_its_impulse_and_high_pass() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("routing.toml");
    let mut routing = Routing::default();
    let id = routing.add_effect(
        "Speakers",
        EffectKind::SpeakerCorrection,
        EffectSide::Output,
        "spk",
    );
    assert!(routing.effect(&id).unwrap().impulse.is_none());
    routing.update_effect(&id, |e| {
        e.impulse = Some("fw13.irs".into());
        e.highpass = true;
        e.params.insert("gain".into(), 6.0);
        e.params.insert("highpass-freq".into(), 60.0);
    });
    routing.save_to(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("kind = \"speaker-correction\""), "{text}");
    assert!(text.contains("impulse = \"fw13.irs\""), "{text}");
    assert!(text.contains("highpass = true"), "{text}");
    assert_eq!(
        Routing::load_from(&path).unwrap().effects(),
        routing.effects()
    );

    // Neither field is written for other kinds, and a file without them
    // reads with no impulse and the high-pass off.
    let eq = routing.add_effect("EQ", EffectKind::Equaliser, EffectSide::Output, "hp");
    let text = toml::to_string(&routing).unwrap();
    assert_eq!(text.matches("impulse").count(), 1, "{text}");
    assert!(!routing.effect(&eq).unwrap().highpass);
    let bare: Routing = toml::from_str(
        "[[effect]]\nid = \"s\"\nname = \"S\"\nkind = \"speaker-correction\"\nside = \"output\"\ndevice = \"spk\"\n",
    )
    .unwrap();
    assert_eq!(bare.effects()[0].impulse, None);
    assert!(!bare.effects()[0].highpass);
}

#[test]
fn an_absolute_impulse_is_read_where_it_is() {
    let mut routing = Routing::default();
    let id = routing.add_effect(
        "S",
        EffectKind::SpeakerCorrection,
        EffectSide::Output,
        "spk",
    );
    routing.update_effect(&id, |e| e.impulse = Some("/srv/ir/room.wav".into()));
    assert_eq!(
        routing.effect(&id).unwrap().impulse_path(),
        Some(std::path::PathBuf::from("/srv/ir/room.wav"))
    );
}

#[test]
fn an_equaliser_s_peak_counts_its_preamp() {
    let mut routing = Routing::default();
    let eq = routing.add_effect("EQ", EffectKind::Equaliser, EffectSide::Output, "hp");
    let peak = |r: &Routing| r.effect(&eq).unwrap().peak_gain_db().unwrap();
    assert!(peak(&routing).abs() < 0.1);
    routing.update_effect(&eq, |e| e.bands[2].gain = 6.0);
    assert!((peak(&routing) - 6.0).abs() < 0.3, "{}", peak(&routing));
    routing.update_effect(&eq, |e| e.preamp = -6.0);
    assert!(peak(&routing).abs() < 0.3);
    let lim = routing.add_effect("L", EffectKind::Limiter, EffectSide::Output, "hp");
    assert_eq!(routing.effect(&lim).unwrap().peak_gain_db(), None);
}
