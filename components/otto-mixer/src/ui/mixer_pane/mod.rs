//! The Mixer section: where sound plays and how loud, by device and by app.
//!
//! Outputs are cards with their volume and the tuning on them; a radio
//! before each name marks the default, and pressing it or the name makes
//! that one the default. Under them every app stream playing
//! now has its own row, with its volume and an output picker that moves the
//! stream at once and can keep the choice as a rule (`[[rule]]` in the
//! routing file, applied by the service when the app plays again). Inputs
//! show how loud they are now, which apps record from them and a switch
//! per effect on them; a level is metered only while its card is in view. The During calls card sets how
//! much other apps are lowered while one uses the microphone.
//!
//! Volumes are the session manager's, set through `otto-audio-graph` as the
//! top bar's sound menu sets them, so a change shows everywhere.

// Rust guideline compliant 2026-02-21

use otto_audio_graph::{DeviceKind, EffectSide, Endpoint, Node, Stream, Volume, EFFECT_PREFIX};
use otto_kit::components::dropdown::{field as dropdown, DropdownInteraction};
use otto_kit::components::radio::{self, RadioInteraction};
use otto_kit::components::slider::{self, SliderInteraction};
use otto_kit::components::toggle::{self, ToggleInteraction};

use super::*;

/// The section's margin and the room between its cards.
const PAD: f32 = 28.0;
const GAP: f32 = 16.0;
/// The title and intro above the cards, which stay put while they scroll.
const HEADER_H: f32 = 72.0;
/// A group's heading over its cards.
const HEADING_H: f32 = 34.0;
/// The narrowest a device card goes before the grid drops a column.
const DEVICE_CARD_MIN_W: f32 = 300.0;
/// A device card: its name and kind, its volume, and its last line.
const DEVICE_CARD_H: f32 = 132.0;
/// One effect's row under an input card: its name and its On switch.
const EFFECT_ROW_H: f32 = 34.0;
/// The room an input card keeps under its last effect row.
const EFFECT_ROWS_PAD: f32 = 8.0;
/// A card's inner margin.
const CARD_PAD: f32 = 18.0;
/// One app's row in the Apps playing card.
const APP_ROW_H: f32 = 60.0;
/// An app's icon.
const APP_ICON: f32 = 30.0;
/// The output picker of an app's row, and its volume slider.
const PICKER_W: f32 = 210.0;
const APP_SLIDER_W: f32 = 150.0;
const MIN_APP_SLIDER_W: f32 = 60.0;
/// The least room an app's name keeps before its slider shrinks.
const MIN_NAME_W: f32 = 120.0;
/// The mute button beside a slider.
const MUTE_W: f32 = 26.0;
/// The room a slider's percentage takes after it.
const READOUT_W: f32 = 48.0;
/// The During calls card.
const CALLS_H: f32 = 108.0;
/// The service notice, shown while rules and lowering cannot work.
const NOTICE_H: f32 = 44.0;
/// How close a volume set by hand must come to what the window last asked
/// for to count as it; the server rounds through its cubic volume.
const LIVE_TOLERANCE: f32 = 0.02;

/// What a control of this section does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum MixerAction {
    /// Make the output or input node `id` the default.
    Default(u32),
    /// Mute or unmute node `id`, a device or a stream.
    Mute(u32),
    /// The volume slider of node `id`, a device or a stream: dragged.
    Volume(u32),
    /// Open the output picker of stream `id`.
    OutputMenu(u32),
    /// Move stream `stream` onto output node `to`, or to follow the default
    /// with `None`.
    Move { stream: u32, to: Option<u32> },
    /// Keep where stream `id`'s app plays now as its rule, or forget it.
    AlwaysHere(u32),
    /// Turn lowering other apps during calls on or off.
    CallsToggle,
    /// The During calls level slider: dragged.
    CallsLevel,
}

/// A slider dragged in this section.
#[derive(Debug, Clone, Copy, PartialEq)]
enum MixerDrag {
    Volume { node: u32, track: Rect },
    CallsLevel { track: Rect },
}

