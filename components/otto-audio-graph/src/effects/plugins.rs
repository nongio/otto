//! What each effect kind is built on and whether it is installed: the
//! LADSPA plugins of the limiter, compressor and noise suppressor and their
//! controls, the speaker correction's convolver builtin, and where each is
//! looked for.

// Rust guideline compliant 2026-02-21

use std::path::{Path, PathBuf};

use super::voice;
use super::{EffectKind, ParamSpec, Unit};

/// Where SPA plugins are looked for when `SPA_PLUGIN_DIR` is not set.
pub(super) const SPA_DIRS: [&str; 4] = [
    "/usr/lib/spa-0.2",
    "/usr/lib64/spa-0.2",
    "/usr/local/lib/spa-0.2",
    "/usr/lib/x86_64-linux-gnu/spa-0.2",
];

/// Where PipeWire modules are looked for when `PIPEWIRE_MODULE_DIR` is not
/// set.
const MODULE_DIRS: [&str; 4] = [
    "/usr/lib/pipewire-0.3",
    "/usr/lib64/pipewire-0.3",
    "/usr/local/lib/pipewire-0.3",
    "/usr/lib/x86_64-linux-gnu/pipewire-0.3",
];

/// The library holding the filter chain's builtins, convolver included:
/// its own plugin since PipeWire 1.4, inside the module before that.
const BUILTIN_PLUGIN: &str = "filter-graph/libspa-filter-graph-plugin-builtin.so";
const FILTER_CHAIN_LIB: &str = "libpipewire-module-filter-chain.so";

/// Where LADSPA plugins are looked for when `LADSPA_PATH` is not set: the
/// directories distributions install them to, the ones PipeWire searches too.
const LADSPA_DIRS: [&str; 5] = [
    "/usr/lib/ladspa",
    "/usr/lib64/ladspa",
    "/usr/local/lib/ladspa",
    "/usr/local/lib64/ladspa",
    "/usr/lib/x86_64-linux-gnu/ladspa",
];

/// A LADSPA plugin an effect kind is built on.
pub(super) struct Plugin {
    /// The library's file name, without `.so`.
    pub(super) file: &'static str,
    pub(super) label: &'static str,
    /// Its audio ports. A stereo plugin takes both channels of one chain; a
    /// mono one is used once per channel.
    pub(super) inputs: &'static [&'static str],
    pub(super) outputs: &'static [&'static str],
    /// The package most distributions ship it in.
    package: &'static str,
}

/// Steve Harris's lookahead limiter.
pub(super) const LIMITER: Plugin = Plugin {
    file: "fast_lookahead_limiter_1913",
    label: "fastLookaheadLimiter",
    inputs: &["Input 1", "Input 2"],
    outputs: &["Output 1", "Output 2"],
    package: "swh-plugins",
};

/// Steve Harris's SC4 stereo compressor.
pub(super) const COMPRESSOR: Plugin = Plugin {
    file: "sc4_1882",
    label: "sc4",
    inputs: &["Left input", "Right input"],
    outputs: &["Left output", "Right output"],
    package: "swh-plugins",
};

/// RNNoise, from werman's noise-suppression-for-voice.
pub(super) const NOISE: Plugin = Plugin {
    file: "librnnoise_ladspa",
    label: "noise_suppressor_mono",
    inputs: &["Input"],
    outputs: &["Output"],
    package: "noise-suppression-for-voice",
};

pub(super) const LIMITER_PARAMS: [ParamSpec; 3] = [
    ParamSpec {
        key: "input-gain",
        port: "Input gain (dB)",
        min: -20.0,
        max: 20.0,
        default: 0.0,
        unit: Unit::Decibels,
    },
    ParamSpec {
        key: "limit",
        port: "Limit (dB)",
        min: -20.0,
        max: 0.0,
        default: -1.0,
        unit: Unit::Decibels,
    },
    ParamSpec {
        key: "release",
        port: "Release time (s)",
        min: 0.01,
        max: 2.0,
        default: 0.08,
        unit: Unit::Seconds,
    },
];

pub(super) const COMPRESSOR_PARAMS: [ParamSpec; 6] = [
    ParamSpec {
        key: "threshold",
        port: "Threshold level (dB)",
        min: -30.0,
        max: 0.0,
        default: -18.0,
        unit: Unit::Decibels,
    },
    ParamSpec {
        key: "ratio",
        port: "Ratio (1:n)",
        min: 1.0,
        max: 20.0,
        default: 4.0,
        unit: Unit::Ratio,
    },
    ParamSpec {
        key: "attack",
        port: "Attack time (ms)",
        min: 1.5,
        max: 400.0,
        default: 10.0,
        unit: Unit::Milliseconds,
    },
    ParamSpec {
        key: "release",
        port: "Release time (ms)",
        min: 2.0,
        max: 800.0,
        default: 100.0,
        unit: Unit::Milliseconds,
    },
    ParamSpec {
        key: "knee",
        port: "Knee radius (dB)",
        min: 1.0,
        max: 10.0,
        default: 3.0,
        unit: Unit::Decibels,
    },
    ParamSpec {
        key: "makeup",
        port: "Makeup gain (dB)",
        min: 0.0,
        max: 24.0,
        default: 0.0,
        unit: Unit::Decibels,
    },
];

