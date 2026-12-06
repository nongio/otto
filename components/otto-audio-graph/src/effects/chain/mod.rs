//! The filter chain behind each effect: the module's arguments, and the
//! controls that change it live. What each kind is built on, and whether it
//! is installed, is `plugins.rs`.
//!
//! Every chain has the same shape, one copy per channel:
//!
//! ```text
//! in ──► [the effect] ──► mix "In 1" (× preamp)
//! ```
//!
//! An effect that is off is not made, so a chain is always on. An equaliser is
//! [`MAX_BANDS`] PipeWire `bq_raw` filters in a row whose coefficients come
//! from `biquad.rs`; unused ones pass sound unchanged. A limiter and a
//! compressor are the SWH LADSPA plugins, noise suppression the RNNoise one;
//! they are found on the LADSPA path, and an effect whose plugin is missing
//! is not made.
//!
//! A speaker correction is PipeWire's builtins only:
//!
//! ```text
//! in ──► hp0 ──► hp1 ──► convolver ──► mix "In 1" (wet, × output gain)
//! ```
//!
//! `hp0` and `hp1` are `bq_raw` biquads making a 24 dB/octave Butterworth
//! high-pass, or passing sound unchanged while the high-pass is off. The
//! convolver reads the impulse response file once, when the chain is made,
//! resampling it to the chain's rate; channel `n` of the chain uses channel
//! `n` of the file (a mono file's one channel for every channel). With no
//! file chosen it is PipeWire's `/dirac`, which passes sound unchanged.
//!
//! A voice cleanup is no filter chain but PipeWire's echo canceller; see
//! `voice.rs`.

// Rust guideline compliant 2026-02-21

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::biquad::Coefficients;
use super::plugins::{find, ladspa_dirs, plugin_of, Plugin, DRY_MIX, SPEAKER_PARAMS};
use super::voice::{self, ECHO_CANCEL_MODULE};
use super::{Band, BandType, Effect, EffectKind, EffectSide, ParamSpec, EFFECT_RATE, MAX_BANDS};
use crate::module::quoted;

/// The module every effect but a voice cleanup is made with.
const FILTER_CHAIN_MODULE: &str = "libpipewire-module-filter-chain";

/// The file the convolver passes sound unchanged with, a PipeWire builtin.
const DIRAC: &str = "/dirac";

/// The Qs of the two biquads of a 4th-order Butterworth high-pass.
const HIGHPASS_QS: [f32; 2] = [0.541_196_1, 1.306_563];

/// The module `effect` is made with.
pub(crate) fn module(effect: &Effect) -> &'static str {
    if effect.kind == EffectKind::VoiceCleanup {
        ECHO_CANCEL_MODULE
    } else {
        FILTER_CHAIN_MODULE
    }
}

/// The node names inside the chain.
fn input_node(channel: u32) -> String {
    format!("in_{channel}")
}
fn mix_node(channel: u32) -> String {
    format!("mix_{channel}")
}
fn band_node(slot: usize, channel: u32) -> String {
    format!("eq{slot}_{channel}")
}
fn highpass_node(slot: usize, channel: u32) -> String {
    format!("hp{slot}_{channel}")
}
fn convolver_node(channel: u32) -> String {
    format!("conv_{channel}")
}
/// A stereo plugin's single node, or a mono plugin's node for `channel`.
fn plugin_node(plugin: &Plugin, channel: u32) -> String {
    if plugin.inputs.len() > 1 {
        "fx".to_string()
    } else {
        format!("fx_{channel}")
    }
}

/// Every control of `effect`'s chain and its value, as `node:port`.
pub(crate) fn controls(effect: &Effect) -> Vec<(String, f32)> {
    let mut out = Vec::new();
    if effect.kind == EffectKind::VoiceCleanup {
        return out;
    }
    let channels = effect.channels();
    let wet = match effect.kind {
        EffectKind::Equaliser => 10f32.powf(effect.preamp / 20.0),
        EffectKind::SpeakerCorrection => 10f32.powf(effect.param(&SPEAKER_PARAMS[0]) / 20.0),
        _ => 1.0,
    };
    for channel in 0..channels {
        out.push((format!("{}:Gain 1", mix_node(channel)), wet));
    }
    let rate = f64::from(EFFECT_RATE);
    let biquad = |out: &mut Vec<(String, f32)>, node: &str, c: Coefficients| {
        let values = [
            ("b0", c.b0),
            ("b1", c.b1),
            ("b2", c.b2),
            ("a0", 1.0),
            ("a1", c.a1),
            ("a2", c.a2),
        ];
        for (port, value) in values {
            out.push((format!("{node}:{port}"), value as f32));
        }
    };
    if effect.kind == EffectKind::SpeakerCorrection {
        let freq = effect.param(&SPEAKER_PARAMS[1]);
        for (slot, q) in HIGHPASS_QS.iter().enumerate() {
            let c = if effect.highpass {
                let band = Band {
                    kind: BandType::HighPass,
                    freq,
                    gain: 0.0,
                    q: *q,
                };
                Coefficients::of(&band, rate)
            } else {
                Coefficients::IDENTITY
            };
            for channel in 0..channels {
                biquad(&mut out, &highpass_node(slot, channel), c);
            }
        }
        return out;
    }
    match plugin_of(effect.kind) {
        None => {
            for slot in 0..MAX_BANDS {
                let c = effect
                    .bands
                    .get(slot)
                    .map_or(Coefficients::IDENTITY, |b| Coefficients::of(b, rate));
                for channel in 0..channels {
                    biquad(&mut out, &band_node(slot, channel), c);
                }
            }
        }
        Some(plugin) => {
            let mut nodes: Vec<String> = (0..channels).map(|c| plugin_node(plugin, c)).collect();
            nodes.dedup();
            for node in nodes {
                for spec in effect.kind.params() {
                    let value = port_value(spec, effect.param(spec));
                    out.push((format!("{node}:{}", spec.port), value));
                }
            }
        }
    }
    out
}

