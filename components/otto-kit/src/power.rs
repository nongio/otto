//! Sleep, hibernate, restart, shut down and lock, asked of logind.
//!
//! The login screen, the lock screen and the bar's Otto menu all offer these,
//! and the compositor sleeps through here when the lid closes or the power
//! button is pressed: one set of actions, one call to logind, one reading of
//! which kind of sleep the person prefers.
//!
//! The actions go to logind over the system bus rather than through
//! `systemctl`: logind is what `systemctl` would have asked anyway, and it says
//! why it refused in a D-Bus error instead of on a stderr nobody reads.
//! Whether the caller may act is polkit's call; the requests are interactive,
//! so polkit can ask for a password where its policy says to.
//!
//! Every function here blocks on the bus. Call them off the thread that draws.

// Rust guideline compliant 2026-02-21

use std::sync::{Arc, OnceLock};

use crate::dbus::login1::Login1ManagerProxyBlocking;

/// Something the machine can be asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PowerAction {
    /// Suspend to RAM.
    Suspend,
    /// Suspend to RAM, then hibernate after logind's `HibernateDelaySec`, or
    /// sooner when the battery runs low.
    SuspendThenHibernate,
    /// Write memory to disk and power off.
    Hibernate,
    Restart,
    Shutdown,
}

impl PowerAction {
    /// Every action.
    pub const ALL: [Self; 5] = [
        Self::Suspend,
        Self::SuspendThenHibernate,
        Self::Hibernate,
        Self::Restart,
        Self::Shutdown,
    ];

    /// The action's name in catalogue keys, menu action ids and logs:
    /// `suspend`, `suspend-then-hibernate`, `hibernate`, `restart`,
    /// `shutdown`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Suspend => "suspend",
            Self::SuspendThenHibernate => "suspend-then-hibernate",
            Self::Hibernate => "hibernate",
            Self::Restart => "restart",
            Self::Shutdown => "shutdown",
        }
    }

    /// The action [`PowerAction::name`] gives `name`, if any.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|action| action.name() == name)
    }

    /// The Solar glyph that stands for the action. Suspending then
    /// hibernating looks like a suspend: that is what it is until the delay
    /// runs out.
    pub fn glyph(self) -> &'static str {
        match self {
            Self::Suspend | Self::SuspendThenHibernate => "otto-suspend-symbolic",
            Self::Hibernate => "otto-hibernate-symbolic",
            Self::Restart => "otto-restart-symbolic",
            Self::Shutdown => "otto-shutdown-symbolic",
        }
    }
}

/// Which way of sleeping a sleep button takes, and which one holding Cmd
/// takes instead.
///
/// The preferred one is `[power_management] sleep` in Otto's config:
/// `"suspend"`, `"suspend_then_hibernate"` (the default) or `"hibernate"`.
/// Holding Cmd hibernates at once, or, when hibernating is the preferred
/// sleep, suspends. A preference the machine cannot honour is a suspend, and
/// where it cannot hibernate at all there is no alternative.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sleep {
    /// What a sleep button does.
    pub preferred: PowerAction,
    /// What it does while Cmd is held, if there is another way to sleep.
    pub alternative: Option<PowerAction>,
}

impl Sleep {
    /// Read the preference and ask logind which ways of sleeping are possible.
    ///
    /// Blocks on the system bus the first time a process asks; the answer is
    /// kept after that, since swap and a resume device do not come and go
    /// while a session runs.
    pub fn current() -> Self {
        Self::resolve(preferred_sleep(), abilities())
    }

    /// What sleeping is before [`Sleep::current`] has answered: a suspend,
    /// with nothing to swap to.
    pub const SUSPEND: Self = Self {
        preferred: PowerAction::Suspend,
        alternative: None,
    };

