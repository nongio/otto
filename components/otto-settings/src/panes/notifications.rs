//! The Notifications pane: Do Not Disturb, the bell in the top bar, and what
//! each app's notifications do.
//!
//! - **Do Not Disturb** and **Show in the top bar** are the compositor's
//!   `notifications.do_not_disturb` and `topbar.show_notifications`.
//!   otto-islands and otto-bar follow `Changed` themselves.
//! - **Apps** lists the apps in xdg-permission-store's `notifications` table,
//!   each with **Banners**, **Stack Only** or **Off**. An app is recorded
//!   there the first time it notifies. `no` drops its notifications: the
//!   portal's Notification interface does for apps that notify through it
//!   (Flatpak apps), and otto-islands' notification daemon does for every app
//!   that calls it directly (see islands' `notification_permission`).
//!   [`store::NO_BANNERS`] beside `yes` lets them through without opening a
//!   banner, so they settle straight into their stack.
//!
//! Settings writes the store directly. Unsandboxed apps that notify through
//! the portal share the empty app id, so their row speaks for all of them.
//!
//! The store is read on a thread of its own when the pane comes on screen and
//! whenever it signals `Changed`, never while drawing: the model is rebuilt
//! every frame.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};

use crate::model::{group, untitled, Control, Pane, Row};
use otto_kit::permission_store::{self as store, Entry, Store};

/// What an app's notifications do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// A banner opens on arrival, then it settles into its stack.
    Banners,
    /// It settles straight into its stack.
    StackOnly,
    /// Dropped.
    Off,
}

impl Delivery {
    const ALL: [Delivery; 3] = [Delivery::Banners, Delivery::StackOnly, Delivery::Off];

    fn label(self) -> &'static str {
        match self {
            Delivery::Banners => otto_kit::t!("notifications-delivery-banners"),
            Delivery::StackOnly => otto_kit::t!("notifications-delivery-stack-only"),
            Delivery::Off => otto_kit::t!("notifications-delivery-off"),
        }
    }

    fn from_label(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.label() == label)
    }

    /// What the table says about an app. A missing answer is yes: the portal
    /// lets an app with none through.
    fn of(permissions: &[String]) -> Self {
        if permissions.iter().any(|p| p == "no") {
            Delivery::Off
        } else if permissions.iter().any(|p| p == store::NO_BANNERS) {
            Delivery::StackOnly
        } else {
            Delivery::Banners
        }
    }

    /// How it is written to the table.
    fn permissions(self) -> &'static [&'static str] {
        match self {
            Delivery::Banners => &["yes"],
            Delivery::StackOnly => &["yes", store::NO_BANNERS],
            Delivery::Off => &["no"],
        }
    }
}

/// An app in the `notifications` table.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Sender {
    app: String,
    delivery: Delivery,
}

/// The store as last read.
#[derive(Debug, Clone, PartialEq)]
enum Snapshot {
    Pending,
    Unavailable,
    Ready(Vec<Sender>),
}

static SNAPSHOT: RwLock<Snapshot> = RwLock::new(Snapshot::Pending);
static SHOWN: AtomicBool = AtomicBool::new(false);
static WATCHING: AtomicBool = AtomicBool::new(false);

/// The prefix of an app row's identifier when it has no pop-up slot; the
/// rest is the app id.
const SENDER_ROW: &str = "notifications.app:";

/// The apps in the `notifications` table's one entry, by app id.
fn senders(entries: &[Entry]) -> Vec<Sender> {
    let mut senders: Vec<Sender> = entries
        .iter()
        .filter(|entry| entry.table == store::NOTIFICATIONS && entry.id == store::NOTIFICATION_ID)
        .flat_map(|entry| &entry.apps)
        .map(|(app, permissions)| Sender {
            app: app.clone(),
            delivery: Delivery::of(permissions),
        })
        .collect();
    senders.sort_by_key(|sender| app_name(&sender.app).to_lowercase());
    senders.dedup_by(|a, b| a.app == b.app);
    senders
}

/// Read the store and keep what it says, then have the pane redrawn.
fn reload() {
    let snapshot = match Store::connect().and_then(|store| store.entries(store::NOTIFICATIONS)) {
        Ok(entries) => Snapshot::Ready(senders(&entries)),
        Err(why) => {
            eprintln!("notifications: cannot read the permission store: {why}");
            Snapshot::Unavailable
        }
    };
    *SNAPSHOT.write().unwrap() = snapshot;
    crate::settings_client::request_redraw();
}

