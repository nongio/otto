//! Sleeping and powering off on the compositor's behalf.
//!
//! The lid and the power button reach logind through `otto_kit::power`, the
//! same calls the sleep buttons make, so `[power_management] sleep` means one
//! thing everywhere. logind answers a sleep only once the machine is on its
//! way down, so every call here runs on a thread of its own and the event
//! loop never waits on the system bus.

// Rust guideline compliant 2026-02-21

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
    sleep_as(Config::with(|c| c.power_management.sleep));
}

/// Sleep `preferred`'s way, falling back to a suspend where the machine
/// cannot. The idle stages name their own kind of sleep.
pub fn sleep_as(preferred: SleepAction) {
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

#[cfg(test)]
mod tests {
    use super::*;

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
