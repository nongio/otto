//! Sleeping and powering off on the compositor's behalf.
//!
//! The lid and the power button reach logind through `otto_kit::power`, the
//! same calls the sleep buttons make, so `[power_management] sleep` means one
//! thing everywhere. logind answers a sleep only once the machine is on its
//! way down, so every call here runs on a thread of its own and the event
//! loop never waits on the system bus.
//!
//! It also reads systemd-sleep's `HibernateDelaySec`, the one part of how the
//! machine sleeps that lives in systemd's files rather than Otto's.

// Rust guideline compliant 2026-02-21

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Once, OnceLock};

use otto_kit::power::PowerAction;

use crate::config::{Config, SleepAction};

/// The ways of sleeping that need logind's say-so, with their config tokens.
const CHECKED_SLEEPS: [(SleepAction, &str); 2] = [
    (SleepAction::SuspendThenHibernate, "suspend_then_hibernate"),
    (SleepAction::Hibernate, "hibernate"),
];

/// Sleep the way `power_management.sleep` says, falling back to a suspend
/// where the machine cannot (see `otto_kit::power::sleep_unattended`).
pub fn sleep() {
    let preferred = Config::with(|c| c.power_management.sleep);
    in_background("sleep", move || {
        otto_kit::power::sleep_unattended(preferred.into()).map(|_| ())
    });
}

/// Power the machine off.
pub fn shut_down() {
    in_background("shutdown", || {
        otto_kit::power::request_unattended(PowerAction::Shutdown)
    });
}

/// Run `ask` on a thread of its own, logging a refusal or failure.
fn in_background(
    name: &'static str,
    ask: impl FnOnce() -> Result<(), otto_kit::power::PowerError> + Send + 'static,
) {
    let spawned = std::thread::Builder::new()
        .name(format!("power {name}"))
        .spawn(move || {
            if let Err(err) = ask() {
                tracing::error!(action = name, %err, "logind did not act");
            }
        });
    if let Err(err) = spawned {
        tracing::error!(action = name, %err, "could not start the power thread");
    }
}

/// The `power_management.sleep` tokens logind says this machine cannot take.
static UNAVAILABLE: OnceLock<Vec<&'static str>> = OnceLock::new();

/// Start asking logind which ways of sleeping are possible, once, on a
/// thread of its own. Later calls do nothing.
pub fn probe_sleeps() {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        let spawned = std::thread::Builder::new()
            .name("sleep-lookup".to_string())
            .spawn(|| {
                let unavailable = CHECKED_SLEEPS
                    .iter()
                    .filter(|(sleep, _)| !otto_kit::power::can_sleep((*sleep).into()))
                    .map(|(_, token)| *token)
                    .collect();
                let _ = UNAVAILABLE.set(unavailable);
            });
        if let Err(err) = spawned {
            tracing::warn!(%err, "could not start the sleep lookup");
        }
    });
}

/// The `power_management.sleep` choices the machine cannot take. Empty until
/// logind has answered, and never waits for it: the first call starts the
/// lookup.
pub fn unavailable_sleeps() -> Vec<&'static str> {
    probe_sleeps();
    UNAVAILABLE.get().cloned().unwrap_or_default()
}

/// systemd-sleep's `HibernateDelaySec` in force, in seconds; `0` until it
/// has been read, and when no file sets it.
static HIBERNATE_DELAY: AtomicU32 = AtomicU32::new(0);

/// The `HibernateDelaySec` systemd-sleep uses, as last read from its files.
/// `None` before the first read finishes and when no file sets one. Never
/// waits: see [`refresh_hibernate_delay`].
pub fn hibernate_delay() -> Option<u32> {
    match HIBERNATE_DELAY.load(Ordering::Relaxed) {
        0 => None,
        secs => Some(secs),
    }
}

/// Read systemd-sleep's configuration again, on a thread of its own, so
/// [`hibernate_delay`] follows a change to it.
pub fn refresh_hibernate_delay() {
    let spawned = std::thread::Builder::new()
        .name("sleep-conf".to_string())
        .spawn(read_hibernate_delay_now);
    if let Err(err) = spawned {
        tracing::warn!(%err, "could not start reading sleep.conf");
    }
}