/// The section's own state.
pub(super) struct MixerState {
    scroll: ScrollView,
    drag: Option<MixerDrag>,
    /// A volume asked for and maybe not reported yet: node and value, so
    /// the slider follows the pointer rather than the server's echo.
    live: Option<(u32, f32)>,
    /// The During calls level was changed and is not written yet.
    unsaved: bool,
}

impl MixerState {
    /// Whether a change heard live waits to be saved.
    pub(super) fn unsaved(&self) -> bool {
        self.unsaved
    }
}

impl Default for MixerState {
    fn default() -> Self {
        Self {
            scroll: ScrollView::new(Rect::from_xywh(0.0, 0.0, 0.0, 0.0)),
            drag: None,
            live: None,
            unsaved: false,
        }
    }
}

impl MixerState {
    pub(super) fn is_animating(&self) -> bool {
        self.scroll.is_animating()
    }
}

/// One output or input, as its card shows it.
struct DeviceRow {
    id: u32,
    /// Its `node.name`; an input's level is metered by it.
    name: String,
    endpoint: Endpoint,
    title: String,
    kind: &'static str,
    default: bool,
    volume: Option<Volume>,
    /// The tuning line of an output, or the apps recording from an input.
    line: String,
    /// The effects on an input, each with a switch under the card.
    effects: Vec<EffectRow>,
    /// The `node.name` apps record from when effects that are on sit on
    /// this input: the effect at the apps' end of its chain.
    processed: Option<String>,
}

/// One effect under an input card.
struct EffectRow {
    /// Its index in the routing file's list.
    index: usize,
    name: String,
    enabled: bool,
}

impl DeviceRow {
    /// How tall its card is: taller by a row per effect.
    fn card_h(&self) -> f32 {
        if self.effects.is_empty() {
            DEVICE_CARD_H
        } else {
            DEVICE_CARD_H + self.effects.len() as f32 * EFFECT_ROW_H + EFFECT_ROWS_PAD
        }
    }
}

/// How tall a grid of `devices` in `columns` is, the gap under each row
/// included: each row as tall as its tallest card.
fn grid_height(devices: &[DeviceRow], columns: usize) -> f32 {
    if devices.is_empty() {
        return DEVICE_CARD_H + GAP;
    }
    devices
        .chunks(columns)
        .map(|row| row.iter().map(DeviceRow::card_h).fold(0.0, f32::max) + GAP)
        .sum()
}

mod apps;
mod devices;
mod input;

impl Ui {
    fn mixer_viewport(&self) -> Rect {
        let content = self.content();
        Rect::from_ltrb(
            content.left,
            content.top + HEADER_H,
            content.right,
            content.bottom,
        )
    }

    /// Outputs or inputs people choose between: devices and virtual
    /// devices, not Otto's effects, which show as an output's tuning or as
    /// switches under an input. An effect that is the default marks the
    /// device under it.
    fn mixer_devices(&self, endpoint: Endpoint) -> Vec<DeviceRow> {
        let default = self.graph.default_name(endpoint);
        self.graph
            .endpoints(endpoint)
            .into_iter()
            .filter(|n| !n.name().starts_with(EFFECT_PREFIX))
            .map(|node| DeviceRow {
                id: node.id,
                name: node.name().to_string(),
                endpoint,
                title: node.title().to_string(),
                kind: kind_label(node.device_kind()),
                default: default.is_some_and(|d| {
                    d == node.name() || self.routing.device_under(d).as_deref() == Some(node.name())
                }),
                volume: self.graph.volume(node.id).cloned(),
                line: match endpoint {
                    Endpoint::Output => self.tuning_line(node.name()),
                    Endpoint::Input => self.recorders_line(node.name()),
                },
                effects: match endpoint {
                    Endpoint::Output => Vec::new(),
                    Endpoint::Input => self.input_effects(node.name()),
                },
                processed: match endpoint {
                    Endpoint::Output => None,
                    Endpoint::Input => self.processed_input(node.name()),
                },
            })
            .collect()
    }

