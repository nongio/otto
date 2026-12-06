//! The sound indicator: the default output's volume as a speaker glyph, and
//! the sound menu under it.
//!
//! The state is the PipeWire graph, followed live through
//! `otto-audio-graph` on a thread of its own, which never polls. Each change
//! is boiled down to a [`Snapshot`] of what the indicator and the menu show,
//! and the bar wakes only when that changes. Volumes and defaults are the
//! session manager's, so a change here shows in the Mixer app, in Settings
//! and in any other mixer. Whether the indicator is there at all is the
//! compositor's `topbar.show_sound` setting, except while an app records
//! from a microphone: then it is a red microphone, always. See
//! `specs/audio-routing.md`, "The top bar sound menu".

// Rust guideline compliant 2026-02-21

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use futures_util::StreamExt;
use otto_audio_graph::{
    Connection, EffectSide, Endpoint, Event, Graph, Node, Recorder, Routing, EFFECT_PREFIX,
};
use otto_kit::components::menu_item::{MenuItem as KitMenuItem, MenuItemIcon, SliderChange};
use otto_kit::components::slider::ScrollSteps;
use otto_kit::dbus::settings::SettingsProxy;
use otto_kit::prelude::*;
use otto_kit::skia::{Canvas, Color, Rect};

use crate::settings::get_bool;

mod actions;
mod glyph;
mod menu;
mod recording;
#[cfg(test)]
mod tests;

pub use actions::{activate, audio_app, scroll, slider_changed, toggle_mute, Launch};
pub use glyph::{draw, width};
pub use menu::{label, menu_items};

/// The setting that shows or hides the indicator.
const SHOW_ID: &str = "topbar.show_sound";

/// The program "Open Mixer…" opens.
const AUDIO_APP: &str = "otto-mixer";

/// What an output picker's rows are reported with: this, the app's name,
/// [`FIELD`], then the output's `node.name`, empty for "Follow the default".
const APP_OUTPUT: &str = "app-output\u{1f}";
/// Between the fields of an output picker's action id. A control character,
/// so no app or node name holds it.
const FIELD: char = '\u{1f}';

/// What an effect's switch row is reported with: this, then the effect's
/// id.
const EFFECT_SWITCH: &str = "effect\u{1f}";

/// How far a scroll step or a menu wheel moves the volume: 5 %.
const STEP: f32 = 0.05;

/// How long a volume the bar asked for stands in for the one the graph
/// reports: long enough for the server to answer, so quick scroll steps add
/// up rather than each starting from the old volume again.
const PENDING_FOR: Duration = Duration::from_millis(800);

/// What the indicator draws when there is a device to draw for.
#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    /// Its node id, which commands name.
    pub id: u32,
    /// The name it shows.
    pub title: String,
    /// From 0.0 to 1.0, as a slider shows it.
    pub volume: f32,
    pub muted: bool,
}

/// What kind of device an output or input is, shown beside its name.
pub use otto_audio_graph::DeviceKind as Kind;

/// One output or input to pick.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    /// `node.name`, which the default is set by.
    pub name: String,
    pub title: String,
    pub kind: Kind,
    pub default: bool,
}

/// One app playing sound.
#[derive(Debug, Clone, PartialEq)]
pub struct App {
    pub name: String,
    pub nodes: Vec<u32>,
    pub volume: f32,
    pub muted: bool,
    /// The `node.name` of the output it is held on, or `None` while it
    /// follows the default output.
    pub target: Option<String>,
}

/// One of Otto's effects, as a switch under the device it sits on.
#[derive(Debug, Clone, PartialEq)]
pub struct EffectSwitch {
    /// Its id in the routing file.
    pub id: String,
    pub name: String,
    pub side: EffectSide,
    /// The `node.name` of the device under it, past any effects it sits on.
    pub device: String,
    pub enabled: bool,
}

