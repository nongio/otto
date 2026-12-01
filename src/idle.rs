//! The idle clock and its stages: lock, screen off, suspend, hibernate.
//!
//! The session is idle from the last input event. Each stage has a timeout per
//! power source (`[power_management.ac]`, `[power_management.battery]`) and
//! fires once per idle stretch; input starts a new stretch. One calloop timer
//! sleeps until the next stage that has not fired, so between stages nothing
//! runs. See `specs/lid-power.md#idle`.

use std::time::{Duration, Instant};

use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay::reexports::calloop::RegistrationToken;
use tracing::{debug, info, warn};

pub use crate::config::PowerSource;
use crate::config::{Config, IdleTimeouts};
use crate::state::{Backend, Otto};

/// How long a stage that could not fire yet waits before it tries again: a
/// suspend held off by a remote client watching the session.
const RETRY: Duration = Duration::from_secs(60);

/// How often input is passed on to `ext-idle-notify-v1`. Each pass re-arms a
/// timer per notification, and a 1 kHz mouse would do that a thousand times a
/// second; a notification fires at most this much early, and the first input
/// after an idle stretch always goes through at once.
const NOTIFY_INTERVAL: Duration = Duration::from_millis(100);

/// One idle stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Lock,
    ScreenOff,
    Suspend,
    Hibernate,
}

impl Stage {
    /// Every stage, in the order a tie between two equal timeouts is broken.
    pub const ALL: [Stage; 4] = [
        Stage::Lock,
        Stage::ScreenOff,
        Stage::Suspend,
        Stage::Hibernate,
    ];

    fn bit(self) -> u8 {
        1 << self as u8
    }

    /// This stage's timeout in `timeouts`, `None` when it never fires.
    fn timeout(self, timeouts: &IdleTimeouts) -> Option<Duration> {
        let secs = match self {
            Stage::Lock => timeouts.lock,
            Stage::ScreenOff => timeouts.screen_off,
            Stage::Suspend => timeouts.suspend,
            Stage::Hibernate => timeouts.hibernate,
        };
        (secs > 0).then(|| Duration::from_secs(secs))
    }
}

/// The stages that have fired in the current idle stretch.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fired(u8);

impl Fired {
    pub fn contains(self, stage: Stage) -> bool {
        self.0 & stage.bit() != 0
    }

    pub fn insert(&mut self, stage: Stage) {
        self.0 |= stage.bit();
    }
}

/// The next stage to fire after `idle_for` without input, and how long until
/// it is due (zero when it already is). `None` when every stage has fired or
/// never fires.
pub fn next_stage(
    timeouts: &IdleTimeouts,
    idle_for: Duration,
    fired: Fired,
) -> Option<(Stage, Duration)> {
    Stage::ALL
        .iter()
        .enumerate()
        .filter(|(_, stage)| !fired.contains(**stage))
        .filter_map(|(order, stage)| Some((stage.timeout(timeouts)?, order, *stage)))
        .min_by_key(|(timeout, order, _)| (*timeout, *order))
        .map(|(timeout, _, stage)| (stage, timeout.saturating_sub(idle_for)))
}

/// What happened when a stage was due.
enum Outcome {
    /// It acted, or had nothing to do: done for this stretch.
    Done,
    /// It cannot act now; try again in [`RETRY`].
    Retry,
}

/// The idle clock's state, kept on [`Otto`].
#[derive(Debug)]
pub struct Idle {
    /// When the user last did anything. Every stage measures from here.
    pub last_activity: Instant,
    /// Which timeout table applies.
    pub source: PowerSource,
    fired: Fired,
    /// The timer's event source. Re-arming drops it and inserts a new one:
    /// a calloop timer keeps the deadline it was given.
    timer: Option<RegistrationToken>,
    /// Whether any stage has a timeout, so input knows whether to arm a timer
    /// that ran out of stages.
    configured: bool,
    /// Whether the displays are powered off by the `screen_off` stage.
    screens_off: bool,
    /// Whether the deprecated `lock.auto_lock_timeout` was reported.
    legacy_reported: bool,
    /// When input was last passed on to `ext-idle-notify-v1`.
    notified_at: Option<Instant>,
    /// Otto's session is not the active one (another VT, another user's
    /// session): no input reaches it, so the clock is stopped rather than
    /// sleeping a machine someone is using elsewhere.
    paused: bool,
}

