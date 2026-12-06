//! The Effects section: the effects the audio service hosts, a list of them
//! by the device each sits on, a form to add one, and the selected one's
//! editor.
//!
//! An equaliser is edited on its response curve, computed from the very
//! biquads the service runs: drag a band's point for its frequency and gain,
//! scroll over it for its width (Q). Its cards scrub the same values. The
//! other kinds have a slider per parameter. A speaker correction also has
//! its impulse response file, chosen through the file chooser portal and
//! copied into Otto's data folder, and an EasyEffects preset import.
//!
//! Like Virtual devices, the section edits the routing file and the service
//! makes the effects. While a value is being dragged it is also set straight
//! on the effect's node, so it is heard at once, and the file is written
//! when the drag ends.
//!
//! This file holds the section's state, its actions and the layout of the
//! whole section; each part of it is drawn by a module of its own, and
//! `input` follows the pointer over all of them.

use std::sync::{Arc, Mutex};

use std::path::Path;

use otto_audio_graph::{
    find_kernel, flat_bands, import_impulse, parse_autoeq, parse_easyeffects, response_db, support,
    Band, BandType, EasyEffects, Effect, EffectKind, EffectSide, Endpoint, ParamSpec, Support,
    Unit, EFFECT_PREFIX, MAX_BANDS, MAX_FREQ, MAX_GAIN, MAX_Q, MIN_FREQ, MIN_Q,
};
use otto_kit::components::slider::{self, SliderInteraction};
use otto_kit::components::toggle::{self, ToggleInteraction};
use otto_kit::portal_file_chooser::{Outcome, Request, Rule};

use super::virtual_pane::wrap;
use super::*;

pub(super) use editor::{draw_arrow, draw_missing};

mod editor;
mod equaliser;
mod form;
mod hints;
mod import;
mod input;
mod labels;
mod levels;
mod list;
mod plot;
mod speaker;

/// The list of effects beside the editor.
const LIST_W: f32 = 232.0;
/// One effect in the list.
const ITEM_H: f32 = 50.0;
/// The editor's margin.
const PAD: f32 = 24.0;
/// The notice shown while the service is off, or a plugin is missing.
const NOTICE_H: f32 = 44.0;
/// One step of the chain line.
const STEP_H: f32 = 22.0;
/// The response card.
const RESPONSE_H: f32 = 260.0;
const RESPONSE_MIN_H: f32 = 180.0;
/// The band cards.
const BAND_CARD_MIN_W: f32 = 128.0;
const BAND_CARD_H: f32 = 100.0;
const BAND_GAP: f32 = 10.0;
/// One slider row of a limiter, compressor or noise suppressor.
const PARAM_ROW_H: f32 = 48.0;
/// The room a noise suppressor's Cleaned row keeps right of its meter for
/// Mic open / Muted.
const GATE_W: f32 = 100.0;
/// The line height of the text under an effect's sliders.
const TEXT_LINE_H: f32 = 16.0;
/// The room a slider's readout takes after it.
const PARAM_READOUT_W: f32 = 84.0;
/// The plot shows at least this many dB above and below 0, and grows in
/// [`DB_STEP`]s up to [`MAX_DB_RANGE`] to fit the curve and every band.
const DB_RANGE: f32 = 18.0;
const DB_STEP: f32 = 6.0;
const MAX_DB_RANGE: f32 = 48.0;
/// A band's point on the curve, and how far from it a press still takes it.
const POINT_R: f32 = 9.0;
const POINT_HIT: f32 = 14.0;
/// How much one point of scrolling widens or narrows a band (its Q).
const Q_PER_POINT: f32 = 0.006;
/// How far one point of horizontal scrubbing moves a value: frequency and Q
/// multiply by `exp(dx * SCRUB_RATIO)`, gains add `dx * SCRUB_DB`.
const SCRUB_RATIO: f32 = 0.01;
const SCRUB_DB: f32 = 0.05;
/// The largest file taken as an AutoEQ profile; a real one is under 1 KiB.
const MAX_IMPORT_BYTES: u64 = 256 * 1024;
/// The impulse response the preview's sample speaker correction names; a
/// file name, not shown translated.
const SAMPLE_IMPULSE: &str = "IR_22ms_27dB_5t_15s_0c.irs";
/// The new effect form's rows.
const FORM_KIND_H: f32 = 46.0;
const FORM_ROW_H: f32 = 44.0;
const FORM_LABEL_W: f32 = 78.0;
/// The frequencies the plot marks.
const GRID_FREQS: [f32; 8] = [50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0];