/// Read systemd-sleep's configuration on the calling thread. For callers
/// already off the compositor's event loop that need the value before they
/// go on, such as the settings service after a system-wide save.
pub fn read_hibernate_delay_now() {
    let secs = sleep_conf_hibernate_delay(Path::new("/")).unwrap_or(0);
    HIBERNATE_DELAY.store(secs, Ordering::Relaxed);
}

/// The directories systemd reads `sleep.conf` and `sleep.conf.d` from, most
/// important first (`systemd.syntax(7)`).
const SLEEP_CONF_DIRS: [&str; 4] = [
    "etc/systemd",
    "run/systemd",
    "usr/local/lib/systemd",
    "usr/lib/systemd",
];

/// `HibernateDelaySec` as systemd-sleep reads it under `root`: the first
/// `sleep.conf` found, then every `sleep.conf.d/*.conf` in name order, a
/// drop-in in a more important directory hiding one of the same name in a
/// less important one. The last assignment wins; an empty one unsets it.
fn sleep_conf_hibernate_delay(root: &Path) -> Option<u32> {
    let dirs: Vec<PathBuf> = SLEEP_CONF_DIRS.iter().map(|dir| root.join(dir)).collect();
    let mut files: Vec<PathBuf> = dirs
        .iter()
        .map(|dir| dir.join("sleep.conf"))
        .find(|path| path.is_file())
        .into_iter()
        .collect();

    let mut dropins: std::collections::BTreeMap<std::ffi::OsString, PathBuf> =
        std::collections::BTreeMap::new();
    // Least important first, so a more important directory replaces the entry.
    for dir in dirs.iter().rev() {
        let Ok(entries) = std::fs::read_dir(dir.join("sleep.conf.d")) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            if Path::new(&name)
                .extension()
                .is_some_and(|ext| ext == "conf")
            {
                dropins.insert(name, entry.path());
            }
        }
    }
    files.extend(dropins.into_values());

    let mut delay = None;
    for file in files {
        if let Ok(text) = std::fs::read_to_string(&file) {
            if let Some(assigned) = hibernate_delay_in(&text) {
                delay = assigned;
            }
        }
    }
    delay
}

/// The last `HibernateDelaySec=` in the `[Sleep]` section of `text`:
/// `Some(None)` when it is assigned empty (or a value that is not a time
/// span), `None` when the file does not assign it.
fn hibernate_delay_in(text: &str) -> Option<Option<u32>> {
    let mut in_sleep = false;
    let mut found = None;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_sleep = line == "[Sleep]";
            continue;
        }
        if !in_sleep || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            if key.trim() == "HibernateDelaySec" {
                found = Some(parse_timespan(value.trim()));
            }
        }
    }
    found
}