    /// [`Sleep::current`] on a thread of its own, for a client that must not
    /// wait on the bus before it draws (a lock screen going up as the machine
    /// suspends). The cell is filled once logind has answered, and the event
    /// loop is woken to redraw; until then, use [`Sleep::SUSPEND`].
    pub fn current_in_background() -> Arc<OnceLock<Self>> {
        let cell = Arc::new(OnceLock::new());
        let fill = Arc::clone(&cell);
        let spawned = std::thread::Builder::new()
            .name("sleep-lookup".to_string())
            .spawn(move || {
                let _ = fill.set(Self::current());
                crate::AppContext::request_wakeup();
            });
        if let Err(err) = spawned {
            tracing::warn!(%err, "could not start the sleep lookup; suspending only");
        }
        cell
    }

    /// The action for the button as drawn now: the alternative while Cmd is
    /// held, the preferred one otherwise.
    pub fn action(self, cmd_held: bool) -> PowerAction {
        match (cmd_held, self.alternative) {
            (true, Some(alternative)) => alternative,
            _ => self.preferred,
        }
    }

    /// The buttons' sleep for `preferred` on a machine that can do what
    /// `abilities` says. Someone is at the buttons, so a polkit challenge
    /// counts as possible: they can answer it.
    fn resolve(preferred: PowerAction, abilities: Abilities) -> Self {
        let can_hibernate = abilities.hibernate.allows(Caller::Attended);
        let preferred = match preferred {
            PowerAction::Hibernate if can_hibernate => PowerAction::Hibernate,
            PowerAction::SuspendThenHibernate
                if abilities.suspend_then_hibernate.allows(Caller::Attended) =>
            {
                PowerAction::SuspendThenHibernate
            }
            _ => PowerAction::Suspend,
        };
        let alternative = match preferred {
            PowerAction::Hibernate => Some(PowerAction::Suspend),
            _ => can_hibernate.then_some(PowerAction::Hibernate),
        };
        Self {
            preferred,
            alternative,
        }
    }
}

/// Whether logind would let someone at the keyboard sleep as `sleep` says.
///
/// A suspend always can; a hibernate or a suspend-then-hibernate can when
/// logind answers `"yes"` or `"challenge"` (polkit would ask for a password).
/// Anything that is not a sleep cannot.
///
/// Blocks on the system bus the first time a process asks; the answer is
/// kept after that.
pub fn can_sleep(sleep: PowerAction) -> bool {
    let abilities = abilities();
    match sleep {
        PowerAction::Suspend => true,
        PowerAction::SuspendThenHibernate => {
            abilities.suspend_then_hibernate.allows(Caller::Attended)
        }
        PowerAction::Hibernate => abilities.hibernate.allows(Caller::Attended),
        PowerAction::Restart | PowerAction::Shutdown => false,
    }
}

/// Sleep the preferred way with nobody at the keyboard to answer polkit:
/// the compositor's lid close and power button.
///
/// `preferred` is `[power_management] sleep` as the caller has it; anything
/// that is not a sleep counts as a suspend. A hibernate or a
/// suspend-then-hibernate that logind does not answer `"yes"` to falls back
/// to a plain suspend, with a log line: an unanswered polkit challenge would
/// leave the machine awake in a bag. Returns the sleep logind accepted.
///
/// Blocks on the system bus, and logind answers only once the machine is on
/// its way down, so this belongs on a thread of its own.
///
/// # Errors
///
/// [`PowerError::Denied`] when polkit refuses, [`PowerError::Failed`] when
/// logind cannot be reached or fails.
pub fn sleep_unattended(preferred: PowerAction) -> Result<PowerAction, PowerError> {
    let action = unattended_sleep(preferred, abilities());
    ask(action, Caller::Unattended).map(|()| action)
}

/// The sleep [`sleep_unattended`] takes for `preferred`.
fn unattended_sleep(preferred: PowerAction, abilities: Abilities) -> PowerAction {
    let can = match preferred {
        PowerAction::Hibernate => abilities.hibernate,
        PowerAction::SuspendThenHibernate => abilities.suspend_then_hibernate,
        _ => return PowerAction::Suspend,
    };
    if can.allows(Caller::Unattended) {
        preferred
    } else {
        tracing::info!(
            preferred = preferred.name(),
            logind = ?can,
            "preferred sleep not possible unattended, suspending instead"
        );
        PowerAction::Suspend
    }
}