/// A value a band card or the response header scrubs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Field {
    Freq,
    Gain,
    Q,
    /// The equaliser's preamp; the band index is ignored.
    Preamp,
}

/// What a control in this section does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum EffectAction {
    /// Show the effect at this index of the routing's list.
    Select(usize),
    New,
    CancelNew,
    FormKind(EffectKind),
    FormSide(EffectSide),
    FormDeviceMenu,
    /// The device at this index of the menu just opened.
    FormDevice(usize),
    Create,
    /// The shown effect's On switch.
    Toggle,
    /// The On switch of the effect at this index of the routing's list,
    /// under its device in the Mixer.
    Enable(usize),
    Remove,
    PresetMenu,
    Flat,
    Import,
    /// A speaker correction's Choose File… for its impulse response.
    ChooseImpulse,
    /// A speaker correction's EasyEffects preset import.
    ImportPreset,
    /// A speaker correction's high-pass switch.
    Highpass,
    /// A band's point on the curve: dragged.
    Point(usize),
    /// A band's card: selects it.
    Band(usize),
    BandTypeMenu(usize),
    BandType(usize, BandType),
    RemoveBand(usize),
    AddBand,
    /// A value scrubbed by dragging sideways.
    Scrub(usize, Field),
    /// The slider of the parameter at this index.
    Param(usize),
    /// The switch of the parameter at this index.
    Switch(usize),
    /// Listen: play the effect on the default output, or stop.
    Listen,
    /// The plot itself, under the points.
    Plot,
}

/// A drag in progress in this section.
#[derive(Debug, Clone, Copy)]
enum EffectDrag {
    Point(usize),
    Scrub {
        band: usize,
        field: Field,
        from_x: f32,
        start: f32,
    },
    Param {
        index: usize,
        track: Rect,
    },
}

/// What a step of the chain line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    App,
    This,
    Other,
}

/// What a file dialog was opened for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ImportFor {
    AutoEq,
    Impulse,
    Preset,
}

/// What a file dialog came back with, for which effect, handed over from
/// the dialog's thread.
type ImportAnswer = (String, ImportFor, Outcome);

/// The section's own state.
pub(super) struct EffectsState {
    /// The id of the effect shown.
    selected: Option<String>,
    /// Whether the new effect form is shown instead of an effect.
    creating: bool,
    form_kind: EffectKind,
    form_side: EffectSide,
    /// The `node.name` the new effect will sit on.
    form_device: Option<String>,
    /// The devices the open pop-up offers, by `node.name`.
    device_choices: Vec<String>,
    /// Whether each kind can be made here, read when the form opens.
    supported: Vec<(EffectKind, Support)>,
    /// The band selected on the curve and in the cards.
    band: Option<usize>,
    drag: Option<EffectDrag>,
    /// A change heard live but not yet written to the routing file.
    unsaved: bool,
    /// Where the plot was last drawn, which a point drag maps through.
    plot: Rect,
    /// The dB above and below 0 the plot was last drawn with.
    range: f32,
    /// The answer of an import dialog, once there is one.
    import: Arc<Mutex<Option<ImportAnswer>>>,
    /// What the last import said, shown under the bands or the sliders.
    note: Option<String>,
    /// An EasyEffects preset whose impulse response was not found beside
    /// it, waiting for the person to choose it; by effect id.
    pending_preset: Option<(String, EasyEffects)>,
    /// The `--png` preview: its sample impulse response is not on disk.
    previewing: bool,
    /// The id of the effect played on the default output, while its
    /// editor is shown.
    listening: Option<String>,
}

impl EffectsState {
    /// Whether a change heard live waits to be saved.
    pub(super) fn unsaved(&self) -> bool {
        self.unsaved
    }

    /// Whether the section shows the `--png` preview's samples, which are
    /// not in the routing file.
    pub(super) fn previewing(&self) -> bool {
        self.previewing
    }
}

impl Default for EffectsState {
    fn default() -> Self {
        Self {
            selected: None,
            creating: false,
            form_kind: EffectKind::Equaliser,
            form_side: EffectSide::Output,
            form_device: None,
            device_choices: Vec::new(),
            supported: supported(),
            band: None,
            drag: None,
            unsaved: false,
            plot: Rect::from_xywh(0.0, 0.0, 0.0, 0.0),
            range: DB_RANGE,
            import: Arc::new(Mutex::new(None)),
            note: None,
            pending_preset: None,
            previewing: false,
            listening: None,
        }
    }
}