impl Default for Idle {
    fn default() -> Self {
        Self {
            last_activity: Instant::now(),
            source: PowerSource::default(),
            fired: Fired::default(),
            timer: None,
            configured: false,
            screens_off: false,
            legacy_reported: false,
            notified_at: None,
            paused: false,
        }
    }
}

impl Idle {
    /// Whether the `screen_off` stage has the displays off.
    pub fn screens_off(&self) -> bool {
        self.screens_off
    }
}

impl<BackendData: Backend + 'static> Otto<BackendData> {
    /// Note that the user did something: a new idle stretch starts. Every
    /// input path has to call this — a session that only ever sees mouse
    /// motion is not idle.
    ///
    /// Returns whether this input powered a display back on. The caller then
    /// drops the event: the key or click that wakes the screens is not meant
    /// for whatever is under it. Where nothing went dark (a nested backend)
    /// nothing is dropped.
    pub fn note_input_activity(&mut self) -> bool {
        let had_fired = self.idle.fired != Fired::default();
        let now = Instant::now();
        self.idle.last_activity = now;
        self.idle.fired = Fired::default();
        // Once a stage has fired the timer is asleep until a later one, or has
        // dropped itself after the last; either way the new stretch's first
        // stage may come sooner. Before that, the running timer already
        // measures from the last input when it wakes, so the common case —
        // input while nothing has fired — costs nothing.
        if self.idle.configured && (had_fired || self.idle.timer.is_none()) {
            self.arm_idle_timer();
        }
        // Clients watching for idleness (`ext-idle-notify-v1`: swayidle,
        // hypridle) are told the user is back. An inhibitor shown or hidden
        // since is picked up here too: what is on screen changes with input.
        if self
            .idle
            .notified_at
            .is_none_or(|at| now.duration_since(at) >= NOTIFY_INTERVAL)
        {
            self.idle.notified_at = Some(now);
            self.sync_idle_notifier_inhibited();
            let seat = self.seat.clone();
            self.idle_notifier_state.notify_activity(&seat);
        }
        self.idle.screens_off && self.set_screens_powered(true)
    }

    /// Otto's session went to the background (a VT switch, another user's
    /// session): stop the clock.
    pub fn idle_session_paused(&mut self) {
        self.idle.paused = true;
        if let Some(token) = self.idle.timer.take() {
            self.handle.remove(token);
        }
    }

    /// Otto's session is the active one again: a new stretch, as after any
    /// other input.
    pub fn idle_session_activated(&mut self) {
        self.idle.paused = false;
        self.rearm_idle();
    }

    /// Tell `ext-idle-notify-v1` whether an inhibitor holds idleness off, by
    /// the same rule the idle stages follow ([`Otto::idle_inhibited`]).
    /// Called when an inhibitor comes or goes, on input, and when a stage
    /// falls due.
    pub fn sync_idle_notifier_inhibited(&mut self) {
        let inhibited = !self.idle_inhibitors.is_empty() && self.idle_inhibited();
        self.idle_notifier_state.set_is_inhibited(inhibited);
    }

    /// The timeouts in force: the current power source's, without the stages
    /// that have no meaning in login mode, where the greeter is the screen and
    /// logind's own idle policy decides about sleep.
    fn idle_timeouts(&mut self) -> IdleTimeouts {
        let source = self.idle.source;
        let (mut timeouts, legacy) = Config::with(|c| {
            (
                c.power_management.idle_timeouts(source, &c.lock),
                c.power_management.legacy_lock_timeout(&c.lock),
            )
        });
        if legacy.is_some() && !self.idle.legacy_reported {
            self.idle.legacy_reported = true;
            warn!(
                "lock.auto_lock_timeout is deprecated: set `lock` under \
                 [power_management.ac] and [power_management.battery] instead"
            );
        }
        if crate::login::is_login_mode() {
            timeouts.lock = 0;
            timeouts.suspend = 0;
            timeouts.hibernate = 0;
        }
        timeouts
    }

    /// Arm the idle stages against the current configuration, from the start
    /// of the current stretch. Called at startup; see [`Otto::rearm_idle`] for
    /// a changed configuration and [`Otto::set_power_source`] for a changed
    /// power source.
    pub fn arm_idle_timer(&mut self) {
        if let Some(token) = self.idle.timer.take() {
            self.handle.remove(token);
        }
        if self.idle.paused {
            return;
        }
        let timeouts = self.idle_timeouts();
        self.idle.configured = Stage::ALL.iter().any(|s| s.timeout(&timeouts).is_some());
        let Some((_, due_in)) = next_stage(
            &timeouts,
            self.idle.last_activity.elapsed(),
            self.idle.fired,
        ) else {
            return;
        };
        match self
            .handle
            .insert_source(Timer::from_duration(due_in), |_, _, data| data.idle_tick())
        {
            Ok(token) => {
                debug!(?timeouts, source = ?self.idle.source, "idle stages armed");
                self.idle.timer = Some(token);
            }
            Err(_) => warn!("failed to schedule the idle timer; idle stages are off"),
        }
    }

    /// Re-arm the idle stages after their timeouts changed. The clock
    /// restarts: a timeout the user just shortened runs from the change
    /// rather than expiring on the spot.
    pub fn rearm_idle(&mut self) {
        self.idle.last_activity = Instant::now();
        self.idle.fired = Fired::default();
        self.arm_idle_timer();
    }

    /// Follow a change of power source. The clock keeps running: a stage
    /// whose new timeout has already passed fires now, unless it already
    /// fired in this stretch.
    pub fn set_power_source(&mut self, source: PowerSource) {
        if self.idle.source == source {
            return;
        }
        info!(?source, "power source changed");
        self.idle.source = source;
        self.arm_idle_timer();
    }

    /// Follow UPower's `OnBattery` for the rest of the session, switching
    /// the idle timeouts with it. Without UPower the source stays AC.
    pub fn watch_power_source(handle: &smithay::reexports::calloop::LoopHandle<'static, Self>) {
        use smithay::reexports::calloop::channel::{channel, Event as ChannelEvent};

        let (tx, rx) = channel::<PowerSource>();
        if handle
            .insert_source(rx, |event, _, state| {
                if let ChannelEvent::Msg(source) = event {
                    state.set_power_source(source);
                }
            })
            .is_err()
        {
            warn!("could not follow the power source; idle timeouts stay on AC");
            return;
        }
        let spawned = std::thread::Builder::new()
            .name("upower".into())
            .spawn(move || {
                if let Err(err) = listen_for_power_source(&tx) {
                    info!(%err, "not following UPower; idle timeouts stay on AC");
                }
            });
        if let Err(err) = spawned {
            warn!(%err, "could not start the power source listener");
        }
    }

    /// The machine woke from sleep: start a new stretch with the displays on,
    /// so it does not lock, blank or sleep again the moment it wakes.
    pub fn idle_resumed(&mut self) {
        if self.idle.screens_off {
            self.set_screens_powered(true);
        }
        self.rearm_idle();
    }

    /// The timer is due: fire whatever stages are, and sleep until the next.
    fn idle_tick(&mut self) -> TimeoutAction {
        self.sync_idle_notifier_inhibited();
        // A client asking not to be considered idle (a video playing) holds
        // every stage off and restarts the clock, so the countdown runs from
        // when it stops, not from the last time the user touched anything.
        if self.idle_inhibited() {
            debug!("idle stages held off by an idle inhibitor");
            self.idle.last_activity = Instant::now();
            self.idle.fired = Fired::default();
        }
        let timeouts = self.idle_timeouts();
        loop {
            let idle_for = self.idle.last_activity.elapsed();
            match next_stage(&timeouts, idle_for, self.idle.fired) {
                None => {
                    self.idle.timer = None;
                    return TimeoutAction::Drop;
                }
                Some((_, due_in)) if !due_in.is_zero() => {
                    return TimeoutAction::ToDuration(due_in);
                }
                Some((stage, _)) => match self.fire_idle_stage(stage, idle_for) {
                    Outcome::Done => self.idle.fired.insert(stage),
                    Outcome::Retry => return TimeoutAction::ToDuration(RETRY),
                },
            }
        }
    }

    fn fire_idle_stage(&mut self, stage: Stage, idle_for: Duration) -> Outcome {
        let idle_secs = idle_for.as_secs();
        match stage {
            Stage::Lock => {
                if !self.is_session_locked() {
                    info!(idle_secs, "locking idle session");
                    // Same path as the `lock` action.
                    self.lock_session();
                }
            }
            Stage::ScreenOff => {
                // Screen sharing and screenshots draw from the displays'
                // frames: a dark display would freeze a share someone is
                // watching, or leave a screenshot waiting.
                if self.remote_session_active() || !self.pending_screencopy_frames.is_empty() {
                    info!("screen off held off: the screen is being captured");
                    return Outcome::Retry;
                }
                info!(idle_secs, "turning idle screens off");
                self.set_screens_powered(false);
            }
            Stage::Suspend | Stage::Hibernate => {
                if self.remote_session_active() {
                    info!(?stage, "idle sleep held off: a remote client is watching");
                    return Outcome::Retry;
                }
                let kind = if stage == Stage::Suspend {
                    crate::config::SleepAction::Suspend
                } else {
                    crate::config::SleepAction::Hibernate
                };
                info!(idle_secs, ?kind, "idle session going to sleep");
                system_sleep(kind);
            }
        }
        Outcome::Done
    }

    /// The idle `screen_off` stage: power every display off, or back on.
    /// Outputs, workspaces and clients are left as they are; only scanout
    /// stops. A display a client turned off
    /// (`wlr-output-power-management-v1`) stays off either way.
    ///
    /// Returns whether any display changed.
    pub fn set_screens_powered(&mut self, on: bool) -> bool {
        if self.idle.screens_off != on {
            return false;
        }
        self.idle.screens_off = !on;
        if on {
            info!("screens back on");
        }
        let outputs: Vec<_> = self.workspaces.outputs().cloned().collect();
        let mut changed = false;
        for output in &outputs {
            changed |= self.apply_output_power(output);
        }
        changed
    }

    /// Whether `output` should be lit: neither the idle `screen_off` stage
    /// nor a client holds it off.
    pub fn output_lit(&self, output: &smithay::output::Output) -> bool {
        !self.idle.screens_off && !self.output_power_manager.off_by_client(output)
    }

    /// Bring `output`'s display in line with [`Otto::output_lit`], and tell
    /// the clients controlling its power. Returns whether it changed.
    pub fn apply_output_power(&mut self, output: &smithay::output::Output) -> bool {
        let lit = self.output_lit(output);
        let changed = self.backend_data.set_output_powered(output, lit);
        if changed && lit {
            // The planes come back empty and nothing in the scene moved while
            // they were off, so the first frame has to be a complete one.
            self.damage_whole_scene();
        }
        self.output_power_manager.send_mode(output, lit);
        changed
    }

    /// Whether a remote client is consuming the session's frames: a portal
    /// screenshare, or a virtual output's stream with a consumer pulling from
    /// it (the RDP bridge). A session someone is watching remotely is still in
    /// use, so neither the lid nor the idle clock puts it to sleep.
    pub fn remote_session_active(&self) -> bool {
        !self.screenshare_sessions.is_empty()
            || self
                .virtual_outputs
                .iter()
                .any(|v| v.pipewire_stream.is_streaming())
    }

    /// Damage every output's extent in the scene, so the next frame redraws
    /// everything rather than what moved.
    pub fn damage_whole_scene(&mut self) {
        let extent = self
            .workspaces
            .outputs()
            .filter_map(|output| self.workspaces.output_geometry(output))
            .reduce(|acc, geo| acc.merge(geo));
        let Some(extent) = extent else {
            return;
        };
        // Scene space is physical pixels; a scale of 1 would under-damage a
        // HiDPI screen, so take the largest.
        let scale = self
            .workspaces
            .outputs()
            .map(|o| o.current_scale().fractional_scale() as f32)
            .fold(1.0f32, f32::max);
        self.layers_engine.add_damage(layers::skia::Rect::from_xywh(
            extent.loc.x as f32 * scale,
            extent.loc.y as f32 * scale,
            extent.size.w as f32 * scale,
            extent.size.h as f32 * scale,
        ));
    }
}

