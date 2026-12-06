//! Effects: equalisers, limiters, compressors, noise suppression, voice
//! cleanup and speaker correction the service hosts as PipeWire filter
//! chains, voice cleanup as PipeWire's echo canceller.
//!
//! An effect sits on a device. An **output** effect is a sink apps play into,
//! whose processed sound plays on its device; an **input** effect records
//! from its device and is a source apps record from. A device can be another
//! effect of the same side, which chains them.
//!
//! Each is kept in the routing file as an [`Effect`]:
//!
//! ```toml
//! [[effect]]
//! id = "headphone-eq"
//! name = "Headphone EQ"
//! kind = "equaliser"
//! side = "output"
//! device = "bluez_output.AC_80_0A_00_00_00.1"
//! enabled = true
//! preamp = -4.0
//!
//! [[effect.band]]
//! type = "low-shelf"
//! freq = 105.0
//! gain = 4.0
//! q = 0.7
//! ```
//!
//! The service makes each with `libpipewire-module-filter-chain`, loaded into
//! its own context (see `chain.rs` for the graph and `made.rs` for the
//! thread). Every value a person edits is a control of the chain and is
//! changed live through the filter node's `Props`; only a new kind, side,
//! device, name or impulse response makes the chain again. An effect turned
//! off is not made at all (see [`Routing::made_effects`](crate::Routing::made_effects)).
//!
//! A speaker correction keeps its impulse response by file name, in
//! `$XDG_DATA_HOME/otto/audio/impulses/` (see `impulse.rs`):
//!
//! ```toml
//! [[effect]]
//! id = "speaker-correction"
//! name = "Speaker correction"
//! kind = "speaker-correction"
//! side = "output"
//! device = "alsa_output.pci-0000_00_1f.3.analog-stereo"
//! impulse = "IR_22ms_27dB_5t_15s_0c.irs"
//! highpass = true
//!
//! [effect.params]
//! gain = 6.0
//! highpass-freq = 60.0
//! ```

// Rust guideline compliant 2026-02-21

mod autoeq;
mod biquad;
mod chain;
mod easyeffects;
mod impulse;
mod listen;
mod made;
mod placement;
mod plugins;
mod voice;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::model::Node;

pub use autoeq::{parse_autoeq, AutoEq, AutoEqError};
pub use biquad::{response_db, Coefficients};
pub use easyeffects::{
    find_kernel, parse_easyeffects, EasyEffects, EasyEffectsError, EasyEffectsLimiter,
};
pub use impulse::{import_impulse, impulses_dir, ImpulseError, MAX_IMPULSE_BYTES};
pub(crate) use listen::Listening;
pub(crate) use made::{set_controls, Made};
pub(crate) use placement::made_effects;
pub use plugins::{support, Support};

/// What every effect's node names start with.
pub const EFFECT_PREFIX: &str = "otto-effect.";

/// The most bands an equaliser has. The chain always holds this many
/// filters per channel, unused ones passing sound unchanged, so adding and
/// removing a band never makes the chain again.
pub const MAX_BANDS: usize = 10;

/// The sample rate every effect runs at, in Hz. The equaliser's coefficients
/// are computed for it, and noise suppression needs it; the server resamples
/// around the chain when the engine runs at another rate.
pub const EFFECT_RATE: u32 = 48_000;

/// The lowest and highest frequency a band may have, in Hz.
pub const MIN_FREQ: f32 = 20.0;
pub const MAX_FREQ: f32 = 20_000.0;
/// The gain range of a band and of the preamp, in dB.
pub const MAX_GAIN: f32 = 24.0;
/// The range of a band's Q.
pub const MIN_Q: f32 = 0.1;
pub const MAX_Q: f32 = 10.0;

/// What an effect does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EffectKind {
    /// A parametric equaliser of up to [`MAX_BANDS`] bands and a preamp.
    Equaliser,
    /// Keeps peaks under a ceiling.
    Limiter,
    /// Evens out loud and quiet passages.
    Compressor,
    /// Takes background noise out of a voice.
    NoiseSuppression,
    /// An impulse response convolved with the sound, after an optional
    /// high-pass: the tuning a laptop's maker ships for its speakers, or a
    /// room correction.
    SpeakerCorrection,
    /// WebRTC's voice processing on a microphone: takes out what the
    /// speakers play, and as its switches say, steady noise, rumble and
    /// uneven loudness.
    VoiceCleanup,
}