/// Everything the indicator and the menu show.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    /// A PipeWire server answered.
    pub connected: bool,
    pub output: Option<Device>,
    pub input: Option<Device>,
    pub outputs: Vec<Choice>,
    pub inputs: Vec<Choice>,
    pub apps: Vec<App>,
    /// Otto's effects on the devices, from the routing file.
    pub effects: Vec<EffectSwitch>,
    /// The apps recording from a microphone now.
    pub recorders: Vec<Recorder>,
}

impl Snapshot {
    /// What `graph` shows, with the effects `routing` keeps. Effects are
    /// not devices: a default that is an effect's node stands for the
    /// device under it.
    #[must_use]
    pub fn of(graph: &Graph, routing: &Routing) -> Self {
        let under = |name: &str| {
            routing
                .device_under(name)
                .unwrap_or_else(|| name.to_string())
        };
        let device = |endpoint| {
            let name = under(graph.default_name(endpoint)?);
            let node = graph
                .nodes()
                .find(|n| endpoint.matches(n) && n.name() == name)?;
            let volume = graph.volume(node.id)?;
            Some(Device {
                id: node.id,
                title: node.title().to_string(),
                volume: volume.linear(),
                muted: volume.mute,
            })
        };
        let choices = |endpoint| {
            let default = graph.default_name(endpoint).map(under);
            graph
                .endpoints(endpoint)
                .into_iter()
                .filter(|node| !node.name().starts_with(EFFECT_PREFIX))
                .map(|node| Choice {
                    name: node.name().to_string(),
                    title: node.title().to_string(),
                    kind: node.device_kind(),
                    default: default.as_deref() == Some(node.name()),
                })
                .collect()
        };
        let outputs: Vec<Choice> = choices(Endpoint::Output);
        let inputs: Vec<Choice> = choices(Endpoint::Input);
        let mut effects = Vec::new();
        for (choices, side) in [(&outputs, EffectSide::Output), (&inputs, EffectSide::Input)] {
            for choice in choices {
                effects.extend(
                    routing
                        .effects_on(&choice.name)
                        .into_iter()
                        .filter(|e| e.side == side)
                        .map(|e| EffectSwitch {
                            id: e.id.clone(),
                            name: e.name.clone(),
                            side,
                            device: choice.name.clone(),
                            enabled: e.enabled,
                        }),
                );
            }
        }
        Self {
            connected: graph.is_connected(),
            output: device(Endpoint::Output),
            input: device(Endpoint::Input),
            outputs,
            inputs,
            apps: graph
                .app_streams()
                .into_iter()
                .map(|app| App {
                    volume: app.volume.linear(),
                    muted: app.volume.mute,
                    target: target_of(graph, &app.nodes),
                    name: app.app,
                    nodes: app.nodes,
                })
                .collect(),
            effects,
            recorders: graph.recorders(),
        }
    }
}

/// The `node.name` of the output an app made of `nodes` was moved to, or
/// `None` while it follows the default: the first stream's `target.object`,
/// which may name the output by serial or id as well.
fn target_of(graph: &Graph, nodes: &[u32]) -> Option<String> {
    let target = nodes.iter().find_map(|&id| graph.stream_target(id))?;
    Some(
        graph
            .node_targeted(target)
            .map_or(target, Node::name)
            .to_string(),
    )
}

/// The graph as last reported, applied on the PipeWire thread.
static GRAPH: LazyLock<Mutex<Graph>> = LazyLock::new(|| Mutex::new(Graph::new()));
/// What the indicator and the menu show, made from the graph.
static SNAPSHOT: LazyLock<Mutex<Snapshot>> = LazyLock::new(|| Mutex::new(Snapshot::default()));
/// Bumped whenever the snapshot or the setting changes.
static GENERATION: AtomicU64 = AtomicU64::new(0);
/// Whether the person wants the indicator. On until the compositor says
/// otherwise, so a bar without Otto still shows the volume.
static SHOWN: AtomicBool = AtomicBool::new(true);
/// The connection commands go through.
static CONNECTION: OnceLock<Connection> = OnceLock::new();
/// A volume the bar asked for and the graph may not report yet: node,
/// volume, and when.
static PENDING: Mutex<Option<(u32, f32, Instant)>> = Mutex::new(None);
/// The routing file as last read, and when it was last changed then, so it
/// is read again only once it changes.
static ROUTING: Mutex<Option<(Option<SystemTime>, Routing)>> = Mutex::new(None);
/// Scroll travel over the indicator, counted out in steps.
static WHEEL: Mutex<ScrollSteps> = Mutex::new(ScrollSteps::new());