/// Run `work` on a thread of its own: every store call blocks on the bus.
fn in_background(name: &str, work: impl FnOnce() + Send + 'static) {
    if let Err(err) = std::thread::Builder::new().name(name.into()).spawn(work) {
        eprintln!("notifications: could not start {name}: {err}");
    }
}

/// Follow the store's `Changed` signal for as long as the app runs, so an
/// app that notifies for the first time shows up without reopening the pane.
fn watch() {
    if WATCHING.swap(true, Ordering::Relaxed) {
        return;
    }
    in_background("notifications-watch", || {
        let Ok(connection) = zbus::blocking::Connection::session() else {
            return;
        };
        let proxy = match zbus::blocking::Proxy::new(
            &connection,
            "org.freedesktop.impl.portal.PermissionStore",
            "/org/freedesktop/impl/portal/PermissionStore",
            "org.freedesktop.impl.portal.PermissionStore",
        ) {
            Ok(proxy) => proxy,
            Err(err) => {
                eprintln!("notifications: cannot watch the permission store: {err}");
                return;
            }
        };
        let Ok(changes) = proxy.receive_signal("Changed") else {
            return;
        };
        for _ in changes {
            if SHOWN.load(Ordering::Relaxed) {
                reload();
            }
        }
    });
}

/// Tell the pane whether it is on screen. Coming on screen reads the store
/// afresh, showing what was read last until the answer is in.
pub fn set_shown(shown: bool) {
    let was = SHOWN.swap(shown, Ordering::Relaxed);
    if shown && !was {
        watch();
        in_background("notifications-read", reload);
    }
}

/// How many app rows get a pop-up. A pop-up's menu is built at startup,
/// keyed by the row's identifier, so the rows borrow these fixed identifiers
/// in order; any past the last show their answer as text.
const SLOTS: usize = 48;

/// Every pop-up this module owns, for the menu pool built at startup.
pub fn slot_ids() -> &'static [&'static str] {
    static IDS: OnceLock<Vec<&'static str>> = OnceLock::new();
    IDS.get_or_init(|| {
        (0..SLOTS)
            .map(|i| &*format!("notifications.delivery.{i}").leak())
            .collect()
    })
}

/// Which app each slot was given when the pane was last built.
static SLOT_TARGETS: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn slot_target(id: &str) -> Option<String> {
    let index = slot_ids().iter().position(|slot| *slot == id)?;
    SLOT_TARGETS.lock().unwrap().get(index).cloned()
}

/// The choices of one of this module's pop-ups. `None` for any other.
pub fn menu_choices(id: &str) -> Option<Vec<crate::discovery::Choice>> {
    slot_target(id)?;
    Some(
        Delivery::ALL
            .into_iter()
            .map(|delivery| crate::discovery::Choice {
                label: delivery.label().to_string(),
                value: delivery.label().to_string(),
            })
            .collect(),
    )
}

/// A choice was picked in one of this module's pop-ups. Whether `id` is one
/// of them. The row shows the new answer straight away; the store is written
/// on a thread of its own and read back after, which puts the row back if
/// the write did not take.
pub fn choose(id: &str, value: &str) -> bool {
    let Some(app) = slot_target(id) else {
        return false;
    };
    let Some(delivery) = Delivery::from_label(value) else {
        return true;
    };
    if let Snapshot::Ready(senders) = &mut *SNAPSHOT.write().unwrap() {
        if let Some(sender) = senders.iter_mut().find(|s| s.app == app) {
            sender.delivery = delivery;
        }
    }
    in_background("notifications-decide", move || {
        if let Err(why) = Store::connect().and_then(|store| {
            store.set(
                store::NOTIFICATIONS,
                store::NOTIFICATION_ID,
                &app,
                delivery.permissions(),
            )
        }) {
            eprintln!("notifications: could not save {delivery:?} for {app:?}: {why}");
        }
        reload();
    });
    true
}

/// A press on a row's Forget: drop the app's answer, so it is recorded
/// afresh, with banners, the next time it notifies. The other apps' answers
/// share the entry and stay.
pub fn remove(id: &str) {
    let app = match slot_target(id) {
        Some(app) => app,
        None => match id.strip_prefix(SENDER_ROW) {
            Some(app) => app.to_string(),
            None => return,
        },
    };
    let others = match &*SNAPSHOT.read().unwrap() {
        Snapshot::Ready(senders) => senders.iter().any(|sender| sender.app != app),
        _ => return,
    };
    in_background("notifications-forget", move || {
        if let Err(why) = Store::connect().and_then(|store| {
            store.forget(store::NOTIFICATIONS, store::NOTIFICATION_ID, &app, others)
        }) {
            eprintln!("notifications: could not forget {app:?}: {why}");
        }
        reload();
    });
}