/// A systemd time span (`7200`, `2h`, `1h 30min`, `90m`) in whole seconds.
/// `None` for an empty, malformed or infinite one.
fn parse_timespan(text: &str) -> Option<u32> {
    let mut total = 0.0_f64;
    let mut rest = text.trim();
    if rest.is_empty() {
        return None;
    }
    while !rest.is_empty() {
        let number_end = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(rest.len());
        let number: f64 = rest[..number_end].parse().ok()?;
        rest = rest[number_end..].trim_start();
        let unit_end = rest
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(rest.len());
        let scale = match &rest[..unit_end] {
            "" | "s" | "sec" | "second" | "seconds" => 1.0,
            "us" | "usec" => 1e-6,
            "ms" | "msec" => 1e-3,
            "m" | "min" | "minute" | "minutes" => 60.0,
            "h" | "hr" | "hour" | "hours" => 3600.0,
            "d" | "day" | "days" => 86400.0,
            "w" | "week" | "weeks" => 604_800.0,
            _ => return None,
        };
        total += number * scale;
        rest = rest[unit_end..].trim_start();
    }
    let secs = total.round();
    (secs >= 1.0 && secs <= f64::from(u32::MAX)).then_some(secs as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_spans_read_as_systemd_reads_them() {
        assert_eq!(parse_timespan("7200"), Some(7200));
        assert_eq!(parse_timespan("2h"), Some(7200));
        assert_eq!(parse_timespan("1h 30min"), Some(5400));
        assert_eq!(parse_timespan("1h30m"), Some(5400));
        assert_eq!(parse_timespan("45 min"), Some(2700));
        assert_eq!(parse_timespan("1d"), Some(86400));
        assert_eq!(parse_timespan(""), None);
        assert_eq!(parse_timespan("infinity"), None);
        assert_eq!(parse_timespan("2 fortnights"), None);
    }

    #[test]
    fn only_the_sleep_section_counts_and_the_last_assignment_wins() {
        let text = "[Other]\nHibernateDelaySec=1h\n[Sleep]\n#HibernateDelaySec=3h\n\
                    HibernateDelaySec=2h\nHibernateDelaySec = 30min\n";
        assert_eq!(hibernate_delay_in(text), Some(Some(1800)));
        assert_eq!(
            hibernate_delay_in("[Sleep]\nHibernateDelaySec=\n"),
            Some(None)
        );
        assert_eq!(hibernate_delay_in("[Sleep]\nAllowHibernation=yes\n"), None);
    }

    #[test]
    fn drop_ins_override_the_main_file_in_name_order() {
        let root = tempfile::tempdir().expect("temp dir");
        let write = |path: &str, text: &str| {
            let path = root.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        assert_eq!(sleep_conf_hibernate_delay(root.path()), None);

        write(
            "usr/lib/systemd/sleep.conf",
            "[Sleep]\nHibernateDelaySec=4h\n",
        );
        assert_eq!(sleep_conf_hibernate_delay(root.path()), Some(14400));

        // /etc's main file is read instead of /usr/lib's, not after it.
        write("etc/systemd/sleep.conf", "[Sleep]\n");
        assert_eq!(sleep_conf_hibernate_delay(root.path()), None);

        write(
            "usr/lib/systemd/sleep.conf.d/10-vendor.conf",
            "[Sleep]\nHibernateDelaySec=3h\n",
        );
        write(
            "etc/systemd/sleep.conf.d/50-otto.conf",
            "[Sleep]\nHibernateDelaySec=7200s\n",
        );
        assert_eq!(sleep_conf_hibernate_delay(root.path()), Some(7200));

        // A later name wins, wherever it lives.
        write(
            "run/systemd/sleep.conf.d/90-late.conf",
            "[Sleep]\nHibernateDelaySec=10min\n",
        );
        assert_eq!(sleep_conf_hibernate_delay(root.path()), Some(600));

        // The same name in a more important directory hides the other one.
        write(
            "usr/lib/systemd/sleep.conf.d/95-mask.conf",
            "[Sleep]\nHibernateDelaySec=1h\n",
        );
        write("etc/systemd/sleep.conf.d/95-mask.conf", "[Sleep]\n");
        assert_eq!(sleep_conf_hibernate_delay(root.path()), Some(600));
    }

    #[test]
    fn checked_tokens_are_the_config_tokens() {
        #[derive(serde::Deserialize)]
        struct Wrap {
            sleep: SleepAction,
        }
        for (sleep, token) in CHECKED_SLEEPS {
            let parsed: Wrap = toml::from_str(&format!("sleep = \"{token}\"")).unwrap();
            assert_eq!(parsed.sleep, sleep);
        }
    }

    #[test]
    fn config_sleeps_map_to_their_logind_calls() {
        assert_eq!(
            PowerAction::from(SleepAction::Suspend),
            PowerAction::Suspend
        );
        assert_eq!(
            PowerAction::from(SleepAction::SuspendThenHibernate),
            PowerAction::SuspendThenHibernate
        );
        assert_eq!(
            PowerAction::from(SleepAction::Hibernate),
            PowerAction::Hibernate
        );
    }
}