    /// The effects on input `device`, straight or through each other.
    fn input_effects(&self, device: &str) -> Vec<EffectRow> {
        let all = self.routing.effects();
        self.routing
            .effects_on(device)
            .into_iter()
            .filter(|e| e.side == EffectSide::Input)
            .filter_map(|e| {
                Some(EffectRow {
                    index: all.iter().position(|a| a.id == e.id)?,
                    name: e.name.clone(),
                    enabled: e.enabled,
                })
            })
            .collect()
    }

    /// The node apps record from through the effects on input `device` that
    /// are on: the made one no other sits on, while it is in the graph.
    fn processed_input(&self, device: &str) -> Option<String> {
        let made: Vec<_> = self
            .routing
            .made_effects()
            .into_iter()
            .filter(|e| {
                e.side == EffectSide::Input
                    && self.routing.device_under(&e.node_name()).as_deref() == Some(device)
            })
            .collect();
        let top = made
            .iter()
            .map(otto_audio_graph::Effect::node_name)
            .find(|node| !made.iter().any(|e| &e.device == node))?;
        self.graph.nodes().any(|n| n.name() == top).then_some(top)
    }

    /// The tuning on an output: its effects as the sound meets them, or
    /// that it has none.
    pub(super) fn tuning_line(&self, device: &str) -> String {
        let chain = self.routing.output_chain(device);
        if chain.is_empty() {
            return t!("audio-mixer-no-tuning").to_string();
        }
        chain
            .iter()
            .map(|e| {
                if e.enabled {
                    e.name.clone()
                } else {
                    t_owned!("audio-mixer-tuning-off", name = e.name.clone())
                }
            })
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// The apps recording from input `device`, directly or through the
    /// effects on it.
    fn recorders_line(&self, device: &str) -> String {
        let mut apps: Vec<String> = Vec::new();
        for stream in self.graph.streams(Endpoint::Input) {
            let records_here = stream.linked.iter().any(|id| {
                self.graph.node(*id).is_some_and(|n| {
                    self.routing
                        .device_under(n.name())
                        .as_deref()
                        .unwrap_or(n.name())
                        == device
                })
            });
            if records_here && !apps.contains(&stream.app) {
                apps.push(stream.app.clone());
            }
        }
        if apps.is_empty() {
            t!("audio-mixer-not-used").to_string()
        } else {
            t_owned!("audio-mixer-used-by", apps = apps.join(", "))
        }
    }

    /// The output stream `stream` plays on now, past any effects: by its
    /// links, else where it was asked to go.
    fn output_of(&self, stream: &Stream) -> Option<&Node> {
        let name = stream
            .linked
            .iter()
            .find_map(|id| self.graph.node(*id))
            .map(|n| n.name().to_string())
            .or_else(|| {
                let target = stream.target.as_deref()?;
                Some(self.graph.node_targeted(target)?.name().to_string())
            })?;
        let device = self.routing.device_under(&name).unwrap_or(name);
        self.graph
            .nodes()
            .find(|n| n.name() == device && Endpoint::Output.matches(n))
    }

    pub(super) fn draw_mixer(&mut self, canvas: &Canvas, theme: &Theme) {
        let content = self.content();
        canvas.draw_rect(content, &fill(graph_view::canvas_ground(theme)));
        let left = content.left + PAD;
        let right = content.right - PAD;
        let width = (right - left).max(1.0);
        let top = content.top + 24.0;
        Label::new(t!("audio-mixer-title"))
            .with_style(styles::TITLE_2_EMPHASIZED)
            .with_color(theme.text_primary)
            .centered_on(left, top + 12.0)
            .render(canvas);
        let intro_font = styles::SUBHEADLINE.font();
        Label::new(ellipsize(&intro_font, t!("audio-mixer-intro"), width))
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_secondary)
            .centered_on(left, top + 38.0)
            .render(canvas);

        let viewport = self.mixer_viewport();
        let outputs = self.mixer_devices(Endpoint::Output);
        let inputs = self.mixer_devices(Endpoint::Input);
        let streams = self.graph.streams(Endpoint::Output);
        let columns = ((width + GAP) / (DEVICE_CARD_MIN_W + GAP)).floor().max(1.0) as usize;
        let notice_h = if self.service_down() {
            NOTICE_H + GAP
        } else {
            0.0
        };
        let apps_h = streams.len().max(1) as f32 * APP_ROW_H + 8.0;
        let content_h = 4.0
            + notice_h
            + HEADING_H
            + grid_height(&outputs, columns)
            + HEADING_H
            + apps_h
            + GAP
            + HEADING_H
            + grid_height(&inputs, columns)
            + HEADING_H
            + CALLS_H
            + PAD;
        self.mixer.scroll.set_viewport(viewport);
        self.mixer.scroll.set_content_length(content_h);
        self.mixer.scroll.tick();
        let mut y = viewport.top - self.mixer.scroll.offset() + 4.0;

        let first_target = self.targets.len();
        canvas.save();
        canvas.clip_rect(viewport, None, Some(true));
        if self.service_down() {
            self.draw_service_notice(
                canvas,
                Rect::from_xywh(left, y, width, NOTICE_H),
                t!("audio-mixer-service-down"),
                theme,
            );
            y += NOTICE_H + GAP;
        }

        group_heading(canvas, t!("audio-mixer-outputs"), left, y, theme);
        y += HEADING_H;
        y = self.draw_device_grid(canvas, &outputs, left, width, columns, y, theme);
        if outputs.is_empty() {
            caption(
                canvas,
                t!("audio-mixer-no-outputs"),
                left,
                y - DEVICE_CARD_H / 2.0,
                theme,
            );
        }

        group_heading(canvas, t!("audio-mixer-apps"), left, y, theme);
        y += HEADING_H;
        let card = Rect::from_xywh(left, y, width, apps_h);
        self.draw_apps(canvas, card, &streams, theme);
        y += apps_h + GAP;

        group_heading(canvas, t!("audio-mixer-inputs"), left, y, theme);
        y += HEADING_H;
        y = self.draw_device_grid(canvas, &inputs, left, width, columns, y, theme);
        if inputs.is_empty() {
            caption(
                canvas,
                t!("audio-mixer-no-inputs"),
                left,
                y - DEVICE_CARD_H / 2.0,
                theme,
            );
        }

        group_heading(canvas, t!("audio-mixer-calls-heading"), left, y, theme);
        y += HEADING_H;
        self.draw_calls(canvas, Rect::from_xywh(left, y, width, CALLS_H), theme);
        canvas.restore();

        // The cards scroll: only what of their controls is in view presses.
        let drawn: Vec<(Rect, Action)> = self.targets.drain(first_target..).collect();
        for (rect, action) in drawn {
            let mut visible = rect;
            if visible.intersect(viewport) {
                self.targets.push((visible, action));
            }
        }
        self.mixer.scroll.render(canvas, theme, |_, _| {});
    }
}