/// `text` as a `&'static str`, kept once however often it is asked for.
fn intern(text: String) -> &'static str {
    static INTERNED: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let mut interned = INTERNED.get_or_init(Default::default).lock().unwrap();
    interned
        .entry(text)
        .or_insert_with_key(|text| text.clone().leak())
}

/// What an app id is called: its desktop entry's name, the id itself when it
/// has none, and one name for every unsandboxed app.
fn app_name(app: &str) -> String {
    if app.is_empty() {
        return otto_kit::t_owned!("privacy-app-unsandboxed");
    }
    otto_kit::desktop_entry::lookup_app(app)
        .map(|info| info.name)
        .unwrap_or_else(|| app.to_string())
}

/// A row that says something rather than holding a value.
fn note(text: &'static str) -> Row {
    Row::new(text, Control::Value(String::new()))
}

fn app_rows() -> Vec<Row> {
    let snapshot = SNAPSHOT.read().unwrap();
    let senders = match &*snapshot {
        Snapshot::Pending => return vec![note(otto_kit::t!("privacy-reading"))],
        Snapshot::Unavailable => {
            return vec![note(otto_kit::t!("privacy-store-unavailable"))
                .detail(otto_kit::t!("privacy-store-unavailable-detail"))]
        }
        Snapshot::Ready(senders) if senders.is_empty() => {
            return vec![note(otto_kit::t!("notifications-apps-none"))]
        }
        Snapshot::Ready(senders) => senders,
    };
    let mut slots = Vec::new();
    let rows = senders
        .iter()
        .map(|sender| {
            let label = intern(app_name(&sender.app));
            let shown = sender.delivery.label().to_string();
            let mut row = match slot_ids().get(slots.len()) {
                Some(slot) => {
                    slots.push(sender.app.clone());
                    let mut row = Row::new(label, Control::Select(shown));
                    row.id = Some(slot);
                    row
                }
                None => {
                    let mut row = Row::new(label, Control::Value(shown));
                    row.id = Some(intern(format!("{SENDER_ROW}{}", sender.app)));
                    row
                }
            };
            if sender.app.is_empty() {
                row = row.detail(otto_kit::t!("privacy-applies-to-unsandboxed"));
            }
            row.removable(true)
                .remove_label(otto_kit::t!("privacy-forget"))
        })
        .collect();
    *SLOT_TARGETS.lock().unwrap() = slots;
    rows
}

pub fn build() -> Pane {
    Pane {
        name: otto_kit::t!("settings-pane-notifications"),
        icon: "notifications",
        intro: None,
        groups: vec![
            untitled(vec![
                Row::new(
                    otto_kit::t!("notifications-do-not-disturb"),
                    Control::Toggle(false),
                )
                .detail(otto_kit::t!("notifications-do-not-disturb-detail"))
                .id("notifications.do_not_disturb"),
                Row::new(
                    otto_kit::t!("notifications-show-in-top-bar"),
                    Control::Toggle(false),
                )
                .detail(otto_kit::t!("notifications-show-in-top-bar-detail"))
                .id("topbar.show_notifications"),
            ]),
            group(otto_kit::t!("notifications-group-apps"), app_rows()),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn every_delivery_reads_back_as_written() {
        for delivery in Delivery::ALL {
            assert_eq!(Delivery::of(&strings(delivery.permissions())), delivery);
        }
    }

    #[test]
    fn an_app_without_an_answer_gets_banners() {
        assert_eq!(Delivery::of(&[]), Delivery::Banners);
    }

    #[test]
    fn senders_come_from_the_notifications_entry_only() {
        let entry = |table: &str, id: &str, app: &str, permissions: &[&str]| Entry {
            table: table.into(),
            id: id.into(),
            apps: vec![(app.into(), strings(permissions))],
            restored: None,
            vendor: None,
            program: None,
        };
        let entries = [
            entry(
                store::NOTIFICATIONS,
                store::NOTIFICATION_ID,
                "b.app",
                &["no"],
            ),
            entry(store::SCREENSHOT, store::SCREENSHOT_ID, "c.app", &["yes"]),
            entry(
                store::NOTIFICATIONS,
                store::NOTIFICATION_ID,
                "a.app",
                &["yes", store::NO_BANNERS],
            ),
        ];
        assert_eq!(
            senders(&entries),
            vec![
                Sender {
                    app: "a.app".into(),
                    delivery: Delivery::StackOnly
                },
                Sender {
                    app: "b.app".into(),
                    delivery: Delivery::Off
                },
            ]
        );
    }
}
