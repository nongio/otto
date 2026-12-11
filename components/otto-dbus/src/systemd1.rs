//! `org.freedesktop.systemd1.Manager`: the systemd user manager.
//!
//! Served by `systemd --user` on the session bus. The compositor uses it to
//! hand its environment to the units the session starts and to start and
//! stop `otto-session.target`, as `systemctl --user` would.

// Rust guideline compliant 2026-02-21

/// The well-known bus name.
pub const SERVICE: &str = "org.freedesktop.systemd1";
/// The object path.
pub const PATH: &str = "/org/freedesktop/systemd1";

/// `org.freedesktop.systemd1.Manager`: units and the manager's environment.
#[zbus::proxy(
    interface = "org.freedesktop.systemd1.Manager",
    default_service = "org.freedesktop.systemd1",
    default_path = "/org/freedesktop/systemd1"
)]
pub trait Systemd1Manager {
    /// Queues a start job for the unit `name`, returning the job's path.
    ///
    /// `mode` is a job mode as `systemctl --job-mode` takes it (`replace`,
    /// `fail`, …). The call returns once the job is queued, not when it is
    /// done.
    fn start_unit(&self, name: &str, mode: &str) -> zbus::Result<zbus::zvariant::OwnedObjectPath>;

    /// Queues a stop job for the unit `name`, returning the job's path.
    fn stop_unit(&self, name: &str, mode: &str) -> zbus::Result<zbus::zvariant::OwnedObjectPath>;

    /// Sets `KEY=value` assignments in the manager's environment, which
    /// every unit started afterwards inherits.
    fn set_environment(&self, assignments: &[&str]) -> zbus::Result<()>;
}
