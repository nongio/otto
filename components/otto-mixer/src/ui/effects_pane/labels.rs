//! The words the section shows for kinds, sides, bands, parameters and
//! files.

use super::plot::{db_text, freq_text};
use super::*;

/// The last part of a path, as a file is shown.
pub(super) fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned())
}

/// An EasyEffects plugin's name, as a skipped import lists it.
pub(super) fn plugin_label(plugin: &str) -> String {
    match plugin {
        "bass_enhancer" => t!("audio-effects-ee-bass-enhancer").to_string(),
        "multiband_compressor" => t!("audio-effects-ee-multiband-compressor").to_string(),
        "stereo_tools" => t!("audio-effects-ee-stereo-tools").to_string(),
        "limiter" => t!("audio-effects-ee-limiter").to_string(),
        "filter" => t!("audio-effects-ee-filter").to_string(),
        other => other.replace('_', " "),
    }
}

pub(super) fn param_text(spec: &ParamSpec, value: f32) -> String {
    match spec.unit {
        Unit::Decibels => db_text(value),
        Unit::Milliseconds => t_owned!("audio-ms-value", ms = format!("{value:.0}")),
        Unit::Seconds => t_owned!("audio-effects-seconds", value = format!("{value:.2}")),
        Unit::Ratio => t_owned!("audio-effects-ratio", value = format!("{value:.1}")),
        Unit::Percent => t_owned!("audio-effects-percent", value = format!("{value:.0}")),
        Unit::Hertz => freq_text(value),
        Unit::Switch => String::new(),
    }
}

pub(super) fn kind_label(kind: EffectKind) -> &'static str {
    match kind {
        EffectKind::Equaliser => t!("audio-effects-kind-equaliser"),
        EffectKind::Limiter => t!("audio-effects-kind-limiter"),
        EffectKind::Compressor => t!("audio-effects-kind-compressor"),
        EffectKind::NoiseSuppression => t!("audio-effects-kind-noise"),
        EffectKind::VoiceCleanup => t!("audio-effects-kind-voice"),
        EffectKind::SpeakerCorrection => t!("audio-effects-kind-speaker"),
    }
}

pub(super) fn kind_about(kind: EffectKind) -> &'static str {
    match kind {
        EffectKind::Equaliser => t!("audio-effects-about-equaliser"),
        EffectKind::Limiter => t!("audio-effects-about-limiter"),
        EffectKind::Compressor => t!("audio-effects-about-compressor"),
        EffectKind::NoiseSuppression => t!("audio-effects-about-noise"),
        EffectKind::VoiceCleanup => t!("audio-effects-about-voice"),
        EffectKind::SpeakerCorrection => t!("audio-effects-about-speaker"),
    }
}

/// What the editor says under a kind's sliders.
pub(super) fn about_effect(kind: EffectKind) -> Option<&'static str> {
    (kind != EffectKind::Equaliser).then(|| kind_about(kind))
}

/// The hint a parameter's row shows under its control, if it has one.
pub(super) fn param_hint(kind: EffectKind, spec: &ParamSpec) -> Option<&'static str> {
    match (kind, spec.key) {
        (EffectKind::NoiseSuppression, "strength") => Some(t!("audio-effects-hint-strength")),
        (EffectKind::NoiseSuppression, "threshold") => Some(t!("audio-effects-hint-threshold")),
        (EffectKind::NoiseSuppression, "grace") => Some(t!("audio-effects-hint-grace")),
        _ => None,
    }
}

pub(super) fn side_label(side: EffectSide) -> &'static str {
    match side {
        EffectSide::Output => t!("audio-effects-side-output"),
        EffectSide::Input => t!("audio-effects-side-input"),
    }
}

pub(super) fn band_label(kind: BandType) -> &'static str {
    match kind {
        BandType::LowShelf => t!("audio-effects-band-low-shelf"),
        BandType::Peaking => t!("audio-effects-band-peak"),
        BandType::HighShelf => t!("audio-effects-band-high-shelf"),
        BandType::LowPass => t!("audio-effects-band-low-pass"),
        BandType::HighPass => t!("audio-effects-band-high-pass"),
    }
}

pub(super) fn param_label(kind: EffectKind, spec: &ParamSpec) -> &'static str {
    match (kind, spec.key) {
        (EffectKind::Limiter, "input-gain") => t!("audio-effects-param-input-gain"),
        (EffectKind::Limiter, "limit") => t!("audio-effects-param-limit"),
        (EffectKind::Limiter | EffectKind::Compressor, "release") => {
            t!("audio-effects-param-release")
        }
        (EffectKind::Compressor, "threshold") => t!("audio-effects-param-threshold"),
        (EffectKind::Compressor, "ratio") => t!("audio-effects-param-ratio"),
        (EffectKind::Compressor, "attack") => t!("audio-effects-param-attack"),
        (EffectKind::Compressor, "knee") => t!("audio-effects-param-knee"),
        (EffectKind::Compressor, "makeup") => t!("audio-effects-param-makeup"),
        (EffectKind::NoiseSuppression, "threshold") => t!("audio-effects-param-voice-threshold"),
        (EffectKind::NoiseSuppression, "grace") => t!("audio-effects-param-grace"),
        (EffectKind::NoiseSuppression, "strength") => t!("audio-effects-param-strength"),
        (EffectKind::VoiceCleanup, "noise-suppression") => t!("audio-effects-kind-noise"),
        (EffectKind::VoiceCleanup, "transient-suppression") => t!("audio-effects-param-clicks"),
        (EffectKind::VoiceCleanup, "high-pass") => t!("audio-effects-param-rumble"),
        (EffectKind::VoiceCleanup, "gain-control") => t!("audio-effects-param-auto-gain"),
        (EffectKind::SpeakerCorrection, "gain") => t!("audio-effects-param-output-gain"),
        (EffectKind::SpeakerCorrection, "highpass-freq") => t!("audio-effects-param-highpass"),
        _ => spec.key,
    }
}