/// The sleep the config asks for. The system config is read first, so the
/// person's own overrides it; a greeter, running as a user with no config of
/// its own, sees only the system's.
fn preferred_sleep() -> PowerAction {
    let mut preferred = PowerAction::SuspendThenHibernate;
    for path in otto_foundations::xdg::otto_config_paths("config.toml") {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Some(sleep) = sleep_in_config(&text) {
            preferred = sleep;
        }
    }
    preferred
}

/// `[power_management] sleep` in one config file's text, if it is set to
/// something this understands.
fn sleep_in_config(text: &str) -> Option<PowerAction> {
    let table: toml::Table = text.parse().ok()?;
    match table.get("power_management")?.get("sleep")?.as_str()? {
        "suspend" => Some(PowerAction::Suspend),
        "suspend_then_hibernate" => Some(PowerAction::SuspendThenHibernate),
        "hibernate" => Some(PowerAction::Hibernate),
        other => {
            tracing::warn!(value = other, "unknown power_management.sleep, suspending");
            None
        }
    }
}

/// Whether someone is there to answer polkit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Caller {
    /// A button someone pressed: polkit may ask them for a password.
    Attended,
    /// The lid or the power button: nobody is looking at the screen.
    Unattended,
}

/// logind's answer to one of its `Can…` questions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Can {
    /// `"yes"`: allowed outright.
    Yes,
    /// `"challenge"`: allowed once polkit has asked for a password.
    Challenge,
    /// `"no"`, `"na"` (no swap or resume device), anything else, or no answer.
    No,
}

impl Can {
    fn parse(answer: &str) -> Self {
        match answer {
            "yes" => Self::Yes,
            "challenge" => Self::Challenge,
            _ => Self::No,
        }
    }

    fn allows(self, caller: Caller) -> bool {
        match self {
            Self::Yes => true,
            Self::Challenge => caller == Caller::Attended,
            Self::No => false,
        }
    }
}

/// Which of the ways of sleeping beyond a suspend logind would allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Abilities {
    hibernate: Can,
    suspend_then_hibernate: Can,
}

/// What logind says this process may do, asked once per process: swap and a
/// resume device do not come and go while a session runs.
fn abilities() -> Abilities {
    static ABILITIES: OnceLock<Abilities> = OnceLock::new();
    *ABILITIES.get_or_init(|| {
        let manager = zbus::blocking::Connection::system()
            .and_then(|bus| Login1ManagerProxyBlocking::new(&bus).map(|m| (bus, m)));
        let (_bus, manager) = match manager {
            Ok(manager) => manager,
            Err(err) => {
                tracing::warn!(%err, "could not ask logind how the machine can sleep");
                return Abilities {
                    hibernate: Can::No,
                    suspend_then_hibernate: Can::No,
                };
            }
        };
        let can = |question: &str, answer: zbus::Result<String>| match answer {
            Ok(answer) => {
                tracing::debug!(question, %answer, "logind answered");
                Can::parse(&answer)
            }
            Err(err) => {
                tracing::warn!(question, %err, "logind did not answer");
                Can::No
            }
        };
        Abilities {
            hibernate: can("CanHibernate", manager.can_hibernate()),
            suspend_then_hibernate: can(
                "CanSuspendThenHibernate",
                manager.can_suspend_then_hibernate(),
            ),
        }
    })
}

/// Why logind did not do what was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PowerError {
    /// polkit said no.
    Denied,
    /// logind could not be reached, or failed for a reason of its own.
    Failed(String),
}

impl std::fmt::Display for PowerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Denied => f.write_str("not allowed"),
            Self::Failed(error) => f.write_str(error),
        }
    }
}

impl std::error::Error for PowerError {}

/// Ask logind for `action` and wait for its answer.
///
/// logind answers a suspend or hibernate only once the machine is on its
/// way down, and polkit can take as long as it likes, so this belongs on a
/// thread of its own.
///
/// # Errors
///
/// [`PowerError::Denied`] when polkit refuses, [`PowerError::Failed`] when
/// logind cannot be reached or fails.
pub fn request(action: PowerAction) -> Result<(), PowerError> {
    ask(action, Caller::Attended)
}