impl EffectKind {
    /// Every kind, in the order they are offered.
    pub const ALL: [Self; 6] = [
        Self::Equaliser,
        Self::Limiter,
        Self::Compressor,
        Self::NoiseSuppression,
        Self::VoiceCleanup,
        Self::SpeakerCorrection,
    ];

    /// Whether it only makes sense on a microphone.
    #[must_use]
    pub fn input_only(self) -> bool {
        matches!(self, Self::NoiseSuppression | Self::VoiceCleanup)
    }

    /// The parameters this kind has besides On; an equaliser's are its
    /// bands and preamp instead.
    #[must_use]
    pub fn params(self) -> &'static [ParamSpec] {
        match self {
            Self::Equaliser => &[],
            Self::Limiter => &plugins::LIMITER_PARAMS,
            Self::Compressor => &plugins::COMPRESSOR_PARAMS,
            Self::NoiseSuppression => &plugins::NOISE_PARAMS,
            Self::SpeakerCorrection => &plugins::SPEAKER_PARAMS,
            Self::VoiceCleanup => &voice::VOICE_PARAMS,
        }
    }
}

/// Which way sound goes through an effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EffectSide {
    /// Apps play into it, and it plays on its device.
    Output,
    /// It records from its device, and apps record from it.
    Input,
}

/// The unit a parameter is shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Decibels,
    Milliseconds,
    Seconds,
    /// A ratio, `1:n`.
    Ratio,
    Percent,
    Hertz,
    /// On (1) or off (0), shown as a switch.
    Switch,
}

/// One parameter of a limiter, compressor, noise suppressor or voice
/// cleanup.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamSpec {
    /// What the routing file calls it.
    pub key: &'static str,
    /// The plugin's control port it sets; empty for a value the chain
    /// applies elsewhere (a speaker correction's gain and high-pass).
    pub(crate) port: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub unit: Unit,
}

/// The kind of one equaliser band.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BandType {
    LowShelf,
    Peaking,
    HighShelf,
    LowPass,
    HighPass,
}

impl BandType {
    /// Every type, in the order they are offered.
    pub const ALL: [Self; 5] = [
        Self::LowShelf,
        Self::Peaking,
        Self::HighShelf,
        Self::LowPass,
        Self::HighPass,
    ];

    /// Whether the band's gain does anything; a pass filter has none.
    #[must_use]
    pub fn has_gain(self) -> bool {
        !matches!(self, Self::LowPass | Self::HighPass)
    }
}

/// One equaliser band.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Band {
    #[serde(rename = "type")]
    pub kind: BandType,
    /// The centre or corner frequency, in Hz.
    pub freq: f32,
    /// In dB; ignored by a pass filter.
    #[serde(default)]
    pub gain: f32,
    pub q: f32,
}

impl Band {
    /// This band, with every value inside its range.
    #[must_use]
    pub fn clamped(self) -> Self {
        Self {
            kind: self.kind,
            freq: finite_or(self.freq, 1000.0).clamp(MIN_FREQ, MAX_FREQ),
            gain: finite_or(self.gain, 0.0).clamp(-MAX_GAIN, MAX_GAIN),
            q: finite_or(self.q, 0.707).clamp(MIN_Q, MAX_Q),
        }
    }
}

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        fallback
    }
}

/// The bands a new equaliser starts with, and what the Flat preset puts
/// back: a shelf at each end and three peaks between, all at 0 dB.
#[must_use]
pub fn flat_bands() -> Vec<Band> {
    let band = |kind, freq, q| Band {
        kind,
        freq,
        gain: 0.0,
        q,
    };
    vec![
        band(BandType::LowShelf, 105.0, 0.7),
        band(BandType::Peaking, 250.0, 1.0),
        band(BandType::Peaking, 1000.0, 1.0),
        band(BandType::Peaking, 3000.0, 1.0),
        band(BandType::HighShelf, 8000.0, 0.7),
    ]
}

fn yes() -> bool {
    true
}

