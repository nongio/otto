//! `org.freedesktop.RealtimeKit1`: scheduling priority for unprivileged
//! processes.
//!
//! Served by rtkit-daemon on the system bus, the broker PipeWire and the
//! desktop shells use when they lack `CAP_SYS_NICE`. It makes one thread
//! of the calling process realtime or raises its nice level, within the
//! limits its properties report.

// Rust guideline compliant 2026-02-21

/// `org.freedesktop.RealtimeKit1`: the daemon.
#[zbus::proxy(
    interface = "org.freedesktop.RealtimeKit1",
    default_service = "org.freedesktop.RealtimeKit1",
    default_path = "/org/freedesktop/RealtimeKit1"
)]
pub trait RealtimeKit1 {
    /// Gives `thread`, a kernel thread id of the caller's process, realtime
    /// priority `priority`, no higher than [`max_realtime_priority`].
    ///
    /// Refused unless the process's hard `RLIMIT_RTTIME` is at most
    /// [`rttime_usec_max`].
    ///
    /// [`max_realtime_priority`]: RealtimeKit1Proxy::max_realtime_priority
    /// [`rttime_usec_max`]: RealtimeKit1Proxy::rttime_usec_max
    fn make_thread_realtime(&self, thread: u64, priority: u32) -> zbus::Result<()>;

    /// Gives `thread`, a kernel thread id of the caller's process, the
    /// nice level `priority`, no lower than [`min_nice_level`].
    ///
    /// [`min_nice_level`]: RealtimeKit1Proxy::min_nice_level
    fn make_thread_high_priority(&self, thread: u64, priority: i32) -> zbus::Result<()>;

    /// The highest realtime priority the daemon grants.
    #[zbus(property, name = "MaxRealtimePriority")]
    fn max_realtime_priority(&self) -> zbus::Result<i32>;

    /// The largest hard `RLIMIT_RTTIME`, in microseconds, of a process the
    /// daemon makes realtime.
    #[zbus(property, name = "RTTimeUSecMax")]
    fn rttime_usec_max(&self) -> zbus::Result<i64>;

    /// The lowest (strongest) nice level the daemon grants.
    #[zbus(property, name = "MinNiceLevel")]
    fn min_nice_level(&self) -> zbus::Result<i32>;
}
