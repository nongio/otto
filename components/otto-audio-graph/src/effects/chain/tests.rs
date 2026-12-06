//! The filter chain's arguments and controls, read back as text.

use super::*;
use crate::effects::plugins::{COMPRESSOR, LIMITER, NOISE};
use crate::routing::Routing;

fn effect(kind: EffectKind, side: EffectSide) -> Effect {
    let mut routing = Routing::default();
    let id = routing.add_effect("Test FX", kind, side, "dev");
    routing.effect(&id).unwrap().clone()
}

#[test]
fn an_equaliser_is_a_row_of_raw_biquads_per_channel() {
    let eq = effect(EffectKind::Equaliser, EffectSide::Output);
    let args = args_with(&eq, &Body::Equaliser);
    assert_eq!(args.matches("label = bq_raw").count(), MAX_BANDS * 2);
    assert!(
        args.contains("config = { coefficients = [ { rate = 48000 b0 = 1 b1 = 0"),
        "{args}"
    );
    assert!(!args.contains("In 2"), "{args}");
    assert!(
        args.contains(r#"{ output = "eq9_1:Out" input = "mix_1:In 1" }"#),
        "{args}"
    );
    assert!(
        args.contains(r#"inputs = [ "in_0:In" "in_1:In" ]"#),
        "{args}"
    );
    assert!(args.contains(r#"node.name = "otto-effect.test-fx" media.class = Audio/Sink"#));
    assert!(args.contains(r#"target.object = "dev""#));
    assert!(args.contains("audio.position = [ FL FR ]"));
}

#[test]
fn the_mixer_carries_the_preamp() {
    let mut eq = effect(EffectKind::Equaliser, EffectSide::Output);
    eq.preamp = -6.0;
    assert!((value(&eq, "mix_0:Gain 1") - 0.501).abs() < 0.001);
    assert!(controls(&eq).iter().all(|(n, _)| !n.ends_with("Gain 2")));
    // Unused slots pass sound unchanged.
    assert_eq!(value(&eq, "eq9_0:b0"), 1.0);
    assert_eq!(value(&eq, "eq9_0:a1"), 0.0);
}

#[test]
fn a_stereo_plugin_takes_both_channels_and_a_mono_one_is_doubled() {
    let lim = effect(EffectKind::Limiter, EffectSide::Output);
    let args = args_with(&lim, &Body::Plugin(&LIMITER, Path::new("/x/limiter.so")));
    assert_eq!(args.matches("type = ladspa").count(), 1);
    assert!(
        args.contains(r#"{ output = "in_1:Out" input = "fx:Input 2" }"#),
        "{args}"
    );
    assert!(
        args.contains(r#"{ output = "fx:Output 2" input = "mix_1:In 1" }"#),
        "{args}"
    );
    assert!(args.contains(r#""Limit (dB)" = -1"#), "{args}");

    let mut ns = effect(EffectKind::NoiseSuppression, EffectSide::Input);
    ns.side = EffectSide::Input;
    let args = args_with(&ns, &Body::Plugin(&NOISE, Path::new("/x/rnnoise.so")));
    assert_eq!(args.matches("type = ladspa").count(), 1);
    assert!(args.contains("audio.position = [ MONO ]"), "{args}");
    assert!(args.contains(r#"node.name = "otto-effect.test-fx.rec" target.object = "dev""#));
    assert!(args.contains(r#"node.name = "otto-effect.test-fx" media.class = Audio/Source"#));

    let comp = effect(EffectKind::Compressor, EffectSide::Input);
    let args = args_with(&comp, &Body::Plugin(&COMPRESSOR, Path::new("/x/sc4.so")));
    // Mono into a stereo plugin: both its inputs take the one channel.
    assert!(
        args.contains(r#"{ output = "in_0:Out" input = "fx:Right input" }"#),
        "{args}"
    );
}

fn value(effect: &Effect, name: &str) -> f32 {
    controls(effect)
        .into_iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v)
        .unwrap()
}

#[test]
fn a_speaker_correction_is_a_high_pass_then_a_convolver_per_channel() {
    let sc = effect(EffectKind::SpeakerCorrection, EffectSide::Output);
    let made = args_with(&sc, &Body::Convolver("/data/fw13.irs"));
    assert_eq!(made.matches("label = bq_raw").count(), 4);
    assert_eq!(made.matches("label = convolver").count(), 2);
    assert!(
        made.contains(r#"config = { filename = "/data/fw13.irs" channel = 1 }"#),
        "{made}"
    );
    for link in [
        r#"{ output = "in_0:Out" input = "hp0_0:In" }"#,
        r#"{ output = "hp0_0:Out" input = "hp1_0:In" }"#,
        r#"{ output = "hp1_1:Out" input = "conv_1:In" }"#,
        r#"{ output = "conv_1:Out" input = "mix_1:In 1" }"#,
    ] {
        assert!(made.contains(link), "{link} in {made}");
    }
    // No file yet: the convolver passes sound unchanged.
    assert_eq!(args(&sc), Ok(args_with(&sc, &Body::Convolver(DIRAC))));
}

#[test]
fn a_speaker_correction_changes_its_gain_and_high_pass_live() {
    let mut sc = effect(EffectKind::SpeakerCorrection, EffectSide::Output);
    let before = sc.clone();
    // Off: the high-pass biquads pass sound unchanged.
    assert_eq!(value(&sc, "hp0_0:b0"), 1.0);
    assert_eq!(value(&sc, "hp1_1:a2"), 0.0);
    assert_eq!(value(&sc, "mix_0:Gain 1"), 1.0);
    sc.highpass = true;
    sc.params.insert("gain".into(), 6.0);
    sc.params.insert("highpass-freq".into(), 60.0);
    assert!((value(&sc, "mix_1:Gain 1") - 1.995).abs() < 0.001);
    assert!(value(&sc, "hp0_0:b0") < 1.0);
    assert!(value(&sc, "hp1_0:b1") < 0.0);
    // The shape stays the same, so these are control changes.
    let names = |e: &Effect| controls(e).into_iter().map(|(n, _)| n).collect::<Vec<_>>();
    assert_eq!(names(&before), names(&sc));
    assert!(sc.same_chain(&before));
}

#[test]
fn noise_suppression_strength_is_the_opposite_of_dry_mix() {
    let mut ns = effect(EffectKind::NoiseSuppression, EffectSide::Input);
    // A file without `strength` is fully processed.
    assert_eq!(value(&ns, "fx_0:Dry Mix"), 0.0);
    ns.params.insert("strength".into(), 75.0);
    assert!((value(&ns, "fx_0:Dry Mix") - 0.25).abs() < 1e-6);
    ns.params.insert("strength".into(), 0.0);
    assert_eq!(value(&ns, "fx_0:Dry Mix"), 1.0);
    assert_eq!(value(&ns, "fx_0:VAD Threshold (%)"), 50.0);
}

#[test]
fn a_missing_impulse_is_not_made() {
    let mut sc = effect(EffectKind::SpeakerCorrection, EffectSide::Output);
    let before = sc.clone();
    sc.impulse = Some("/nonexistent/otto/ir.wav".into());
    assert_eq!(
        args(&sc),
        Err(Unmade::NoImpulse(PathBuf::from("/nonexistent/otto/ir.wav")))
    );
    assert!(!sc.same_chain(&before), "a new file makes the chain again");
}