/// Whether the input event that powered the displays back on is dropped
/// rather than delivered. A key, a click or a touch that wakes the screens
/// was aimed at a dark screen, not at whatever is under it. A switch (the
/// lid) and a device coming or going are state, not aim, and still count.
pub fn wake_consumes<B: smithay::backend::input::InputBackend>(
    event: &smithay::backend::input::InputEvent<B>,
) -> bool {
    use smithay::backend::input::InputEvent;
    !matches!(
        event,
        InputEvent::SwitchToggle { .. }
            | InputEvent::DeviceAdded { .. }
            | InputEvent::DeviceRemoved { .. }
    )
}

fn power_source(on_battery: bool) -> PowerSource {
    if on_battery {
        PowerSource::Battery
    } else {
        PowerSource::Ac
    }
}

/// Send UPower's `OnBattery` now and on every change, until the compositor
/// stops listening or the bus goes away.
fn listen_for_power_source(
    tx: &smithay::reexports::calloop::channel::Sender<PowerSource>,
) -> zbus::Result<()> {
    use otto_kit::dbus::upower::UPowerProxyBlocking;

    let bus = zbus::blocking::Connection::system()?;
    let upower = UPowerProxyBlocking::new(&bus)?;
    // Subscribed before the first read, so a change in between is not missed.
    let changes = upower.receive_on_battery_changed();
    if tx.send(power_source(upower.on_battery()?)).is_err() {
        return Ok(());
    }
    for change in changes {
        let on_battery = match change.get() {
            Ok(on_battery) => on_battery,
            Err(err) => {
                warn!(%err, "unreadable OnBattery");
                continue;
            }
        };
        if tx.send(power_source(on_battery)).is_err() {
            break;
        }
    }
    Ok(())
}