/// A group's heading over its cards, at the top of its band from `top`.
fn group_heading(canvas: &Canvas, text: &str, x: f32, top: f32, theme: &Theme) {
    Label::new(text)
        .with_style(styles::HEADLINE_EMPHASIZED)
        .with_color(theme.text_primary)
        .centered_on(x, top + HEADING_H / 2.0 - 2.0)
        .render(canvas);
}

/// A card's ground and edge.
pub(super) fn draw_card(canvas: &Canvas, rect: Rect, theme: &Theme) {
    let rr = RRect::new_rect_xy(rect, 12.0, 12.0);
    canvas.draw_rrect(rr, &fill(graph_view::card_ground(theme)));
    canvas.draw_rrect(rr, &stroke(theme.hairline, 1.0));
}

/// What kind of device it is, in a word or two.
pub(super) fn kind_label(kind: DeviceKind) -> &'static str {
    match kind {
        DeviceKind::Bluetooth => t!("audio-devices-kind-bluetooth"),
        DeviceKind::Usb => t!("audio-devices-kind-usb"),
        DeviceKind::Hdmi => t!("audio-kind-hdmi"),
        DeviceKind::AirPlay => t!("audio-airplay-tag"),
        DeviceKind::Virtual => t!("audio-kind-virtual"),
        DeviceKind::BuiltIn => t!("audio-devices-kind-built-in"),
    }
}