/// The value `spec`'s control port takes for `value`, as the routing file
/// keeps it.
fn port_value(spec: &ParamSpec, value: f32) -> f32 {
    if spec.port == DRY_MIX {
        1.0 - value / 100.0
    } else {
        value
    }
}

/// The node and port halves of a control's `node:port` name.
fn split_control(name: &str) -> (&str, &str) {
    name.split_once(':').unwrap_or((name, ""))
}

/// What processes the sound between a chain's input and its mixer.
enum Body<'a> {
    /// [`MAX_BANDS`] `bq_raw` biquads per channel.
    Equaliser,
    /// A LADSPA plugin, at its path.
    Plugin(&'static Plugin, &'a Path),
    /// Two high-pass biquads and a convolver reading this file.
    Convolver(&'a str),
}

/// Why an effect cannot be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Unmade {
    /// Its LADSPA plugin is not installed.
    NoPlugin,
    /// Its impulse response file is not there.
    NoImpulse(PathBuf),
}

/// The arguments `libpipewire-module-filter-chain` takes for `effect`.
pub(crate) fn args(effect: &Effect) -> Result<String, Unmade> {
    if effect.kind == EffectKind::VoiceCleanup {
        if !voice::has_webrtc() {
            return Err(Unmade::NoPlugin);
        }
        return Ok(voice::args(effect));
    }
    if effect.kind == EffectKind::SpeakerCorrection {
        return match effect.impulse_path() {
            None => Ok(args_with(effect, &Body::Convolver(DIRAC))),
            // A missing file would fail the chain each time it is made.
            Some(path) if !path.is_file() => Err(Unmade::NoImpulse(path)),
            Some(path) => Ok(args_with(effect, &Body::Convolver(&path.to_string_lossy()))),
        };
    }
    match plugin_of(effect.kind) {
        None => Ok(args_with(effect, &Body::Equaliser)),
        Some(plugin) => {
            let path = find(plugin, &ladspa_dirs()).ok_or(Unmade::NoPlugin)?;
            Ok(args_with(effect, &Body::Plugin(plugin, &path)))
        }
    }
}