/// Ask logind for `action` with nobody there to answer polkit, and wait.
///
/// What the compositor's power button does to shut down. As with
/// [`request`], this blocks until logind answers.
///
/// # Errors
///
/// [`PowerError::Denied`] when polkit refuses or would need to ask,
/// [`PowerError::Failed`] when logind cannot be reached or fails.
pub fn request_unattended(action: PowerAction) -> Result<(), PowerError> {
    ask(action, Caller::Unattended)
}

/// Ask logind for `action`, letting polkit ask for a password only when
/// someone is there to answer.
fn ask(action: PowerAction, caller: Caller) -> Result<(), PowerError> {
    let interactive = caller == Caller::Attended;
    let failed = |err: zbus::Error| {
        tracing::warn!(?action, %err, "logind unavailable");
        PowerError::Failed(err.to_string())
    };
    let connection = zbus::blocking::Connection::system().map_err(failed)?;
    let manager = Login1ManagerProxyBlocking::new(&connection).map_err(failed)?;
    tracing::info!(?action, interactive, "asking logind");
    let result = match action {
        PowerAction::Suspend => manager.suspend(interactive),
        PowerAction::SuspendThenHibernate => manager.suspend_then_hibernate(interactive),
        PowerAction::Hibernate => manager.hibernate(interactive),
        PowerAction::Restart => manager.reboot(interactive),
        PowerAction::Shutdown => manager.power_off(interactive),
    };
    match result {
        Ok(()) => {
            tracing::info!(?action, "logind accepted");
            Ok(())
        }
        Err(zbus::Error::MethodError(name, message, _)) if is_refusal(name.as_str()) => {
            tracing::warn!(?action, %name, ?message, "logind refused");
            Err(PowerError::Denied)
        }
        Err(err) => Err(failed(err)),
    }
}

/// Lock this session.
///
/// logind passes the request on as `Lock` on the session, which Otto answers
/// by starting its locker, the same path `loginctl lock-session` takes.
///
/// # Errors
///
/// [`PowerError::Denied`] when polkit refuses, [`PowerError::Failed`] when
/// logind cannot be reached or fails.
pub fn lock_session() -> Result<(), PowerError> {
    let failed = |err: zbus::Error| {
        tracing::warn!(%err, "logind unavailable");
        PowerError::Failed(err.to_string())
    };
    let connection = zbus::blocking::Connection::system().map_err(failed)?;
    let manager = Login1ManagerProxyBlocking::new(&connection).map_err(failed)?;
    tracing::info!("asking logind to lock the session");
    match manager.lock_session("auto") {
        Ok(()) => Ok(()),
        Err(zbus::Error::MethodError(name, message, _)) if is_refusal(name.as_str()) => {
            tracing::warn!(%name, ?message, "logind refused to lock");
            Err(PowerError::Denied)
        }
        Err(err) => Err(failed(err)),
    }
}

