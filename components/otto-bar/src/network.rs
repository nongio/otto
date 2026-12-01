//! The network indicator: Wi-Fi signal or wired, and a menu to join a
//! network.
//!
//! Drawn by the bar rather than left to a tray applet, for the reason the
//! battery is (`power.rs`): the tray carries an icon and a flat menu, and the
//! indicator needs signal bars and a menu that reads like the rest of the
//! bar's. The state is NetworkManager's, read through `otto-network` into a
//! snapshot whenever NetworkManager signals a change; whether the indicator
//! is there at all is the compositor's `topbar.show_network` setting. See
//! `specs/network.md`.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use otto_kit::components::menu_item::{MenuItem as KitMenuItem, MenuItemIcon};
use otto_kit::dbus::settings::SettingsProxy;
use otto_kit::prelude::*;
use otto_kit::skia::{Canvas, Color, Paint, Rect};
use otto_network::{DeviceKind, DeviceState, Glyph, LinkState, Security, Snapshot, WifiNetwork};
use zbus::Connection;

use crate::battery::with_alpha;
use crate::settings::get_bool;

/// The setting that shows or hides the indicator.
const SHOW_ID: &str = "topbar.show_network";

/// What NetworkManager last reported.
static SNAPSHOT: LazyLock<Mutex<Snapshot>> = LazyLock::new(|| Mutex::new(Snapshot::default()));
/// Bumped whenever the snapshot or the setting changes.
static GENERATION: AtomicU64 = AtomicU64::new(0);
/// Whether the user wants the indicator. On until the compositor says
/// otherwise, so a bar without Otto still shows the network.
static SHOWN: AtomicBool = AtomicBool::new(true);
/// System bus connection the actions run on.
static SYSTEM_BUS: LazyLock<Mutex<Option<Connection>>> = LazyLock::new(|| Mutex::new(None));
/// When the open menu last asked for a scan.
static LAST_SCAN_REQUEST: Mutex<Option<Instant>> = Mutex::new(None);

/// A join the menu started: the network, and how far it got.
#[derive(Debug, Clone, PartialEq)]
enum Join {
    /// Asked for; `seen` once NetworkManager reported it connecting.
    Pending { ssid: Vec<u8>, seen: bool },
    /// NetworkManager refused it, or it fell back to idle.
    Failed { ssid: Vec<u8> },
}

/// The join the menu started last, until it lands or the menu closes.
static JOIN: Mutex<Option<Join>> = Mutex::new(None);

/// How often an open menu asks for a scan. NetworkManager refuses more
/// anyway; this saves asking.
const SCAN_INTERVAL: Duration = Duration::from_secs(10);
/// The least time between two scans, however they were asked for: one
/// takes a few seconds to finish.
const RESCAN_GAP: Duration = Duration::from_secs(3);

/// The snapshot as last read.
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

/// What the indicator draws, or `Hidden`.
pub fn glyph() -> Glyph {
    if !SHOWN.load(Ordering::Relaxed) {
        return Glyph::Hidden;
    }
    SNAPSHOT.lock().unwrap().glyph()
}

/// Whether the indicator is drawn.
pub fn visible() -> bool {
    glyph() != Glyph::Hidden
}

// ---------------------------------------------------------------------------
// Watchers
// ---------------------------------------------------------------------------

/// Follow NetworkManager and the setting. Idempotent.
pub fn spawn_watcher() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    tokio::spawn(follow_network());
    tokio::spawn(async {
        if let Err(e) = follow_setting().await {
            tracing::warn!("network indicator setting: {e}");
        }
    });
}

/// The first pause before following NetworkManager again after it stopped.
const RESTART_FIRST: Duration = Duration::from_secs(1);
/// The longest pause between two restarts.
const RESTART_MAX: Duration = Duration::from_secs(60);

/// Follow NetworkManager for the whole session. Following ends when the
/// system bus connection closes, or fails when the bus refuses it; either
/// way it starts again after a pause that doubles each time, on the same
/// connection while it still answers and on a new one otherwise.
async fn follow_network() {
    let mut pause = RESTART_FIRST;
    let mut current: Option<Connection> = None;
    loop {
        let conn = match current.take() {
            Some(conn) if answers(&conn).await => conn,
            _ => match connect_system_bus().await {
                Ok(conn) => conn,
                Err(e) => {
                    tracing::warn!("network indicator: no system bus: {e}");
                    tokio::time::sleep(pause).await;
                    pause = (pause * 2).min(RESTART_MAX);
                    continue;
                }
            },
        };
        let started = Instant::now();
        let result = otto_network::follow(&conn, |next| {
            let mut slot = SNAPSHOT.lock().unwrap();
            if *slot != *next {
                *slot = next.clone();
                drop(slot);
                settle_join(next);
                bump();
            }
        })
        .await;
        match result {
            Ok(()) => tracing::warn!("network indicator: the system bus closed"),
            Err(e) => tracing::warn!("network indicator: {e}"),
        }
        // A follow that ran a good while was not failing at the start.
        if started.elapsed() > RESTART_MAX {
            pause = RESTART_FIRST;
        }
        current = Some(conn);
        tokio::time::sleep(pause).await;
        pause = (pause * 2).min(RESTART_MAX);
    }
}