/// One effect, as the routing file keeps it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    /// What its node names are made from; never changes once made.
    pub id: String,
    /// The name apps and the Sound pane show.
    pub name: String,
    pub kind: EffectKind,
    pub side: EffectSide,
    /// The `node.name` of the device it sits on: a sink for an output
    /// effect, a source for an input one, or another effect's node.
    pub device: String,
    /// Off keeps every setting, but nothing is made for it: the sound
    /// passes between its device and the apps as if it were not there.
    #[serde(default = "yes")]
    pub enabled: bool,
    /// An equaliser's gain before its bands, in dB.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub preamp: f32,
    /// An equaliser's bands, at most [`MAX_BANDS`].
    #[serde(default, rename = "band", skip_serializing_if = "Vec::is_empty")]
    pub bands: Vec<Band>,
    /// The preset last applied, shown until a band is changed by hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    /// The values of the kind's [`ParamSpec`]s, by key; a missing one is at
    /// its default.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, f32>,
    /// A speaker correction's impulse response: a file name in
    /// [`impulses_dir`], or an absolute path written by hand. None passes
    /// the sound through the convolver unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub impulse: Option<String>,
    /// Whether a speaker correction cuts the lows below its `highpass-freq`
    /// before the impulse response.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub highpass: bool,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
fn is_zero(value: &f32) -> bool {
    *value == 0.0
}

impl Effect {
    /// The `node.name` apps see: the sink of an output effect, the source of
    /// an input one.
    #[must_use]
    pub fn node_name(&self) -> String {
        format!("{EFFECT_PREFIX}{}", self.id)
    }

    /// The `node.name` of its other side, the stream to or from its device.
    #[must_use]
    pub fn stream_name(&self) -> String {
        match self.side {
            EffectSide::Output => format!("{EFFECT_PREFIX}{}.play", self.id),
            EffectSide::Input => format!("{EFFECT_PREFIX}{}.rec", self.id),
        }
    }

    /// Whether `node` is one of its two nodes.
    #[must_use]
    pub fn owns(&self, node: &Node) -> bool {
        let name = node.name();
        name == self.node_name() || name == self.stream_name()
    }

    /// How many channels it processes: stereo for an output, mono for an
    /// input, since microphones are mono.
    #[must_use]
    pub fn channels(&self) -> u32 {
        match self.side {
            EffectSide::Output => 2,
            EffectSide::Input => 1,
        }
    }

    /// The value of parameter `spec`, inside its range.
    #[must_use]
    pub fn param(&self, spec: &ParamSpec) -> f32 {
        self.params
            .get(spec.key)
            .copied()
            .filter(|v| v.is_finite())
            .unwrap_or(spec.default)
            .clamp(spec.min, spec.max)
    }

    /// Whether switch parameter `spec` is on.
    #[must_use]
    pub fn switch(&self, spec: &ParamSpec) -> bool {
        self.param(spec) >= 0.5
    }

    /// What makes the chain itself; a change to any of it makes the chain
    /// again, while everything else is changed live. A voice cleanup has no
    /// live controls, so any change makes it again.
    pub(crate) fn same_chain(&self, other: &Self) -> bool {
        if self.kind == EffectKind::VoiceCleanup && self != other {
            return false;
        }
        self.id == other.id
            && self.name == other.name
            && self.kind == other.kind
            && self.side == other.side
            && self.device == other.device
            && self.impulse == other.impulse
    }

    /// Where its impulse response is read from, whether it exists or not.
    #[must_use]
    pub fn impulse_path(&self) -> Option<std::path::PathBuf> {
        impulse::resolve(self.impulse.as_deref()?)
    }

    /// Whether it sits on a device. One on none (an empty `device`) is a
    /// tuning kept for later: it stays in the file but is not made.
    #[must_use]
    pub fn is_placed(&self) -> bool {
        !self.device.is_empty()
    }

    /// Whether it is a device's tuning: an output equaliser or speaker
    /// correction, which shape how the device sounds.
    #[must_use]
    pub fn is_tuning(&self) -> bool {
        self.side == EffectSide::Output
            && matches!(
                self.kind,
                EffectKind::Equaliser | EffectKind::SpeakerCorrection
            )
    }

    /// The most an equaliser boosts any frequency, preamp included, in dB:
    /// above 0 dB a loud song clips. `None` for other kinds.
    #[must_use]
    pub fn peak_gain_db(&self) -> Option<f32> {
        if self.kind != EffectKind::Equaliser {
            return None;
        }
        // 20 Hz to 20 kHz, evenly on a log scale: fine enough to find the
        // top of a narrow peak within a fraction of a dB.
        const STEPS: u16 = 240;
        let peak = (0..=STEPS)
            .map(|step| {
                let freq =
                    MIN_FREQ * (MAX_FREQ / MIN_FREQ).powf(f32::from(step) / f32::from(STEPS));
                response_db(self.preamp, &self.bands, freq)
            })
            .fold(f32::MIN, f32::max);
        Some(peak)
    }
}

#[cfg(test)]
mod tests;