/// The snapshot as last made.
pub fn snapshot() -> Snapshot {
    SNAPSHOT.lock().unwrap().clone()
}

/// Changes whenever anything the indicator or its menu shows changes.
pub fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

fn bump() {
    GENERATION.fetch_add(1, Ordering::Relaxed);
    AppContext::request_wakeup();
}

/// Whether the indicator is drawn: when the person wants it, and whenever
/// an app records from a microphone, as that must always show.
pub fn visible() -> bool {
    let snapshot = SNAPSHOT.lock().unwrap();
    !snapshot.recorders.is_empty() || (SHOWN.load(Ordering::Relaxed) && snapshot.connected)
}

// ---------------------------------------------------------------------------
// Watchers
// ---------------------------------------------------------------------------

/// Follow the graph and the setting. Idempotent.
pub fn spawn_watcher() {
    CONNECTION.get_or_init(|| Connection::start("otto-bar", on_event));
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    tokio::spawn(async {
        if let Err(e) = follow_setting().await {
            tracing::warn!("sound indicator setting: {e}");
        }
    });
}

/// One change in the graph, on the PipeWire thread: applied, then the bar
/// woken if what it shows moved.
fn on_event(event: Event) {
    let mut graph = GRAPH.lock().unwrap();
    graph.apply(event);
    // Until the first sync the graph is still filling in: nothing worth
    // drawing yet, and a snapshot per object would be wasted.
    if graph.is_connected() && !graph.is_synced() {
        return;
    }
    let next = Snapshot::of(&graph, &routing());
    drop(graph);
    publish(next);
}

/// Make `next` the snapshot, waking the bar if it changed.
fn publish(next: Snapshot) {
    let mut slot = SNAPSHOT.lock().unwrap();
    if *slot != next {
        *slot = next;
        drop(slot);
        bump();
    }
}

/// The routing file, read again only when it changed since the last read.
fn routing() -> Routing {
    let modified = Routing::path()
        .and_then(|path| std::fs::metadata(path).ok())
        .and_then(|meta| meta.modified().ok());
    let mut slot = ROUTING.lock().unwrap();
    if let Some((at, routing)) = &*slot {
        if *at == modified {
            return routing.clone();
        }
    }
    let routing = Routing::load().unwrap_or_else(|e| {
        tracing::warn!("sound menu: {e}");
        Routing::default()
    });
    *slot = Some((modified, routing.clone()));
    routing
}

async fn follow_setting() -> zbus::Result<()> {
    let conn = zbus::Connection::session().await?;
    let proxy = SettingsProxy::new(&conn).await?;
    let mut changes = proxy.receive_changed().await?;
    let mut owners = proxy.inner().receive_owner_changed().await?;
    read_setting(&proxy).await;
    loop {
        tokio::select! {
            Some(signal) = changes.next() => {
                if signal.args().is_ok_and(|args| args.values.contains_key(SHOW_ID)) {
                    read_setting(&proxy).await;
                }
            }
            Some(owner) = owners.next() => {
                if owner.is_some() {
                    read_setting(&proxy).await;
                }
            }
            else => break,
        }
    }
    Ok(())
}

async fn read_setting(proxy: &SettingsProxy<'_>) {
    if let Some(show) = get_bool(proxy, SHOW_ID).await {
        if SHOWN.swap(show, Ordering::Relaxed) != show {
            bump();
        }
    }
}