/// A new system bus connection for the indicator and its actions, with the
/// secret agent answering NetworkManager's password questions on it. The
/// agent lasts as long as the connection.
async fn connect_system_bus() -> zbus::Result<Connection> {
    let conn = Connection::system().await?;
    *SYSTEM_BUS.lock().unwrap() = Some(conn.clone());
    let agent = conn.clone();
    tokio::spawn(async move {
        if let Err(e) = crate::secret_agent::run(agent).await {
            tracing::warn!("network secret agent: {e}");
        }
    });
    Ok(conn)
}

/// Whether the bus behind `conn` still answers.
async fn answers(conn: &Connection) -> bool {
    match zbus::fdo::DBusProxy::new(conn).await {
        Ok(dbus) => dbus.get_id().await.is_ok(),
        Err(_) => false,
    }
}

async fn follow_setting() -> zbus::Result<()> {
    let conn = Connection::session().await?;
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

// ---------------------------------------------------------------------------
// Actions
// ---------------------------------------------------------------------------

/// Run `work` on the system bus connection, logging a failure. The indicator
/// follows whatever NetworkManager does next through the watcher.
fn act<F, Fut>(what: &'static str, work: F)
where
    F: FnOnce(Connection) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = zbus::Result<()>> + Send,
{
    let Some(conn) = SYSTEM_BUS.lock().unwrap().clone() else {
        tracing::warn!("{what}: no system bus");
        return;
    };
    tokio::runtime::Handle::current().spawn(async move {
        if let Err(e) = work(conn).await {
            tracing::warn!("{what}: {e}");
        }
    });
}

/// Start joining `ssid`: the menu says so beside it until it lands.
fn join<F, Fut>(ssid: Vec<u8>, work: F)
where
    F: FnOnce(Connection) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = zbus::Result<()>> + Send,
{
    *JOIN.lock().unwrap() = Some(Join::Pending {
        ssid: ssid.clone(),
        seen: false,
    });
    bump();
    act("wifi connect", move |conn| async move {
        let result = work(conn).await;
        if result.is_err() {
            fail_join(&ssid);
        }
        result
    });
}

/// The join of `ssid` did not happen, if it is still the one under way.
fn fail_join(ssid: &[u8]) {
    let mut slot = JOIN.lock().unwrap();
    if matches!(&*slot, Some(Join::Pending { ssid: s, .. }) if s == ssid) {
        *slot = Some(Join::Failed {
            ssid: ssid.to_vec(),
        });
        drop(slot);
        bump();
    }
}

/// Follow the join under way through what NetworkManager reports: done once
/// the network is connected, failed once it went back to idle after trying.
fn settle_join(snapshot: &Snapshot) {
    let mut slot = JOIN.lock().unwrap();
    let Some(Join::Pending { ssid, seen }) = &mut *slot else {
        return;
    };
    let state = snapshot
        .wifi
        .as_ref()
        .and_then(|wifi| wifi.networks.iter().find(|n| n.ssid == *ssid))
        .map_or(LinkState::Idle, |n| n.state);
    match state {
        LinkState::Connected => *slot = None,
        LinkState::Connecting => *seen = true,
        LinkState::Idle if *seen => {
            *slot = Some(Join::Failed {
                ssid: std::mem::take(ssid),
            });
        }
        LinkState::Idle => {}
    }
}

/// The network menu closed: a failed join is not worth keeping.
pub fn menu_closed() {
    let mut slot = JOIN.lock().unwrap();
    if matches!(&*slot, Some(Join::Failed { .. })) {
        *slot = None;
    }
}

/// Ask for a fresh scan, at most every [`SCAN_INTERVAL`]: the menu is
/// open, and the list should be current while it is read.
pub fn scan_soon() {
    scan_if_older_than(SCAN_INTERVAL);
}

/// Ask for a fresh scan unless one was asked for a moment ago: Other
/// Networks just opened, and is what the scan is for.
pub fn scan_now() {
    scan_if_older_than(RESCAN_GAP);
}

fn scan_if_older_than(age: Duration) {
    let Some(device) = SNAPSHOT
        .lock()
        .unwrap()
        .wifi
        .as_ref()
        .map(|w| w.device.path.clone())
    else {
        return;
    };
    {
        let mut last = LAST_SCAN_REQUEST.lock().unwrap();
        if last.is_some_and(|at| at.elapsed() < age) {
            return;
        }
        *last = Some(Instant::now());
    }
    act("wifi scan", move |conn| async move {
        otto_network::request_scan(&conn, &device).await
    });
}

/// How long until [`scan_soon`] asks again: an open menu keeps the list
/// current by scanning on this beat. With no request on record (no Wi-Fi
/// device to scan) it is a full interval, never zero, or the loop would
/// spin.
pub fn until_next_scan() -> Duration {
    LAST_SCAN_REQUEST
        .lock()
        .unwrap()
        .map_or(SCAN_INTERVAL, |at| {
            SCAN_INTERVAL.saturating_sub(at.elapsed())
        })
}

/// Dialogs the menu asked for, for the app to open.
static DIALOG_REQUESTS: Mutex<Vec<crate::join_dialog::Purpose>> = Mutex::new(Vec::new());

fn request_dialog(purpose: crate::join_dialog::Purpose) {
    DIALOG_REQUESTS.lock().unwrap().push(purpose);
    AppContext::request_wakeup();
}

/// The next dialog the menu asked for.
pub fn take_dialog_request() -> Option<crate::join_dialog::Purpose> {
    let mut requests = DIALOG_REQUESTS.lock().unwrap();
    (!requests.is_empty()).then(|| requests.remove(0))
}

/// Join `network` with the password typed for it.
pub fn join_with_password(device: String, network: WifiNetwork, password: String) {
    join(network.ssid.clone(), move |conn| async move {
        otto_network::connect_wifi_with_password(&conn, &device, &network, &password).await
    });
}

/// Join a hidden network by name.
pub fn join_hidden(
    device: String,
    name: Vec<u8>,
    key: Option<otto_network::KeyKind>,
    password: String,
) {
    act("wifi connect", move |conn| async move {
        otto_network::connect_hidden(&conn, &device, &name, key, &password).await
    });
}

/// A menu entry was chosen.
pub fn activate(action_id: &str) {
    let snapshot = snapshot();
    if action_id == "wifi" {
        // Against the radio as it is, not NetworkManager's switch alone: a
        // radio a kill switch holds off reads as off, and choosing Wi-Fi then
        // turns it on, lifting a soft block (otto_network::set_wifi_enabled).
        let on = !snapshot.wifi_on();
        act("wifi switch", move |conn| async move {
            otto_network::set_wifi_enabled(&conn, on).await
        });
    } else if let Some(hex) = action_id.strip_prefix("net:") {
        let Some(wifi) = snapshot.wifi else { return };
        let Some(network) = wifi
            .networks
            .into_iter()
            .find(|n| encode_ssid(&n.ssid) == hex)
        else {
            return;
        };
        if network.state != LinkState::Idle {
            return;
        }
        let device = wifi.device.path;
        if network.needs_password() {
            request_dialog(crate::join_dialog::Purpose::Join { device, network });
            return;
        }
        join(network.ssid.clone(), move |conn| async move {
            otto_network::connect_wifi(&conn, &device, &network).await
        });
    } else if action_id == "hidden" {
        if let Some(wifi) = snapshot.wifi {
            request_dialog(crate::join_dialog::Purpose::Hidden {
                device: wifi.device.path,
            });
        }
    } else if action_id == "disconnect" {
        let Some(device) = snapshot.wifi.map(|w| w.device.path) else {
            return;
        };
        act("wifi disconnect", move |conn| async move {
            otto_network::disconnect_device(&conn, &device).await
        });
    } else if let Some(path) = action_id.strip_prefix("vpn:") {
        let Some(vpn) = snapshot.vpns.into_iter().find(|v| v.path == path) else {
            return;
        };
        act("vpn", move |conn| async move {
            match vpn.active {
                Some(active) => otto_network::deactivate(&conn, &active).await,
                None => otto_network::activate(&conn, &vpn.path).await,
            }
        });
    }
}

/// A network name as an action id: hex, since a name can hold any byte,
/// a colon included.
fn encode_ssid(ssid: &[u8]) -> String {
    ssid.iter().map(|b| format!("{b:02x}")).collect()
}

// ---------------------------------------------------------------------------
// Menu
// ---------------------------------------------------------------------------

/// The freedesktop icon for a signal.
fn signal_icon(bars: u8) -> MenuItemIcon {
    let name = match bars {
        0 => "network-wireless-signal-weak-symbolic",
        1 => "network-wireless-signal-ok-symbolic",
        2 => "network-wireless-signal-good-symbolic",
        _ => "network-wireless-signal-excellent-symbolic",
    };
    MenuItemIcon::Named(name.into())
}

/// How a network's row reads, with the menu's own join laid over what
/// NetworkManager reports: the row picked says it is connecting at once, and the network
/// being left loses its check.
#[derive(Debug, Clone, Copy, PartialEq)]
enum RowState {
    Idle,
    Joining,
    Connected,
    Failed,
}

fn row_state(network: &WifiNetwork, join: Option<&Join>) -> RowState {
    match join {
        Some(Join::Pending { ssid, .. }) if *ssid == network.ssid => RowState::Joining,
        Some(Join::Pending { .. }) => match network.state {
            LinkState::Connecting => RowState::Joining,
            _ => RowState::Idle,
        },
        Some(Join::Failed { ssid }) if *ssid == network.ssid => RowState::Failed,
        _ => match network.state {
            LinkState::Idle => RowState::Idle,
            LinkState::Connecting => RowState::Joining,
            LinkState::Connected => RowState::Connected,
        },
    }
}

fn network_item(network: &WifiNetwork, state: RowState) -> KitMenuItem {
    let mut item = KitMenuItem::action(network.name())
        .with_action_id(format!("net:{}", encode_ssid(&network.ssid)))
        .with_icon(signal_icon(network.bars()))
        .stays_open();
    // The dimmed column at the row's end: how the join is going, else the
    // lock where a menu has room for one.
    let note = match state {
        RowState::Joining => Some(otto_kit::t!("bar-network-joining")),
        RowState::Failed => Some(otto_kit::t!("bar-network-join-failed")),
        _ if network.security.is_secured() => Some(otto_kit::t!("bar-network-secured")),
        _ => None,
    };
    if let Some(note) = note {
        item = item.with_shortcut(note);
    }
    item = match state {
        RowState::Connected => item.with_checked(true),
        _ => item.with_check_gutter(),
    };
    if network.security == Security::Enterprise && network.saved.is_none() {
        // 802.1X needs an identity and a method the menu cannot ask for.
        item = item.disabled();
    }
    item
}

/// The menu's items for `snapshot`. `settings` is whether there is a
/// settings app to open.
pub fn menu_items(snapshot: &Snapshot, settings: bool) -> Vec<KitMenuItem> {
    let mut items = Vec::new();

    if let Some(wifi) = &snapshot.wifi {
        if snapshot.wifi_hard_blocked() {
            // Nothing on screen can turn it on: say what can.
            items.push(
                KitMenuItem::action(otto_kit::t!("bar-network-wifi-hard-blocked"))
                    .with_check_gutter()
                    .with_switch(false)
                    .disabled(),
            );
        } else {
            items.push(
                KitMenuItem::action(otto_kit::t!("bar-network-wifi"))
                    .with_action_id("wifi".to_string())
                    .with_check_gutter()
                    .with_switch(snapshot.wifi_on()),
            );
            if snapshot.wifi_soft_blocked() {
                // Off with the airplane key or another switch: choosing
                // Wi-Fi above turns it back on.
                items.push(
                    KitMenuItem::action(otto_kit::t!("bar-network-wifi-soft-blocked"))
                        .with_check_gutter()
                        .disabled(),
                );
            }
        }

        if snapshot.wifi_on() {
            items.push(KitMenuItem::separator());
            let join = JOIN.lock().unwrap().clone();
            let state_of = |n: &WifiNetwork| row_state(n, join.as_ref());
            // A network being joined, or one that just failed, shows in the
            // main list even when it is not saved, so its row stays in view.
            let (known, other): (Vec<_>, Vec<_>) = wifi
                .networks
                .iter()
                .partition(|n| n.saved.is_some() || state_of(n) != RowState::Idle);
            if wifi.networks.is_empty() {
                items.push(KitMenuItem::action(otto_kit::t!("bar-network-none-found")).disabled());
            }
            for network in &known {
                let state = state_of(network);
                items.push(network_item(network, state));
                if state == RowState::Connected {
                    if let Some(detail) = link_detail(wifi) {
                        items.push(KitMenuItem::action(detail).with_check_gutter().disabled());
                    }
                }
            }
            if !other.is_empty() {
                let others: Vec<_> = other.iter().map(|n| network_item(n, state_of(n))).collect();
                if known.is_empty() {
                    // Nothing saved in range: no reason to fold the list.
                    items.extend(others);
                } else {
                    items.push(KitMenuItem::submenu(
                        otto_kit::t!("bar-network-other"),
                        others,
                    ));
                }
            }
            items.push(
                KitMenuItem::action(otto_kit::t!("bar-network-join-other"))
                    .with_action_id("hidden".to_string())
                    .with_check_gutter(),
            );
        }
    }

    let wired: Vec<_> = snapshot
        .devices
        .iter()
        .filter(|d| d.kind == DeviceKind::Ethernet)
        .collect();
    if !wired.is_empty() {
        if !items.is_empty() {
            items.push(KitMenuItem::separator());
        }
        for device in wired {
            let label = match (device.state, device.speed_mbps) {
                (DeviceState::Connected, Some(speed)) => otto_kit::t_owned!(
                    "bar-network-ethernet-connected-speed",
                    speed = otto_network::format_rate(u64::from(speed) * 1000)
                ),
                (DeviceState::Connected, None) => {
                    otto_kit::t!("bar-network-ethernet-connected").to_string()
                }
                (DeviceState::Connecting, _) => {
                    otto_kit::t!("bar-network-ethernet-connecting").to_string()
                }
                (DeviceState::Unavailable, _) => {
                    otto_kit::t!("bar-network-ethernet-unplugged").to_string()
                }
                _ => otto_kit::t!("bar-network-ethernet-disconnected").to_string(),
            };
            items.push(
                KitMenuItem::action(label)
                    .with_icon(MenuItemIcon::Named("network-wired-symbolic".into()))
                    .disabled(),
            );
        }
    }

    if !snapshot.vpns.is_empty() {
        items.push(KitMenuItem::separator());
        for vpn in &snapshot.vpns {
            let label = match vpn.state {
                LinkState::Connecting => {
                    otto_kit::t_owned!("bar-network-connecting", name = vpn.id.clone())
                }
                _ => vpn.id.clone(),
            };
            items.push(
                KitMenuItem::action(label)
                    .with_action_id(format!("vpn:{}", vpn.path))
                    .with_checked(vpn.state == LinkState::Connected),
            );
        }
    }

    let connected = snapshot.connected_network().map(|n| n.name());
    if connected.is_some() || settings {
        items.push(KitMenuItem::separator());
    }
    if let Some(name) = connected {
        items.push(
            KitMenuItem::action(otto_kit::t_owned!("bar-network-disconnect", name = name))
                .with_action_id("disconnect".to_string()),
        );
    }
    if settings {
        items.push(
            KitMenuItem::action(otto_kit::t!("bar-network-settings"))
                .with_action_id("settings".to_string()),
        );
    }
    items
}

/// The line under the connected network: band, channel and link rate, what
/// macOS hides behind Option-click.
fn link_detail(wifi: &otto_network::WifiDevice) -> Option<String> {
    let ap = wifi.active_ap.as_ref()?;
    let mut parts = Vec::new();
    let band = ap.band().label();
    if !band.is_empty() {
        parts.push(band.to_string());
    }
    if ap.channel() > 0 {
        parts.push(otto_kit::t_owned!(
            "bar-network-channel",
            channel = ap.channel().to_string()
        ));
    }
    if let Some(rate) = wifi.bitrate_kbps {
        parts.push(otto_network::format_rate(u64::from(rate)));
    }
    if let Some(ip) = wifi
        .device
        .link
        .as_ref()
        .and_then(|l| l.ipv4.first())
        .and_then(|a| a.split('/').next())
    {
        parts.push(ip.to_string());
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// The indicator's state in words, for a screen reader.
pub fn label() -> String {
    let snapshot = snapshot();
    let state = match snapshot.glyph() {
        Glyph::Hidden | Glyph::Disconnected => {
            otto_kit::t!("bar-network-label-disconnected").to_string()
        }
        Glyph::WifiOff if snapshot.wifi_hard_blocked() => {
            otto_kit::t!("bar-network-label-hard-blocked").to_string()
        }
        Glyph::WifiOff => otto_kit::t!("bar-network-label-off").to_string(),
        Glyph::Connecting => otto_kit::t!("bar-network-label-connecting").to_string(),
        Glyph::Wired => otto_kit::t!("bar-network-label-wired").to_string(),
        Glyph::Wifi(bars) => {
            let signal = match bars {
                0 => otto_kit::t!("bar-network-signal-weak"),
                1 => otto_kit::t!("bar-network-signal-fair"),
                2 => otto_kit::t!("bar-network-signal-good"),
                _ => otto_kit::t!("bar-network-signal-excellent"),
            };
            let name = snapshot
                .connected_network()
                .map(|n| n.name())
                .unwrap_or_default();
            otto_kit::t_owned!("bar-network-label-wifi", name = name, signal = signal)
        }
    };
    if snapshot.limited() {
        otto_kit::t_owned!("bar-network-label-limited", state = state)
    } else {
        state
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// The fan's width, and the wired glyph's.
const GLYPH_WIDTH: f32 = 19.0;
/// Room for the exclamation mark of a connection with no internet.
const LIMITED_WIDTH: f32 = 4.0;
/// Radii of the fan's three arcs, inside out.
const ARC_RADII: [f32; 3] = [4.6, 8.2, 11.8];
const ARC_STROKE: f32 = 2.1;
/// The dot at the fan's point.
const DOT_RADIUS: f32 = 1.7;
/// Alpha of a bar that is not lit.
const UNLIT: f32 = 0.28;
/// How long each step of the connecting animation shows.
const STEP: Duration = Duration::from_millis(350);

/// When the animation started; the steps are counted from here.
static ANIMATION_EPOCH: LazyLock<Instant> = LazyLock::new(Instant::now);
/// The step last drawn, so a wake that changes nothing draws nothing.
static LAST_STEP: AtomicU64 = AtomicU64::new(u64::MAX);

/// Whether the indicator is animating.
pub fn animating() -> bool {
    glyph() == Glyph::Connecting
}

/// How long until the animation's next step, while it runs.
pub fn until_next_step() -> Option<Duration> {
    if !animating() {
        return None;
    }
    let elapsed = ANIMATION_EPOCH.elapsed().as_millis() as u64;
    let step = STEP.as_millis() as u64;
    Some(Duration::from_millis(step - elapsed % step))
}

fn current_step() -> u64 {
    ANIMATION_EPOCH.elapsed().as_millis() as u64 / STEP.as_millis() as u64
}

/// Whether the animation moved on since it was last drawn.
pub fn step_changed() -> bool {
    animating() && LAST_STEP.load(Ordering::Relaxed) != current_step()
}

/// How wide the indicator is, or zero when it is not drawn.
pub fn width() -> f32 {
    if !visible() {
        return 0.0;
    }
    if SNAPSHOT.lock().unwrap().limited() {
        GLYPH_WIDTH + LIMITED_WIDTH
    } else {
        GLYPH_WIDTH
    }
}

/// Draw the indicator at `x`, vertically centred in a bar `height` tall.
pub fn draw(canvas: &Canvas, x: f32, height: f32, color: Color) {
    let glyph = glyph();
    if glyph == Glyph::Hidden {
        return;
    }
    let limited = SNAPSHOT.lock().unwrap().limited();
    // A connection with no internet is drawn fainter, so the exclamation
    // mark beside it reads as the point.
    let lit = if limited {
        with_alpha(color, 0.6)
    } else {
        color
    };
    let unlit = with_alpha(color, UNLIT);

    match glyph {
        Glyph::Wired => draw_wired(canvas, x, height, lit),
        Glyph::Wifi(bars) => draw_fan(canvas, x, height, bars as usize + 1, lit, unlit),
        Glyph::Connecting => {
            let step = current_step();
            LAST_STEP.store(step, Ordering::Relaxed);
            // The dot alone, then one arc more each step.
            draw_fan(canvas, x, height, (step % 4) as usize + 1, lit, unlit);
        }
        Glyph::Disconnected => draw_fan(canvas, x, height, 0, lit, unlit),
        Glyph::WifiOff => {
            draw_fan(canvas, x, height, 0, lit, unlit);
            let mut paint = stroke(color, 1.6);
            paint.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
            let (top, bottom) = fan_extent(height);
            canvas.draw_line((x + 3.0, top), (x + GLYPH_WIDTH - 3.0, bottom), &paint);
        }
        Glyph::Hidden => {}
    }

    if limited {
        let mark_x = x + GLYPH_WIDTH + LIMITED_WIDTH / 2.0;
        let (top, bottom) = fan_extent(height);
        let mut paint = stroke(color, 1.8);
        paint.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
        canvas.draw_line((mark_x, top + 2.0), (mark_x, bottom - 4.0), &paint);
        let mut dot = Paint::default();
        dot.set_anti_alias(true);
        dot.set_color(color);
        canvas.draw_circle((mark_x, bottom - 0.9), 1.1, &dot);
    }
}

/// The dialog's badge: the fan in white on a rounded square of `color`,
/// with a padlock when the network is secured.
pub fn draw_badge(canvas: &Canvas, x: f32, y: f32, size: f32, color: Color, locked: bool) {
    let mut fill = Paint::default();
    fill.set_anti_alias(true);
    fill.set_color(color);
    let square = Rect::from_xywh(x, y, size, size);
    canvas.draw_round_rect(square, size * 0.25, size * 0.25, &fill);
    canvas.save();
    let scale = size / 30.0;
    canvas.translate((x + (size - GLYPH_WIDTH * scale) / 2.0, y + size * 0.1));
    canvas.scale((scale, scale));
    draw_fan(canvas, 0.0, 30.0, 4, Color::WHITE, Color::WHITE);
    canvas.restore();
    if locked {
        let w = size * 0.34;
        let body = Rect::from_xywh(x + size - w - 2.0, y + size - w * 0.8 - 2.0, w, w * 0.8);
        let mut lock = Paint::default();
        lock.set_anti_alias(true);
        // A ring of the badge's colour first, so the padlock stands apart
        // from the fan it sits on.
        lock.set_color(color);
        canvas.draw_round_rect(body.with_outset((2.0, 2.0)), 3.0, 3.0, &lock);
        lock.set_color(Color::WHITE);
        canvas.draw_round_rect(body, 2.0, 2.0, &lock);
        let shackle = Rect::from_xywh(body.left + w * 0.2, body.top - w * 0.45, w * 0.6, w * 0.8);
        let ring = stroke(Color::WHITE, 1.6);
        canvas.draw_arc(shackle, 180.0, 180.0, false, &ring);
    }
}

fn stroke(color: Color, width: f32) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(otto_kit::skia::paint::Style::Stroke);
    paint.set_stroke_width(width);
    paint.set_color(color);
    paint
}

/// The top and bottom of the fan, centred in the bar.
fn fan_extent(height: f32) -> (f32, f32) {
    let fan_height = ARC_RADII[2] + ARC_STROKE / 2.0 + DOT_RADIUS;
    let top = ((height - fan_height) / 2.0).round();
    (top, top + fan_height)
}

/// The Wi-Fi fan: a dot and three arcs above it. `lit` counts the parts
/// drawn full strength, the dot first.
fn draw_fan(canvas: &Canvas, x: f32, height: f32, lit: usize, on: Color, off: Color) {
    let (_, bottom) = fan_extent(height);
    let cx = x + GLYPH_WIDTH / 2.0;
    let cy = bottom - DOT_RADIUS;

    let mut dot = Paint::default();
    dot.set_anti_alias(true);
    dot.set_color(if lit >= 1 { on } else { off });
    canvas.draw_circle((cx, cy), DOT_RADIUS, &dot);

    for (i, radius) in ARC_RADII.iter().enumerate() {
        let mut paint = stroke(if lit >= i + 2 { on } else { off }, ARC_STROKE);
        paint.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
        let oval = Rect::from_xywh(cx - radius, cy - radius, radius * 2.0, radius * 2.0);
        // Skia's angles run clockwise from the right: 225° to 315° is the
        // quarter above the centre.
        canvas.draw_arc(oval, 225.0, 90.0, false, &paint);
    }
}

/// The wired glyph: three linked boxes, a network in its simplest drawing.
fn draw_wired(canvas: &Canvas, x: f32, height: f32, color: Color) {
    let (top, bottom) = fan_extent(height);
    let box_size = 5.0;
    let cx = x + GLYPH_WIDTH / 2.0;
    let mut fill = Paint::default();
    fill.set_anti_alias(true);
    fill.set_color(color);
    let upper = Rect::from_xywh(cx - box_size / 2.0, top, box_size, box_size);
    let left = Rect::from_xywh(x + 2.0, bottom - box_size, box_size, box_size);
    let right = Rect::from_xywh(
        x + GLYPH_WIDTH - 2.0 - box_size,
        bottom - box_size,
        box_size,
        box_size,
    );
    for r in [upper, left, right] {
        canvas.draw_round_rect(r, 1.2, 1.2, &fill);
    }
    let line = stroke(color, 1.4);
    let mid = (top + box_size + bottom - box_size) / 2.0;
    canvas.draw_line((cx, top + box_size), (cx, mid), &line);
    canvas.draw_line((left.center_x(), mid), (right.center_x(), mid), &line);
    canvas.draw_line((left.center_x(), mid), (left.center_x(), left.top), &line);
    canvas.draw_line(
        (right.center_x(), mid),
        (right.center_x(), right.top),
        &line,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use otto_network::{Device, WifiDevice};

    fn snapshot_with(networks: Vec<WifiNetwork>) -> Snapshot {
        let device = Device::new("/d/1", DeviceKind::Wifi, "wlan0", DeviceState::Connected);
        Snapshot {
            running: true,
            wifi_enabled: true,
            wifi_hardware_enabled: true,
            devices: vec![device.clone()],
            wifi: Some(WifiDevice::new(device, networks)),
            ..Snapshot::default()
        }
    }

    fn network(name: &str, saved: bool, state: LinkState) -> WifiNetwork {
        WifiNetwork {
            ssid: name.as_bytes().to_vec(),
            strength: 70,
            security: Security::Personal,
            access_point: format!("/ap/{name}"),
            saved: saved.then(|| format!("/c/{name}")),
            state,
            wpa3_only: false,
        }
    }

    fn labels(items: &[KitMenuItem]) -> Vec<String> {
        items
            .iter()
            .map(|i| i.label().unwrap_or("—").to_string())
            .collect()
    }

    #[test]
    fn other_networks_fold_under_saved_ones() {
        let snapshot = snapshot_with(vec![
            network("Home", true, LinkState::Connected),
            network("Cafe", false, LinkState::Idle),
        ]);
        let items = menu_items(&snapshot, true);
        let labels = labels(&items);
        assert_eq!(labels[0], otto_kit::t!("bar-network-wifi"));
        assert!(labels.contains(&"Home".to_string()));
        assert!(!labels.contains(&"Cafe".to_string()));
        let other = items
            .iter()
            .find(|i| i.has_submenu())
            .expect("an Other Networks submenu");
        assert_eq!(other.submenu_items().unwrap()[0].label(), Some("Cafe"));
    }

    #[test]
    fn with_nothing_saved_the_list_is_flat() {
        let snapshot = snapshot_with(vec![network("Cafe", false, LinkState::Idle)]);
        let items = menu_items(&snapshot, false);
        assert!(items.iter().all(|i| !i.has_submenu()));
        assert!(labels(&items).contains(&"Cafe".to_string()));
    }

    #[test]
    fn wifi_off_hides_the_list() {
        let mut snapshot = snapshot_with(vec![network("Home", true, LinkState::Idle)]);
        snapshot.wifi_enabled = false;
        let labels = labels(&menu_items(&snapshot, false));
        assert!(!labels.contains(&"Home".to_string()));
    }

    #[test]
    fn a_new_secured_network_asks_for_its_password_first() {
        let snapshot = snapshot_with(vec![network("Cafe", false, LinkState::Idle)]);
        *SNAPSHOT.lock().unwrap() = snapshot;
        activate(&format!("net:{}", encode_ssid(b"Cafe")));
        let request = take_dialog_request().expect("a password dialog");
        assert!(matches!(
            request,
            crate::join_dialog::Purpose::Join { ref network, .. } if network.name() == "Cafe"
        ));
    }

    #[test]
    fn a_kill_switch_reads_as_off_in_the_menu() {
        let mut snapshot = snapshot_with(vec![network("Home", true, LinkState::Idle)]);
        // The physical switch: nothing to choose, and no list under it.
        snapshot.wifi_hardware_enabled = false;
        let items = menu_items(&snapshot, false);
        assert_eq!(
            items[0].label(),
            Some(otto_kit::t!("bar-network-wifi-hard-blocked"))
        );
        assert!(!items[0].is_enabled());
        assert!(!labels(&items).contains(&"Home".to_string()));

        // The airplane key: Wi-Fi can be chosen, unticked, with a line saying
        // why it is off.
        snapshot.wifi_hardware_enabled = true;
        snapshot.wifi_block.soft = true;
        let items = menu_items(&snapshot, false);
        assert_eq!(items[0].action_id(), Some("wifi"));
        assert!(items[0].is_enabled());
        assert_eq!(items[0].switch, Some(false));
        assert_eq!(
            items[1].label(),
            Some(otto_kit::t!("bar-network-wifi-soft-blocked"))
        );
        assert!(!labels(&items).contains(&"Home".to_string()));
    }

    #[test]
    fn join_other_network_is_offered_with_wifi_on() {
        let snapshot = snapshot_with(Vec::new());
        let items = menu_items(&snapshot, false);
        assert!(items.iter().any(|i| i.action_id() == Some("hidden")));
    }

    #[test]
    fn a_name_survives_the_action_id() {
        let ssid = b"caf\xc3\xa9:1";
        assert_eq!(encode_ssid(ssid), "636166c3a93a31");
    }
}