/// The D-Bus errors polkit's refusals come back as.
fn is_refusal(name: &str) -> bool {
    matches!(
        name,
        "org.freedesktop.DBus.Error.AccessDenied"
            | "org.freedesktop.DBus.Error.InteractiveAuthorizationRequired"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_YES: Abilities = Abilities {
        hibernate: Can::Yes,
        suspend_then_hibernate: Can::Yes,
    };
    const NONE: Abilities = Abilities {
        hibernate: Can::No,
        suspend_then_hibernate: Can::No,
    };
    const CHALLENGED: Abilities = Abilities {
        hibernate: Can::Challenge,
        suspend_then_hibernate: Can::Challenge,
    };

    #[test]
    fn cmd_swaps_to_the_other_sleep() {
        let sleep = Sleep::resolve(PowerAction::Suspend, ALL_YES);
        assert_eq!(sleep.action(false), PowerAction::Suspend);
        assert_eq!(sleep.action(true), PowerAction::Hibernate);

        let sleep = Sleep::resolve(PowerAction::Hibernate, ALL_YES);
        assert_eq!(sleep.action(false), PowerAction::Hibernate);
        assert_eq!(sleep.action(true), PowerAction::Suspend);
    }

    #[test]
    fn cmd_hibernates_at_once_from_suspend_then_hibernate() {
        let sleep = Sleep::resolve(PowerAction::SuspendThenHibernate, ALL_YES);
        assert_eq!(sleep.action(false), PowerAction::SuspendThenHibernate);
        assert_eq!(sleep.action(true), PowerAction::Hibernate);
    }

    #[test]
    fn buttons_count_a_challenge_as_possible() {
        let sleep = Sleep::resolve(PowerAction::SuspendThenHibernate, CHALLENGED);
        assert_eq!(sleep.preferred, PowerAction::SuspendThenHibernate);
        assert_eq!(sleep.alternative, Some(PowerAction::Hibernate));
    }

    #[test]
    fn without_hibernate_sleep_is_always_a_suspend() {
        for preferred in [PowerAction::Hibernate, PowerAction::SuspendThenHibernate] {
            let sleep = Sleep::resolve(preferred, NONE);
            assert_eq!(sleep.action(false), PowerAction::Suspend);
            assert_eq!(sleep.action(true), PowerAction::Suspend);
            assert_eq!(sleep.alternative, None);
        }
    }

    #[test]
    fn suspend_then_hibernate_alone_can_be_missing() {
        let abilities = Abilities {
            hibernate: Can::Yes,
            suspend_then_hibernate: Can::No,
        };
        let sleep = Sleep::resolve(PowerAction::SuspendThenHibernate, abilities);
        assert_eq!(sleep.preferred, PowerAction::Suspend);
        assert_eq!(sleep.alternative, Some(PowerAction::Hibernate));
        assert_eq!(
            unattended_sleep(PowerAction::SuspendThenHibernate, abilities),
            PowerAction::Suspend
        );
    }

    #[test]
    fn unattended_sleep_takes_the_preference_when_logind_says_yes() {
        for preferred in [
            PowerAction::Suspend,
            PowerAction::SuspendThenHibernate,
            PowerAction::Hibernate,
        ] {
            assert_eq!(unattended_sleep(preferred, ALL_YES), preferred);
        }
    }

    #[test]
    fn unattended_sleep_falls_back_to_suspend() {
        for abilities in [NONE, CHALLENGED] {
            for preferred in [PowerAction::SuspendThenHibernate, PowerAction::Hibernate] {
                assert_eq!(unattended_sleep(preferred, abilities), PowerAction::Suspend);
            }
        }
        assert_eq!(
            unattended_sleep(PowerAction::Shutdown, ALL_YES),
            PowerAction::Suspend
        );
    }

    #[test]
    fn logind_answers_parse() {
        assert_eq!(Can::parse("yes"), Can::Yes);
        assert_eq!(Can::parse("challenge"), Can::Challenge);
        assert_eq!(Can::parse("na"), Can::No);
        assert_eq!(Can::parse("no"), Can::No);
    }

    #[test]
    fn names_round_trip() {
        for action in PowerAction::ALL {
            assert_eq!(PowerAction::from_name(action.name()), Some(action));
        }
        assert_eq!(PowerAction::from_name("nap"), None);
    }

    #[test]
    fn the_config_names_the_preferred_sleep() {
        let config = "[power_management]\nsleep = \"hibernate\"\n";
        assert_eq!(sleep_in_config(config), Some(PowerAction::Hibernate));
        let config = "[power_management]\nsleep = \"suspend_then_hibernate\"\n";
        assert_eq!(
            sleep_in_config(config),
            Some(PowerAction::SuspendThenHibernate)
        );
        assert_eq!(sleep_in_config("[power_management]\n"), None);
        assert_eq!(
            sleep_in_config("[power_management]\nsleep = \"nap\"\n"),
            None
        );
        assert_eq!(sleep_in_config("not toml ["), None);
    }
}