fn supported() -> Vec<(EffectKind, Support)> {
    EffectKind::ALL.iter().map(|k| (*k, support(*k))).collect()
}

impl Ui {
    pub(super) fn draw_effects(&mut self, canvas: &Canvas, theme: &Theme) {
        let content = self.content();
        let list = Rect::from_ltrb(
            content.left,
            content.top,
            content.left + LIST_W,
            content.bottom,
        );
        let main = Rect::from_ltrb(list.right, content.top, content.right, content.bottom);
        canvas.draw_rect(main, &fill(graph_view::canvas_ground(theme)));
        self.draw_effect_list(canvas, list, theme);

        let left = main.left + PAD;
        let right = main.right - PAD;
        let mut top = main.top + PAD;
        if self.service_down() {
            self.draw_service_notice(
                canvas,
                Rect::from_ltrb(left, top, right, top + NOTICE_H),
                t!("audio-effects-service-down"),
                theme,
            );
            top += NOTICE_H + 16.0;
        }
        let area = Rect::from_ltrb(left, top, right, main.bottom - PAD);
        match self.shown_effect() {
            Some(effect) if !self.effects.creating => {
                self.draw_editor(canvas, area, &effect, theme)
            }
            _ => self.draw_new_form(canvas, area, theme),
        }
    }

    /// The effect the editor shows: the selected one, else the first.
    fn shown_effect(&self) -> Option<Effect> {
        let effects = self.routing.effects();
        self.effects
            .selected
            .as_deref()
            .and_then(|id| effects.iter().find(|e| e.id == id))
            .or_else(|| effects.first())
            .cloned()
    }

    /// Fill the section for the `--png` preview, without writing the
    /// routing file: an equaliser like the design's, a limiter after it,
    /// noise suppression on the microphone and a speaker correction. Shows
    /// the equaliser, or the sample at `select` in the routing's order.
    pub fn preview_effects(&mut self, select: Option<usize>) {
        if !self.routing.effects().is_empty() {
            return;
        }
        self.effects.previewing = true;
        let sink = self
            .graph
            .default_name(Endpoint::Output)
            .unwrap_or("speakers")
            .to_string();
        let source = self
            .graph
            .default_name(Endpoint::Input)
            .unwrap_or("microphone")
            .to_string();
        let eq = self.routing.add_effect(
            t!("audio-effects-sample-eq"),
            EffectKind::Equaliser,
            EffectSide::Output,
            &sink,
        );
        let band = |kind, freq, gain, q| Band {
            kind,
            freq,
            gain,
            q,
        };
        self.routing.update_effect(&eq, |e| {
            e.preamp = -4.0;
            e.bands = vec![
                band(BandType::LowShelf, 105.0, 4.0, 0.7),
                band(BandType::Peaking, 240.0, -1.0, 1.2),
                band(BandType::Peaking, 1100.0, 0.5, 0.9),
                band(BandType::Peaking, 3200.0, -3.0, 2.4),
                band(BandType::Peaking, 7800.0, 2.0, 3.0),
                band(BandType::LowPass, 18_000.0, 0.0, 0.71),
            ];
            e.preset = Some(t!("audio-effects-sample-preset").to_string());
        });
        let eq_node = self
            .routing
            .effect(&eq)
            .map(Effect::node_name)
            .unwrap_or_default();
        self.routing.add_effect(
            t!("audio-effects-kind-limiter"),
            EffectKind::Limiter,
            EffectSide::Output,
            &eq_node,
        );
        self.routing.add_effect(
            t!("audio-effects-sample-mic"),
            EffectKind::NoiseSuppression,
            EffectSide::Input,
            &source,
        );
        let speakers = self.routing.add_effect(
            t!("audio-effects-kind-speaker"),
            EffectKind::SpeakerCorrection,
            EffectSide::Output,
            &sink,
        );
        self.routing.update_effect(&speakers, |e| {
            e.impulse = Some(SAMPLE_IMPULSE.to_string());
            e.highpass = true;
            e.params.insert("highpass-freq".into(), 60.0);
            e.params.insert("gain".into(), 6.0);
        });
        self.effects.selected = Some(eq);
        self.effects.band = Some(3);
        if let Some(effect) = select.and_then(|i| self.routing.effects().get(i)) {
            self.effects.selected = Some(effect.id.clone());
            self.effects.band = None;
        }
    }
}
