//! The compositor thread's CPU scheduling priority.
//!
//! The compositor thread reads input, dispatches clients and renders every
//! frame. At the default priority it shares the CPU evenly with whatever
//! else is runnable, so a build on every core delays frames and the pointer.
//! As a realtime thread it runs as soon as it wakes, and the rest of the
//! machine gets the time it leaves.
//!
//! The kernel grants realtime scheduling directly to a process allowed it
//! (`CAP_SYS_NICE`, or an `RLIMIT_RTPRIO` from the `realtime` group);
//! otherwise rtkit grants it, under a CPU-time limit. If rtkit refuses, it
//! still lowers the thread's nice level. The thread carries
//! `SCHED_RESET_ON_FORK` throughout, so the threads and applications it
//! starts run at the normal priority.
//!
//! A realtime thread that runs [`RTTIME_SOFT_LIMIT`] without blocking gets
//! `SIGXCPU`, and the handler returns it to normal scheduling. A busy loop
//! in the compositor then leaves the machine usable and the session alive.

// Rust guideline compliant 2026-02-21

use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Duration;

use otto_kit::dbus::rtkit::RealtimeKit1ProxyBlocking;
use tracing::{info, warn};

/// The realtime priority of the compositor thread, from 1 to 99.
///
/// Any realtime priority runs ahead of every ordinary task, so the value
/// only orders Otto against other realtime threads. It is kept low so audio
/// comes first (PipeWire's data threads ask for 88): a late frame is a
/// stutter, a late audio period an audible gap. rtkit grants up to 20.
const REALTIME_PRIORITY: libc::c_int = 5;

/// CPU time the compositor thread may use without blocking before it is
/// returned to normal scheduling.
///
/// A frame takes a few milliseconds and the event loop blocks between
/// frames, so only a stuck thread comes near it. rtkit refuses threads of a
/// process whose hard limit is above its own maximum, 200 ms by default.
const RTTIME_SOFT_LIMIT: Duration = Duration::from_millis(150);

/// The hard `RLIMIT_RTTIME`, at which the kernel kills the process.
///
/// Out of reach in practice: the soft limit's handler ends realtime
/// scheduling, and CPU time stops counting against the limit.
const RTTIME_HARD_LIMIT: Duration = Duration::from_millis(200);

/// The compositor thread's kernel id, for the `SIGXCPU` handler, which may
/// run on any thread.
static COMPOSITOR_TID: AtomicI32 = AtomicI32::new(0);

/// Raises the calling thread's CPU scheduling priority.
///
/// Call it on the compositor thread before the event loop runs. Realtime
/// scheduling is asked of the kernel first, then of rtkit on a helper thread,
/// so a slow or missing daemon never delays startup. A thread that gets
/// neither keeps the default priority; the outcome is logged.
pub fn raise_compositor_thread() {
    // SAFETY: `gettid` has no preconditions and cannot fail.
    let tid = unsafe { libc::gettid() };
    COMPOSITOR_TID.store(tid, Ordering::Relaxed);
    if let Err(err) = limit_realtime_cpu_time() {
        warn!(%err, "compositor thread keeps default priority: no CPU-time limit");
        return;
    }

    if set_scheduler(tid, libc::SCHED_RR, REALTIME_PRIORITY) {
        info!(
            priority = REALTIME_PRIORITY,
            "compositor thread runs realtime"
        );
        return;
    }
    // An unprivileged thread may set the flag, and rtkit keeps it.
    if !set_scheduler(tid, libc::SCHED_OTHER, 0) {
        warn!(
            err = %std::io::Error::last_os_error(),
            "compositor thread keeps default priority: reset-on-fork refused"
        );
        return;
    }

    let spawned = std::thread::Builder::new()
        .name("otto-rtkit".into())
        .spawn(move || raise_through_rtkit(tid));
    if let Err(err) = spawned {
        warn!(%err, "compositor thread keeps default priority: no rtkit thread");
    }
}

/// Sets `RLIMIT_RTTIME` and the `SIGXCPU` handler that enforces the soft
/// limit.
fn limit_realtime_cpu_time() -> std::io::Result<()> {
    let limit = libc::rlimit {
        rlim_cur: RTTIME_SOFT_LIMIT.as_micros() as libc::rlim_t,
        rlim_max: RTTIME_HARD_LIMIT.as_micros() as libc::rlim_t,
    };
    // SAFETY: `limit` is a valid `rlimit` for the duration of the call.
    if unsafe { libc::setrlimit(libc::RLIMIT_RTTIME, &limit) } != 0 {
        return Err(std::io::Error::last_os_error());
    }

    // SAFETY: an all-zero `sigaction` is valid: no flags, an empty mask.
    let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
    action.sa_sigaction = on_sigxcpu as extern "C" fn(libc::c_int) as libc::sighandler_t;
    action.sa_flags = libc::SA_RESTART;
    // SAFETY: the handler only makes async-signal-safe system calls, and
    // `action` outlives the call.
    if unsafe { libc::sigaction(libc::SIGXCPU, &action, std::ptr::null_mut()) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Returns the compositor thread to normal scheduling when it exceeds the
/// soft `RLIMIT_RTTIME`.
extern "C" fn on_sigxcpu(_signal: libc::c_int) {
    const MESSAGE: &[u8] = b"otto: compositor thread ran too long without blocking; \
                             realtime scheduling ended\n";
    let tid = COMPOSITOR_TID.load(Ordering::Relaxed);
    if set_scheduler(tid, libc::SCHED_OTHER, 0) {
        // SAFETY: `write` is async-signal-safe and `MESSAGE` is static.
        unsafe { libc::write(libc::STDERR_FILENO, MESSAGE.as_ptr().cast(), MESSAGE.len()) };
    }
}

/// Sets thread `tid`'s policy, with reset-on-fork, and `priority`.
///
/// Returns whether the kernel accepted it. Async-signal-safe.
fn set_scheduler(tid: libc::pid_t, policy: libc::c_int, priority: libc::c_int) -> bool {
    let param = libc::sched_param {
        sched_priority: priority,
    };
    // SAFETY: `param` is a valid `sched_param` for the duration of the call.
    unsafe { libc::sched_setscheduler(tid, policy | libc::SCHED_RESET_ON_FORK, &param) == 0 }
}

/// Asks rtkit to make thread `tid` realtime, or failing that to give it the
/// strongest nice level it grants, and logs the outcome.
fn raise_through_rtkit(tid: libc::pid_t) {
    let thread = u64::try_from(tid).expect("kernel thread ids are positive");
    let rtkit = match zbus::blocking::Connection::system()
        .and_then(|bus| RealtimeKit1ProxyBlocking::new(&bus))
    {
        Ok(rtkit) => rtkit,
        Err(err) => {
            warn!(%err, "compositor thread keeps default priority: no rtkit");
            return;
        }
    };
    let realtime = rtkit.make_thread_realtime(thread, REALTIME_PRIORITY as u32);
    match realtime {
        Ok(()) => {
            info!(
                priority = REALTIME_PRIORITY,
                "compositor thread runs realtime, through rtkit"
            );
            return;
        }
        Err(err) => warn!(%err, "rtkit refused realtime scheduling"),
    }
    let nice = rtkit
        .min_nice_level()
        .and_then(|nice| rtkit.make_thread_high_priority(thread, nice).map(|()| nice));
    match nice {
        Ok(nice) => info!(nice, "compositor thread priority raised by rtkit"),
        Err(err) => warn!(%err, "compositor thread keeps default priority"),
    }
}
