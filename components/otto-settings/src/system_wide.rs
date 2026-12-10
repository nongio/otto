//! Save System-Wide…: a pane's settings saved for everyone on the computer.
//!
//! Every pane with settings of its own ends in a row with this button. It
//! opens a sheet listing what will be saved, with a checkbox that locks the
//! settings so other users cannot change them (checked when any of them is
//! locked already; unchecking unlocks them). Saving calls the compositor's
//! `SetSystem`, which asks for an administrator's password and writes
//! `/etc/otto/config.toml`. The call waits on the password, so it runs on a
//! thread of its own and the sheet shows it is waiting.

use std::sync::{Mutex, OnceLock};

use crate::model::{untitled, Control, Group, Pane, Row};
use crate::panes::account::SheetView;
use crate::settings_client::{self, SystemRefusal};
use crate::sheet::SheetCheck;

/// The sheet while it is up.
struct Open {
    pane: &'static str,
    /// The pane's settings, with the labels their rows show.
    settings: Vec<(&'static str, &'static str)>,
    lock: bool,
    busy: bool,
    message: Option<(String, bool)>,
}

static OPEN: Mutex<Option<Open>> = Mutex::new(None);

fn open() -> std::sync::MutexGuard<'static, Option<Open>> {
    OPEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The label of the row that carries the button. Unique within a pane, which
/// is how a press finds its way here.
fn row_label() -> &'static str {
    otto_kit::t!("settings-system-wide-row")
}

fn button_label() -> &'static str {
    otto_kit::t!("settings-system-wide-button")
}

fn buttons() -> &'static [&'static str] {
    static BUTTONS: OnceLock<[&'static str; 1]> = OnceLock::new();
    BUTTONS.get_or_init(|| [button_label()])
}

/// The settings in `pane` a user can save system-wide, with their rows'
/// labels: rows bound to a schema setting that is not system-only already.
fn savable(pane: &Pane) -> Vec<(&'static str, &'static str)> {
    pane.groups
        .iter()
        .flat_map(|group| &group.rows)
        .filter_map(|row| {
            let id = row.id?;
            let desc = settings_client::describe(id)?;
            (!desc.system_only).then_some((id, row.label))
        })
        .collect()
}

/// The group that ends `pane`, when it has settings to save system-wide.
/// `None` for a pane with none, and while the compositor is not answering.
pub fn group_for(pane: &Pane) -> Option<Group> {
    if savable(pane).is_empty() {
        return None;
    }
    Some(untitled(vec![Row::new(
        row_label(),
        Control::Button(buttons()),
    )
    .detail(otto_kit::t!("settings-system-wide-detail"))]))
}

/// A push button let go on, in `pane`. Opens the sheet when it is ours.
pub fn press(row: &str, button: &str, pane: Option<&Pane>) {
    if row != row_label() || button != button_label() {
        return;
    }
    let Some(pane) = pane else {
        return;
    };
    let settings = savable(pane);
    if settings.is_empty() {
        return;
    }
    let lock = settings
        .iter()
        .any(|(id, _)| settings_client::is_locked(id));
    *open() = Some(Open {
        pane: pane.name,
        settings,
        lock,
        busy: false,
        message: None,
    });
}

/// The sheet, while it is up.
pub fn sheet() -> Option<SheetView> {
    let state = open();
    let open = state.as_ref()?;
    let listed: Vec<String> = open
        .settings
        .iter()
        .filter_map(|(id, label)| {
            let value = settings_client::value(id)?;
            Some(format!(
                "{label}: {}",
                settings_client::display_value(id, &value)
            ))
        })
        .collect();
    let body = format!(
        "{} {}",
        otto_kit::t!("settings-system-wide-body"),
        listed.join(" \u{00b7} ")
    );
    Some(SheetView {
        title: otto_kit::t_owned!("settings-system-wide-title", pane = open.pane),
        body: Some(body),
        fields: Vec::new(),
        action: otto_kit::t!("settings-system-wide-save"),
        destructive: false,
        message: if open.busy {
            Some((otto_kit::t_owned!("settings-system-wide-waiting"), false))
        } else {
            open.message.clone()
        },
        busy: open.busy,
        blocked: false,
        // The password dialog belongs to polkit; closing the sheet would not
        // take it down.
        cancellable: !open.busy,
        cancel: true,
        share: None,
        check: Some(SheetCheck {
            label: otto_kit::t_owned!("settings-system-wide-lock"),
            checked: open.lock,
        }),
        table: None,
    })
}

/// Whether the sheet is up.
pub fn is_open() -> bool {
    open().is_some()
}

/// Cancel, Escape. Ignored while the password is being asked for.
pub fn close_sheet() {
    let mut state = open();
    if state.as_ref().is_some_and(|open| !open.busy) {
        *state = None;
    }
}

/// The checkbox was pressed.
pub fn toggle_lock() {
    if let Some(open) = open().as_mut().filter(|open| !open.busy) {
        open.lock = !open.lock;
    }
}

/// Save for Everyone, or Return: hand the pane's values to `SetSystem` on a
/// thread of its own.
pub fn submit() {
    let (values, lock, unlock) = {
        let mut state = open();
        let Some(open) = state.as_mut().filter(|open| !open.busy) else {
            return;
        };
        let ids: Vec<&'static str> = open.settings.iter().map(|(id, _)| *id).collect();
        let values: Vec<(String, settings_client::Value)> = ids
            .iter()
            .filter_map(|id| Some((id.to_string(), settings_client::value(id)?)))
            .collect();
        let (lock, unlock): (Vec<String>, Vec<String>) = if open.lock {
            (ids.iter().map(|id| id.to_string()).collect(), Vec::new())
        } else {
            (
                Vec::new(),
                ids.iter()
                    .filter(|id| settings_client::is_locked(id))
                    .map(|id| id.to_string())
                    .collect(),
            )
        };
        open.busy = true;
        open.message = None;
        (values, lock, unlock)
    };

    let spawned = std::thread::Builder::new()
        .name("set-system".into())
        .spawn(move || {
            let result = settings_client::set_system(&values, &lock, &unlock);
            {
                let mut state = open();
                match result {
                    Ok(()) => *state = None,
                    Err(refusal) => {
                        if let Some(open) = state.as_mut() {
                            open.busy = false;
                            open.message = Some(match refusal {
                                SystemRefusal::Cancelled => {
                                    (otto_kit::t_owned!("settings-system-wide-cancelled"), false)
                                }
                                SystemRefusal::Failed(why) => (why, true),
                            });
                        }
                    }
                }
            }
            settings_client::request_redraw();
        });
    if let Err(err) = spawned {
        eprintln!("system-wide save: could not start its thread ({err})");
        if let Some(open) = open().as_mut() {
            open.busy = false;
        }
    }
}

/// Save one system-only setting (the greeter's) for everyone. Waits on the
/// password on a thread of its own; a refusal leaves the old value showing.
pub fn apply_system_only(id: &str, value: settings_client::Value) {
    let owned = id.to_string();
    let spawned = std::thread::Builder::new()
        .name("set-system".into())
        .spawn(move || {
            if let Err(refusal) = settings_client::set_system(&[(owned.clone(), value)], &[], &[]) {
                eprintln!("{owned}: not saved ({refusal:?})");
            }
            // Whatever a drag previewed is now either saved or refused;
            // either way the store has the truth.
            settings_client::take_preview(&owned);
            settings_client::request_redraw();
        });
    if let Err(err) = spawned {
        eprintln!("{id}: could not start the system-wide save ({err})");
    }
}