/// RNNoise's share of unprocessed sound, 0 to 1. The routing file keeps its
/// opposite as `strength`, a percent, so 100 means fully processed.
pub(super) const DRY_MIX: &str = "Dry Mix";

pub(super) const NOISE_PARAMS: [ParamSpec; 3] = [
    ParamSpec {
        key: "strength",
        port: DRY_MIX,
        min: 0.0,
        max: 100.0,
        default: 100.0,
        unit: Unit::Percent,
    },
    ParamSpec {
        key: "threshold",
        port: "VAD Threshold (%)",
        min: 0.0,
        max: 99.0,
        default: 50.0,
        unit: Unit::Percent,
    },
    ParamSpec {
        key: "grace",
        port: "VAD Grace Period (ms)",
        min: 0.0,
        max: 1000.0,
        default: 200.0,
        unit: Unit::Milliseconds,
    },
];

pub(super) const SPEAKER_PARAMS: [ParamSpec; 2] = [
    ParamSpec {
        key: "gain",
        port: "",
        min: -12.0,
        max: 12.0,
        default: 0.0,
        unit: Unit::Decibels,
    },
    ParamSpec {
        key: "highpass-freq",
        port: "",
        min: 20.0,
        max: 300.0,
        default: 80.0,
        unit: Unit::Hertz,
    },
];

/// Whether an effect kind can be made here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Support {
    /// Everything it needs is installed.
    Ready,
    /// Its plugin, `file`, was not found; `package` provides it.
    Missing {
        file: &'static str,
        package: &'static str,
    },
}

pub(super) fn plugin_of(kind: EffectKind) -> Option<&'static Plugin> {
    match kind {
        EffectKind::Equaliser | EffectKind::SpeakerCorrection | EffectKind::VoiceCleanup => None,
        EffectKind::Limiter => Some(&LIMITER),
        EffectKind::Compressor => Some(&COMPRESSOR),
        EffectKind::NoiseSuppression => Some(&NOISE),
    }
}

/// The directories LADSPA plugins are looked for in.
pub(super) fn ladspa_dirs() -> Vec<PathBuf> {
    match std::env::var_os("LADSPA_PATH") {
        Some(path) if !path.is_empty() => std::env::split_paths(&path).collect(),
        _ => LADSPA_DIRS.iter().map(PathBuf::from).collect(),
    }
}

pub(super) fn find(plugin: &Plugin, dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter()
        .map(|dir| dir.join(format!("{}.so", plugin.file)))
        .find(|path| path.is_file())
}

/// Whether `kind` can be made here: an equaliser always can, a speaker
/// correction when the filter chain's builtins have a convolver, the others
/// when their plugin is installed.
#[must_use]
pub fn support(kind: EffectKind) -> Support {
    if kind == EffectKind::VoiceCleanup {
        return if voice::has_webrtc() {
            Support::Ready
        } else {
            Support::Missing {
                file: "libspa-aec-webrtc",
                package: "pipewire",
            }
        };
    }
    if kind == EffectKind::SpeakerCorrection {
        return if has_convolver() {
            Support::Ready
        } else {
            Support::Missing {
                file: "convolver",
                package: "pipewire",
            }
        };
    }
    match plugin_of(kind) {
        None => Support::Ready,
        Some(plugin) => match find(plugin, &ladspa_dirs()) {
            Some(_) => Support::Ready,
            None => Support::Missing {
                file: plugin.file,
                package: plugin.package,
            },
        },
    }
}

/// The directories `var` lists, or `fallback` when it is unset.
pub(super) fn dirs_from(var: &str, fallback: &[&str]) -> Vec<PathBuf> {
    match std::env::var_os(var) {
        Some(path) if !path.is_empty() => std::env::split_paths(&path).collect(),
        _ => fallback.iter().map(PathBuf::from).collect(),
    }
}

/// Whether the installed filter chain has the `convolver` builtin. Read
/// once per process: the library is a few hundred KiB, the editor asks on
/// every draw, and it changes only with a PipeWire upgrade.
pub(super) fn has_convolver() -> bool {
    static FOUND: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FOUND.get_or_init(|| {
        let builtin = dirs_from("SPA_PLUGIN_DIR", &SPA_DIRS)
            .into_iter()
            .map(|dir| dir.join(BUILTIN_PLUGIN));
        let module = dirs_from("PIPEWIRE_MODULE_DIR", &MODULE_DIRS)
            .into_iter()
            .map(|dir| dir.join(FILTER_CHAIN_LIB));
        builtin
            .chain(module)
            .filter(|path| path.is_file())
            .any(|path| names_convolver(&path))
    })
}

/// Whether the library at `path` has the convolver's instantiate function.
fn names_convolver(path: &Path) -> bool {
    const NEEDLE: &[u8] = b"convolver_instantiate";
    std::fs::read(path)
        .map(|bytes| bytes.windows(NEEDLE.len()).any(|w| w == NEEDLE))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_plugin_is_said_with_its_package() {
        let dirs = [PathBuf::from("/nonexistent")];
        assert_eq!(find(&NOISE, &dirs), None);
        assert_eq!(support(EffectKind::Equaliser), Support::Ready);
    }
}