fn args_with(effect: &Effect, body: &Body<'_>) -> String {
    let channels = effect.channels();
    let controls = controls(effect);
    let control_block = |node: &str| -> String {
        let mut block = String::from("control = {");
        for (name, value) in &controls {
            let (n, port) = split_control(name);
            if n == node {
                let _ = write!(block, " {} = {}", quoted(port), number(*value));
            }
        }
        block.push_str(" }");
        block
    };
    let mut nodes = Vec::new();
    let mut links = Vec::new();
    let link = |links: &mut Vec<String>, from: String, to: String| {
        links.push(format!(
            "{{ output = {} input = {} }}",
            quoted(&from),
            quoted(&to)
        ));
    };
    for channel in 0..channels {
        nodes.push(format!(
            "{{ type = builtin name = {} label = copy }}",
            input_node(channel)
        ));
        let mix = mix_node(channel);
        nodes.push(format!(
            "{{ type = builtin name = {mix} label = mixer {} }}",
            control_block(&mix)
        ));
    }
    match *body {
        Body::Convolver(file) => {
            for channel in 0..channels {
                let mut from = format!("{}:Out", input_node(channel));
                for slot in 0..HIGHPASS_QS.len() {
                    let node = highpass_node(slot, channel);
                    nodes.push(format!(
                        "{{ type = builtin name = {node} label = bq_raw {} {} }}",
                        raw_config(&controls, &node),
                        control_block(&node)
                    ));
                    link(&mut links, from, format!("{node}:In"));
                    from = format!("{node}:Out");
                }
                let conv = convolver_node(channel);
                nodes.push(format!(
                    "{{ type = builtin name = {conv} label = convolver \
                     config = {{ filename = {} channel = {channel} }} }}",
                    quoted(file)
                ));
                link(&mut links, from, format!("{conv}:In"));
                link(
                    &mut links,
                    format!("{conv}:Out"),
                    format!("{}:In 1", mix_node(channel)),
                );
            }
        }
        Body::Equaliser => {
            for channel in 0..channels {
                let mut from = format!("{}:Out", input_node(channel));
                for slot in 0..MAX_BANDS {
                    let node = band_node(slot, channel);
                    nodes.push(format!(
                        "{{ type = builtin name = {node} label = bq_raw {} {} }}",
                        raw_config(&controls, &node),
                        control_block(&node)
                    ));
                    link(&mut links, from, format!("{node}:In"));
                    from = format!("{node}:Out");
                }
                link(&mut links, from, format!("{}:In 1", mix_node(channel)));
            }
        }
        Body::Plugin(plugin, path) => {
            let mut made: Vec<String> = Vec::new();
            for channel in 0..channels {
                let node = plugin_node(plugin, channel);
                if !made.contains(&node) {
                    nodes.push(format!(
                        "{{ type = ladspa name = {node} plugin = {} label = {} {} }}",
                        quoted(&path.to_string_lossy()),
                        quoted(plugin.label),
                        control_block(&node)
                    ));
                    made.push(node.clone());
                }
            }
            if plugin.inputs.len() > 1 {
                // One stereo instance: each of its inputs takes a channel,
                // the first channel again when there is only one.
                for (index, port) in plugin.inputs.iter().enumerate() {
                    let channel = (index as u32).min(channels - 1);
                    link(
                        &mut links,
                        format!("{}:Out", input_node(channel)),
                        format!("fx:{port}"),
                    );
                }
                for channel in 0..channels {
                    let port = plugin.outputs[(channel as usize).min(plugin.outputs.len() - 1)];
                    link(
                        &mut links,
                        format!("fx:{port}"),
                        format!("{}:In 1", mix_node(channel)),
                    );
                }
            } else {
                for channel in 0..channels {
                    let node = plugin_node(plugin, channel);
                    link(
                        &mut links,
                        format!("{}:Out", input_node(channel)),
                        format!("{node}:{}", plugin.inputs[0]),
                    );
                    link(
                        &mut links,
                        format!("{node}:{}", plugin.outputs[0]),
                        format!("{}:In 1", mix_node(channel)),
                    );
                }
            }
        }
    }
    let inputs: Vec<String> = (0..channels)
        .map(|c| quoted(&format!("{}:In", input_node(c))))
        .collect();
    let outputs: Vec<String> = (0..channels)
        .map(|c| quoted(&format!("{}:Out", mix_node(c))))
        .collect();
    let positions = crate::virtual_devices::positions(channels).join(" ");
    let name = quoted(&effect.name);
    // The device side targets its device. While the device is gone the
    // session manager plays it on the default, as it does any stream, and
    // moves it back when the device returns. It is never told to wait
    // unlinked instead: the session manager fails such a stream, which takes
    // the whole chain down.
    let device_side = format!(
        "{{ node.name = {} target.object = {} node.passive = true \
         state.restore-target = false state.restore-props = false }}",
        quoted(&effect.stream_name()),
        quoted(&effect.device),
    );
    let (class, capture, playback) = match effect.side {
        EffectSide::Output => ("Audio/Sink", None, Some(device_side)),
        EffectSide::Input => ("Audio/Source", Some(device_side), None),
    };
    // The side apps see; never chosen as a default on its own.
    let app_side = format!(
        "{{ node.name = {} media.class = {class} priority.session = 0 }}",
        quoted(&effect.node_name())
    );
    format!(
        "{{ node.description = {name} media.name = {name} audio.rate = {EFFECT_RATE} \
         audio.channels = {channels} audio.position = [ {positions} ] \
         filter.graph = {{ nodes = [ {} ] links = [ {} ] inputs = [ {} ] outputs = [ {} ] }} \
         capture.props = {} playback.props = {} }}",
        nodes.join(" "),
        links.join(" "),
        inputs.join(" "),
        outputs.join(" "),
        capture.unwrap_or_else(|| app_side.clone()),
        playback.unwrap_or(app_side),
    )
}

/// The `config` a `bq_raw` filter cannot start without: its coefficients
/// at the rate effects run at, the same values its controls carry.
fn raw_config(controls: &[(String, f32)], node: &str) -> String {
    let mut config = format!("config = {{ coefficients = [ {{ rate = {EFFECT_RATE}");
    for (name, value) in controls {
        let (n, port) = split_control(name);
        if n == node {
            let _ = write!(config, " {port} = {}", number(*value));
        }
    }
    config.push_str(" } ] }");
    config
}

/// A float as SPA JSON writes it.
fn number(value: f32) -> String {
    if value.is_finite() {
        format!("{value}")
    } else {
        "0".to_string()
    }
}

#[cfg(test)]
mod tests;
