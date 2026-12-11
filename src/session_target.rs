//! The systemd user session: `otto-session.target`.
//!
//! User units that belong to a graphical session (the Mixer's routing
//! service, the agent service, portals) are `WantedBy=` and `PartOf=`
//! `graphical-session.target`. That target refuses a manual start
//! (`RefuseManualStart=yes`) and stops when nothing needs it, so a desktop
//! starts it the way systemd.special(7) describes: through a target of its
//! own that `BindsTo=` it. Otto's is `otto-session.target`, shipped in
//! `resources/otto-session.target`.
//!
//! Only the backend that is the session starts it, once XWayland's display
//! is known: the manager's environment gets `DISPLAY` first, so the units it
//! starts can reach X11 as well as Wayland. A nested Otto never starts it, or
//! a dev run would start the services of the desktop it runs inside, nor
//! does the greeter host (`--login`), which is not a user session. The
//! target stops when Otto exits cleanly, and the session's units with it.
//!
//! Both calls go to the user manager on a helper thread, over D-Bus: the
//! compositor thread runs inside the tokio runtime, where a blocking zbus
//! call cannot be made, and it must never wait on the manager.

// Rust guideline compliant 2026-02-21

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use otto_kit::dbus::systemd1::Systemd1ManagerProxyBlocking;
use tracing::{info, warn};

/// The target Otto starts for its session.
pub const TARGET: &str = "otto-session.target";

/// How long a clean exit waits for the manager to queue the stop job.
///
/// Queuing is quick, so this only bounds a manager that does not answer.
/// Too short and an exit on a loaded machine leaves the session's units
/// running; too long and a hung manager delays the exit by this much.
const STOP_TIMEOUT: Duration = Duration::from_secs(2);

/// Whether this process asked for [`TARGET`], so that exit stops only what
/// it started.
static STARTED: AtomicBool = AtomicBool::new(false);

/// Hands `DISPLAY` to the user manager, then starts [`TARGET`].
///
/// `x_display` is XWayland's display number, `None` without XWayland.
/// `WAYLAND_DISPLAY` and the rest of the session's environment are exported
/// by `Otto::init` before this runs. Returns at once: the work happens on a
/// helper thread, and a failure is logged.
pub fn start(x_display: Option<u32>) {
    STARTED.store(true, Ordering::SeqCst);
    let x_display = x_display.map(|n| format!(":{n}"));
    let spawned = std::thread::Builder::new()
        .name("session-target".into())
        .spawn(move || {
            if let Err(err) = start_blocking(x_display.as_deref()) {
                warn!(target_unit = TARGET, %err, "Failed to start the session target");
            }
        });
    if let Err(err) = spawned {
        warn!(%err, "Failed to spawn the session target thread");
    }
}

fn start_blocking(x_display: Option<&str>) -> zbus::Result<()> {
    let bus = zbus::blocking::Connection::session()?;
    let systemd = Systemd1ManagerProxyBlocking::new(&bus)?;
    if let Some(display) = x_display {
        systemd.set_environment(&[&format!("DISPLAY={display}")])?;
        // A dbus-daemon that is not systemd's own activates services from
        // its own environment.
        let dbus = zbus::blocking::fdo::DBusProxy::new(&bus)?;
        if let Err(err) = dbus.update_activation_environment(HashMap::from([("DISPLAY", display)]))
        {
            warn!(%err, "Failed to export DISPLAY to the D-Bus activation environment");
        }
    }
    systemd.start_unit(TARGET, "replace")?;
    info!(
        target_unit = TARGET,
        x_display, "Started the session target"
    );
    Ok(())
}

/// Stops [`TARGET`] if [`start`] asked for it.
///
/// Waits at most [`STOP_TIMEOUT`] for the manager to queue the job; the
/// units then stop on their own, after Otto has gone.
pub fn stop() {
    if !STARTED.swap(false, Ordering::SeqCst) {
        return;
    }
    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("session-target".into())
        .spawn(move || {
            let result = zbus::blocking::Connection::session().and_then(|bus| {
                Systemd1ManagerProxyBlocking::new(&bus)?.stop_unit(TARGET, "replace")
            });
            let _ = tx.send(result);
        });
    if let Err(err) = spawned {
        warn!(%err, "Failed to spawn the session target thread");
        return;
    }
    match rx.recv_timeout(STOP_TIMEOUT) {
        Ok(Ok(_job)) => info!(target_unit = TARGET, "Stopped the session target"),
        Ok(Err(err)) => warn!(target_unit = TARGET, %err, "Failed to stop the session target"),
        Err(_) => warn!(
            target_unit = TARGET,
            "The user manager did not answer the stop"
        ),
    }
}