/// Ask logind to sleep `kind`'s way, without waiting for it. A refusal (no
/// swap to hibernate to, polkit saying no) is logged.
pub fn system_sleep(kind: crate::config::SleepAction) {
    let verb = match kind {
        crate::config::SleepAction::Suspend => "suspend",
        crate::config::SleepAction::Hibernate => "hibernate",
    };
    let child = std::process::Command::new("systemctl")
        .arg(verb)
        .stdin(std::process::Stdio::null())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(err) => {
            tracing::error!(verb, %err, "failed to run systemctl");
            return;
        }
    };
    // Reaped off the event loop: systemctl returns once logind has answered,
    // which on a suspend is after the machine wakes.
    let spawned = std::thread::Builder::new()
        .name("system-sleep".into())
        .spawn(move || match child.wait() {
            Ok(status) if !status.success() => {
                warn!(verb, %status, "systemctl refused to sleep");
            }
            Ok(_) => {}
            Err(err) => warn!(verb, %err, "lost track of systemctl"),
        });
    if let Err(err) = spawned {
        warn!(verb, %err, "could not watch systemctl");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timeouts(lock: u64, screen_off: u64, suspend: u64, hibernate: u64) -> IdleTimeouts {
        IdleTimeouts {
            lock,
            screen_off,
            suspend,
            hibernate,
        }
    }

    const fn secs(s: u64) -> Duration {
        Duration::from_secs(s)
    }

    #[test]
    fn nothing_is_next_when_every_stage_is_never() {
        assert_eq!(
            next_stage(&timeouts(0, 0, 0, 0), secs(0), Fired::default()),
            None
        );
    }

    #[test]
    fn the_earliest_stage_comes_first_whatever_its_kind() {
        let t = timeouts(300, 120, 900, 0);
        assert_eq!(
            next_stage(&t, secs(0), Fired::default()),
            Some((Stage::ScreenOff, secs(120)))
        );
        assert_eq!(
            next_stage(&t, secs(100), Fired::default()),
            Some((Stage::ScreenOff, secs(20)))
        );
    }

    #[test]
    fn a_fired_stage_is_skipped_until_the_next_stretch() {
        let t = timeouts(300, 330, 900, 0);
        let mut fired = Fired::default();
        fired.insert(Stage::Lock);
        assert_eq!(
            next_stage(&t, secs(310), fired),
            Some((Stage::ScreenOff, secs(20)))
        );
        fired.insert(Stage::ScreenOff);
        assert_eq!(
            next_stage(&t, secs(340), fired),
            Some((Stage::Suspend, secs(560)))
        );
        fired.insert(Stage::Suspend);
        assert_eq!(next_stage(&t, secs(1000), fired), None);
    }

    #[test]
    fn an_overdue_stage_is_due_now() {
        // A power source switch can leave a stage behind the clock.
        let t = timeouts(60, 0, 0, 0);
        assert_eq!(
            next_stage(&t, secs(500), Fired::default()),
            Some((Stage::Lock, Duration::ZERO))
        );
    }

    #[test]
    fn equal_timeouts_fire_in_stage_order() {
        let t = timeouts(300, 300, 0, 0);
        assert_eq!(
            next_stage(&t, secs(300), Fired::default()),
            Some((Stage::Lock, Duration::ZERO))
        );
    }

    #[test]
    fn hibernate_before_suspend_comes_first() {
        let t = timeouts(0, 0, 900, 600);
        assert_eq!(
            next_stage(&t, secs(0), Fired::default()),
            Some((Stage::Hibernate, secs(600)))
        );
    }
}
