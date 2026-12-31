//! When a surface draws.
//!
//! A draw pass is expensive even when it ends up flipping nothing: every
//! element is rebuilt, the scene ticked, the planes reconsidered. So passes
//! run only for a reason, and each surface tracks whether one is already on
//! its way (`SurfaceData::frame_scheduled`) so a reason never schedules two.
//!
//! Reasons arrive as events — a client commit or input bumps the redraw
//! generation, lay-rs reports pending transactions — or hold for a while
//! (`continuous_frames`: a fullscreen scanout window, a screencast, a drag
//! icon, an animated cursor). The decisions are pure so the invariants can
//! be tested: content at 30 fps costs 30 passes a second, an idle desktop
//! none, and a request that lands while a frame is in flight is never lost.

use std::time::Duration;

/// What the VBlank handler knows once the flipped frame is acknowledged.
pub(super) struct VblankInputs {
    /// The scene tick run at this VBlank reported damage.
    pub scene_has_damage: bool,
    /// The last pass found a consumer that needs every VBlank.
    pub continuous_frames: bool,
    /// Current redraw-request generation (input, commits).
    pub redraw_gen: u64,
    /// The generation the surface's last pass started from.
    pub seen_redraw_gen: u64,
    /// lay-rs has transactions or animations pending.
    pub animations_pending: bool,
    /// A promoted (direct-scanout) window committed a new buffer.
    pub scanout_commit_pending: bool,
}

/// Whether the VBlank schedules the next pass. Without a reason the surface
/// goes idle until an event wakes it through [`wake_idle_surface`].
pub(super) fn wants_frame_after_vblank(i: &VblankInputs) -> bool {
    i.scene_has_damage
        || i.continuous_frames
        || i.seen_redraw_gen != i.redraw_gen
        || i.animations_pending
        || i.scanout_commit_pending
}

/// Whether the event loop kicks a pass for a surface right now. A surface
/// with a pass on its way is left alone: that pass runs after whatever just
/// happened and sees it, and a second one would double-render.
pub(super) fn wake_idle_surface(
    frame_scheduled: bool,
    redraw_gen: u64,
    seen_redraw_gen: u64,
    animations_pending: bool,
) -> bool {
    !frame_scheduled && (animations_pending || seen_redraw_gen != redraw_gen)
}

/// The earliest a draw pass starts after a VBlank, in microseconds. Also the
/// floor that keeps a surface from spinning when nothing fits.
pub(super) const MIN_DRAW_DELAY_US: f32 = 1_000.0;

/// How much earlier than its budget asks a pass starts when it takes more
/// than one period. There a slip shows for a whole extra refresh and counts
/// against a slower pace, while the period it started in has room to spare:
/// measured, one pass in fourteen of a swipe held at 60 Hz still landed a
/// refresh late with the single-period margin.
const SPARE_US: f32 = 2_000.0;

/// Microseconds after a VBlank at which the draw pass starts.
///
/// The pass is scheduled as late as possible, so clients get most of the
/// period to paint and input is picked up close to the flip, but it must
/// still be *done* — CPU pass and the GPU work it submits — before the
/// VBlank it aims at, or the flip slips. `budget_us` is what that takes,
/// margin included, and `min_periods` how many periods to take at least:
/// [`PassTimes::draw_delay_us`] knows both.
///
/// A budget that fits one period aims at the next VBlank. One that does not
/// (a 120 Hz panel with a heavy composite, a GPU shared with busy clients)
/// aims at the first VBlank it can make — every second one, say — and still
/// starts as late as that allows. Drawing at the floor instead would flip
/// whenever the GPU happens to finish, which lands on no cadence at all and
/// leaves clients, whose callbacks follow the draw, almost nothing of the
/// period to paint in: measured, that is 48 fps with a 31 ms p95 against a
/// steady 60. It also starts [`SPARE_US`] early, room it does not have when
/// it aims at the next VBlank; that never moves it to a later one.
fn draw_delay_us(frame_period_us: f32, budget_us: f32, min_periods: f32) -> f32 {
    let periods = (budget_us / frame_period_us).ceil().max(min_periods);
    let spare_us = if periods > 1.0 { SPARE_US } else { 0.0 };
    (periods * frame_period_us - budget_us - spare_us).max(MIN_DRAW_DELAY_US)
}

/// What is left of a delay that began at the VBlank, `since_vblank` ago.
pub(super) fn remaining_delay(delay_us: f32, since_vblank: Duration) -> Duration {
    Duration::from_micros(delay_us as u64).saturating_sub(since_vblank)
}

/// How long a surface's recent passes took, CPU and GPU together, and so how
/// long to give the next one.
///
/// Kept as samples rather than as an average because the margin a pass needs
/// is how much passes *vary*. Doubling an average instead cost whole
/// refreshes: a workspace swipe steady at 4.6 ms got a 9.2 ms budget, which
/// does not fit a 120 Hz period, and ran at exactly 60.
#[derive(Default)]
pub(super) struct PassTimes {
    /// The last [`PassTimes::KEPT`] passes, oldest first.
    samples_us: std::collections::VecDeque<f32>,
    /// Passes still to fit one period, with room, before the surface flips
    /// at every VBlank again. Zero when it may.
    every_other_for: usize,
}

impl PassTimes {
    /// How many passes count. A cost that changed is trusted within a few
    /// frames and a spike forgotten within a fraction of a second.
    const KEPT: usize = 16;
    /// How many of the slowest are left out: a single slow pass is an
    /// accident and slips one flip, a second one is evidence.
    const OUTLIERS: usize = 1;
    /// What a pass is assumed to take before any was measured.
    const UNKNOWN_US: f32 = 2_000.0;
    /// Kept on top of the slowest expected pass, for a timer that fires
    /// late and the commit itself.
    const MARGIN_US: f32 = 1_000.0;
    /// How many passes in a row have to fit one period, and with how much
    /// room, to go back from every second VBlank to every one. A pass that
    /// needs about one period (a swipe on a slower power profile) would
    /// otherwise switch between 60 and 120 several times a second, and
    /// motion that keeps changing pace looks worse than a steady 60.
    const HOLD: usize = 16;
    const HOLD_ROOM_US: f32 = 500.0;

    /// Records a finished pass, from its start to the end of its GPU work.
    pub(super) fn record(&mut self, pass_us: f32, frame_period_us: f32) {
        if self.samples_us.len() == Self::KEPT {
            self.samples_us.pop_front();
        }
        self.samples_us.push_back(pass_us);

        let budget_us = self.budget_us();
        if budget_us > frame_period_us {
            self.every_other_for = Self::HOLD;
        } else if self.every_other_for > 0 {
            self.every_other_for = if budget_us + Self::HOLD_ROOM_US <= frame_period_us {
                self.every_other_for - 1
            } else {
                Self::HOLD
            };
        }
    }

    /// How long the next pass may well take: the slowest of the recent ones,
    /// outliers aside.
    pub(super) fn expected_us(&self) -> f32 {
        let mut slowest_first: Vec<f32> = self.samples_us.iter().copied().collect();
        slowest_first.sort_by(|a, b| b.total_cmp(a));
        // Too few to tell an outlier: believe the slowest.
        let skip = if slowest_first.len() > Self::KEPT / 2 {
            Self::OUTLIERS
        } else {
            0
        };
        slowest_first.get(skip).copied().unwrap_or(Self::UNKNOWN_US)
    }

    /// The time the next pass is given before the VBlank it aims at.
    pub(super) fn budget_us(&self) -> f32 {
        self.expected_us() + Self::MARGIN_US
    }

    /// When the next pass starts after a VBlank: [`draw_delay_us`].
    pub(super) fn draw_delay_us(&self, frame_period_us: f32) -> f32 {
        let min_periods = if self.every_other_for > 0 { 2.0 } else { 1.0 };
        draw_delay_us(frame_period_us, self.budget_us(), min_periods)
    }

    /// How long an idle surface waits before a pass: [`wake_delay_us`]. It
    /// has no pace to keep, so it aims at the first VBlank it can make.
    pub(super) fn wake_delay_us(&self, since_vblank_us: f32, frame_period_us: f32) -> f32 {
        let budget_us = self.budget_us();
        let delay_us = draw_delay_us(frame_period_us, budget_us, 1.0);
        wake_delay_us(since_vblank_us, frame_period_us, delay_us, budget_us)
    }
}

/// How long an idle surface waits before the pass a wake-up asks for,
/// `since_vblank_us` after its last VBlank.
///
/// VBlanks keep their rhythm while the surface idles, so the pass is placed
/// where the deadline would have put it: at `draw_delay_us` into the
/// current period when that is still ahead, right away when the deadline
/// has passed but the budget still fits before the VBlank, and otherwise
/// at the next period's deadline. Drawing the moment a commit arrives
/// instead sends the client its frame callback while the composite is
/// still on the GPU; the two then slow each other, the client's next
/// commit lands just after the VBlank, and the output settles at half
/// rate — measured as a flat 60 on a 120 Hz panel, with the client's
/// frame costing half as much again.
fn wake_delay_us(
    since_vblank_us: f32,
    frame_period_us: f32,
    draw_delay_us: f32,
    budget_us: f32,
) -> f32 {
    let phase = since_vblank_us.rem_euclid(frame_period_us);
    if phase <= draw_delay_us {
        draw_delay_us - phase
    } else if phase + budget_us <= frame_period_us {
        0.0
    } else {
        frame_period_us - phase + draw_delay_us
    }
}

/// Refreshes that passed without a flip while a frame was due.
///
/// `due` is the VBlank that scheduled the frame and `flipped` the one that
/// showed it, both DRM timestamps: showing it on the very next VBlank misses
/// none. This counts what the eye sees, so a pass whose budget only fits
/// every second VBlank misses one each time although it lands where it aimed.
///
/// A gap of a second or more is a session that was switched away or a
/// display that slept, not a slow frame, and counts as none.
pub(super) fn missed_refreshes(due: Duration, flipped: Duration, frame_period_us: f32) -> u32 {
    let gap = flipped.saturating_sub(due);
    if frame_period_us <= 0.0 || gap >= Duration::from_secs(1) {
        return 0;
    }
    let refreshes = (gap.as_secs_f32() * 1_000_000.0 / frame_period_us).round() as u32;
    refreshes.saturating_sub(1)
}

/// What follows a pass: `(frame_scheduled, reschedule_timer)`.
///
/// A queued frame's VBlank decides what comes next. A pass that drew
/// nothing continues on a timer only for an animation still in flight —
/// anything else that needs a frame arrives as an event and wakes the
/// surface through the loop.
pub(super) fn after_pass(
    rendered: bool,
    may_reschedule: bool,
    animations_pending: bool,
) -> (bool, bool) {
    let reschedule = may_reschedule && !rendered && animations_pending;
    (rendered || reschedule, reschedule)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One output driven through the real decision points, with the
    /// VBlank-scheduled pass modelled as "runs before the next VBlank".
    struct Sim {
        redraw_gen: u64,
        seen_redraw_gen: u64,
        frame_scheduled: bool,
        /// A pass is scheduled by a timer and runs before the next VBlank.
        pass_pending: bool,
        /// A frame was queued; the next VBlank acknowledges it.
        in_flight: bool,
        continuous_frames: bool,
        animations_pending: bool,
        scene_damage: bool,
        scanout_commit: bool,
        passes: u32,
        flips: u32,
    }

    impl Sim {
        fn new() -> Self {
            Sim {
                redraw_gen: 0,
                seen_redraw_gen: 0,
                frame_scheduled: false,
                pass_pending: false,
                in_flight: false,
                continuous_frames: false,
                animations_pending: false,
                scene_damage: false,
                scanout_commit: false,
                passes: 0,
                flips: 0,
            }
        }

        /// Input or a client commit: what `request_redraw` does, followed by
        /// the loop turn that consumes events.
        fn request(&mut self) {
            self.redraw_gen += 1;
            self.loop_turn();
        }

        fn loop_turn(&mut self) {
            if wake_idle_surface(
                self.frame_scheduled,
                self.redraw_gen,
                self.seen_redraw_gen,
                self.animations_pending,
            ) {
                self.pass();
            }
        }

        /// The draw pass: sees everything requested so far, flips when there
        /// is something to show.
        fn pass(&mut self) {
            self.pass_pending = false;
            self.passes += 1;
            self.seen_redraw_gen = self.redraw_gen;
            let rendered = self.scene_damage || self.scanout_commit;
            self.scene_damage = false;
            self.scanout_commit = false;
            let (scheduled, reschedule) = after_pass(rendered, true, self.animations_pending);
            self.frame_scheduled = scheduled;
            if rendered {
                self.in_flight = true;
                self.flips += 1;
            } else if reschedule {
                self.pass_pending = true;
            }
        }

        fn vblank(&mut self) {
            if self.pass_pending {
                self.pass();
            }
            if !self.in_flight {
                return;
            }
            self.in_flight = false;
            self.frame_scheduled = false;
            let wants = wants_frame_after_vblank(&VblankInputs {
                scene_has_damage: self.scene_damage,
                continuous_frames: self.continuous_frames,
                redraw_gen: self.redraw_gen,
                seen_redraw_gen: self.seen_redraw_gen,
                animations_pending: self.animations_pending,
                scanout_commit_pending: self.scanout_commit,
            });
            if wants {
                // The deadline timer fires before the next VBlank; anything
                // that happens in between is seen by this pass either way.
                self.frame_scheduled = true;
                self.pass();
            }
        }
    }

    #[test]
    fn thirty_fps_content_costs_thirty_passes_on_a_120hz_output() {
        // A promoted video window commits every fourth refresh. Before, each
        // flip was followed by three empty passes: 120 passes a second for
        // 30 frames of content.
        let mut sim = Sim::new();
        for vblank in 0..1200 {
            if vblank % 4 == 0 {
                sim.scanout_commit = true;
                sim.request();
            }
            sim.vblank();
        }
        assert_eq!(sim.flips, 300);
        assert_eq!(sim.passes, 300, "every pass should flip");
    }

    #[test]
    fn only_refreshes_beyond_the_next_vblank_are_missed() {
        const PERIOD_US: f32 = 8_333.3;
        let due = Duration::from_secs(100);
        let missed = |periods: f64| {
            let gap = Duration::from_secs_f64(periods * f64::from(PERIOD_US) / 1e6);
            missed_refreshes(due, due + gap, PERIOD_US)
        };
        assert_eq!(missed(1.0), 0);
        assert_eq!(missed(1.03), 0, "timestamp jitter is no miss");
        assert_eq!(missed(2.0), 1);
        assert_eq!(missed(4.98), 4);
        assert_eq!(missed(600.0), 0, "a session switch is no slow frame");
        assert_eq!(missed_refreshes(due, due, PERIOD_US), 0);
        assert_eq!(missed_refreshes(due, due + due, 0.0), 0);
    }

    #[test]
    fn an_idle_desktop_runs_no_passes() {
        let mut sim = Sim::new();
        sim.scene_damage = true;
        sim.request();
        for _ in 0..600 {
            sim.vblank();
        }
        assert_eq!(sim.flips, 1);
        assert_eq!(sim.passes, 1);
        assert!(!sim.frame_scheduled);
    }

    #[test]
    fn a_request_during_an_in_flight_frame_is_not_lost() {
        // The cursor moves while the previous frame waits for its VBlank:
        // the loop must not kick (a frame is scheduled), and the VBlank must
        // still schedule the pass that draws the new cursor position.
        let mut sim = Sim::new();
        sim.scene_damage = true;
        sim.request();
        assert!(sim.in_flight);
        let passes_before = sim.passes;
        sim.request();
        assert_eq!(
            sim.passes, passes_before,
            "no kick while a frame is in flight"
        );
        sim.vblank();
        assert_eq!(sim.passes, passes_before + 1, "the VBlank owes the pass");
    }

    #[test]
    fn a_request_while_idle_wakes_exactly_once() {
        let mut sim = Sim::new();
        sim.request();
        assert_eq!(sim.passes, 1);
        sim.loop_turn();
        sim.loop_turn();
        assert_eq!(sim.passes, 1, "a seen request does not kick again");
    }

    #[test]
    fn an_animation_keeps_passes_coming_without_flips() {
        // lay-rs reports pending transactions but the scene has not produced
        // damage yet (the first tick of a transition): the surface must keep
        // ticking on its own timer until the animation drains.
        let mut sim = Sim::new();
        sim.animations_pending = true;
        sim.loop_turn();
        for _ in 0..10 {
            sim.vblank();
        }
        assert_eq!(sim.passes, 11);
        sim.animations_pending = false;
        sim.vblank();
        sim.vblank();
        assert_eq!(
            sim.passes, 12,
            "one last pass sees the animation drained, then idle"
        );
        assert!(!sim.frame_scheduled);
    }

    #[test]
    fn a_continuous_consumer_holds_the_refresh_rate() {
        // A fullscreen scanout window's commits leave no scene damage and set
        // no flag, so the surface has to draw every VBlank while one exists.
        let mut sim = Sim::new();
        sim.continuous_frames = true;
        sim.scene_damage = true;
        sim.request();
        for _ in 0..120 {
            sim.scene_damage = true; // each pass finds a new buffer
            sim.vblank();
        }
        assert_eq!(sim.passes, 121);
    }

    #[test]
    fn one_request_wakes_every_idle_output() {
        // The generation is compared, never consumed: output A's pass seeing
        // it must not hide it from output B.
        let redraw_gen = 7;
        let a_seen = 7; // A already drew for it
        let b_seen = 6;
        assert!(!wake_idle_surface(false, redraw_gen, a_seen, false));
        assert!(wake_idle_surface(false, redraw_gen, b_seen, false));
        assert!(wants_frame_after_vblank(&VblankInputs {
            scene_has_damage: false,
            continuous_frames: false,
            redraw_gen,
            seen_redraw_gen: b_seen,
            animations_pending: false,
            scanout_commit_pending: false,
        }));
    }

    #[test]
    fn a_failed_pass_does_not_spin() {
        // DeviceInactive (suspend) asks to retry; without an animation the
        // retry waits for the resume path's explicit render instead.
        assert_eq!(after_pass(false, true, false), (false, false));
        assert_eq!(after_pass(false, true, true), (true, true));
        assert_eq!(after_pass(true, false, false), (true, false));
    }

    /// The draw starts as late as its budget allows: before the next VBlank
    /// when it fits a period, before the second one, with some room to spare,
    /// when it does not, and never sooner than the floor.
    #[test]
    fn the_draw_aims_at_the_first_vblank_it_can_make() {
        let at_60 = 1_000_000.0 / 60.0;
        let at_120 = 1_000_000.0 / 120.0;
        assert!(close_to(
            draw_delay_us(at_60, 5_500.0, 1.0),
            at_60 - 5_500.0
        ));
        assert!(close_to(
            draw_delay_us(at_120, 5_500.0, 1.0),
            at_120 - 5_500.0
        ));
        assert!(close_to(
            draw_delay_us(at_120, 9_000.0, 1.0),
            2.0 * at_120 - 9_000.0 - SPARE_US
        ));
        // The spare room is given up before the VBlank it aims at is.
        let nearly_two = 2.0 * at_120 - 1_500.0;
        assert_eq!(draw_delay_us(at_120, nearly_two, 1.0), MIN_DRAW_DELAY_US);
        // Exactly whole periods would start at the VBlank itself.
        assert_eq!(draw_delay_us(at_120, at_120, 1.0), MIN_DRAW_DELAY_US);
        assert!(draw_delay_us(at_120, 32_000.0, 1.0) < at_120);
    }

    /// The scene update after a VBlank does not push the draw back.
    #[test]
    fn the_delay_counts_from_the_vblank() {
        let us = Duration::from_micros;
        assert_eq!(remaining_delay(6_300.0, us(1_300)), us(5_000));
        assert_eq!(remaining_delay(1_000.0, us(1_800)), Duration::ZERO);
    }

    fn passes(samples_us: impl IntoIterator<Item = f32>) -> PassTimes {
        let mut times = PassTimes::default();
        for sample in samples_us {
            times.record(sample, 1_000_000.0 / 120.0);
        }
        times
    }

    /// A workspace swipe on a 120 Hz panel: 1.1 ms of CPU and 3.5 ms of GPU,
    /// give or take. It fits every period, so it runs at 120.
    #[test]
    fn a_steady_pass_that_fits_the_period_flips_at_every_vblank() {
        let at_120 = 1_000_000.0 / 120.0;
        let swipe = passes((0..40).map(|i| 4_600.0 + (i % 5) as f32 * 300.0));
        assert!(swipe.budget_us() < at_120, "{}", swipe.budget_us());
        assert!(swipe.budget_us() > 5_800.0, "slower passes still fit");
    }

    #[test]
    fn the_budget_covers_how_much_passes_vary() {
        let steady = passes([6_000.0; 16]);
        let uneven = passes((0..16).map(|i| if i % 2 == 0 { 3_000.0 } else { 9_000.0 }));
        assert!(close_to(steady.budget_us(), 7_000.0));
        assert!(close_to(uneven.budget_us(), 10_000.0));
    }

    /// One slow pass changes nothing; two in a row are believed at once, and
    /// forgotten once they have left the window.
    #[test]
    fn a_cost_that_changed_is_believed_a_lone_spike_is_not() {
        let mut times = passes([2_000.0; 16]);
        times.record(20_000.0, 1_000_000.0 / 120.0);
        assert!(close_to(times.expected_us(), 2_000.0));
        times.record(20_000.0, 1_000_000.0 / 120.0);
        assert!(close_to(times.expected_us(), 20_000.0));
        for _ in 0..PassTimes::KEPT {
            times.record(2_000.0, 1_000_000.0 / 120.0);
        }
        assert!(close_to(times.expected_us(), 2_000.0));
    }

    /// A pass that needs about one period settles on every second VBlank
    /// instead of switching, and one that clearly fits goes back to all.
    #[test]
    fn a_pass_that_barely_fits_holds_every_second_vblank() {
        let at_120 = 1_000_000.0 / 120.0;
        let every_other =
            |times: &PassTimes| times.draw_delay_us(at_120) + times.budget_us() > 1.5 * at_120;

        let mut times = passes([6_500.0; 40]);
        assert!(!every_other(&times), "fits, and never had to hold");
        times.record(8_000.0, at_120);
        times.record(8_000.0, at_120);
        assert!(every_other(&times));
        for _ in 0..100 {
            times.record(7_000.0, at_120);
            assert!(every_other(&times), "fits, but only just");
        }
        for _ in 0..PassTimes::KEPT + PassTimes::HOLD {
            times.record(5_000.0, at_120);
        }
        assert!(!every_other(&times));
    }

    /// The first passes of a surface have no history to set an outlier
    /// against, so the slowest counts.
    #[test]
    fn a_new_surface_starts_careful() {
        assert!(close_to(passes([]).expected_us(), PassTimes::UNKNOWN_US));
        assert!(close_to(passes([1_000.0, 7_000.0]).expected_us(), 7_000.0));
    }

    /// A wake-up lands on the period's deadline, goes right away only when
    /// the budget still fits before the VBlank, and otherwise waits for the
    /// next deadline.
    #[test]
    fn wake_up_keeps_the_vblank_rhythm() {
        let period = 1_000_000.0 / 120.0;
        let delay = 3_000.0;
        let budget = 4_000.0;
        // 1 ms into the period: wait the remaining 2 ms to the deadline.
        assert!(close_to(
            wake_delay_us(1_000.0, period, delay, budget),
            2_000.0
        ));
        // 4 ms in: the deadline passed, 4 ms of budget still fits — go now.
        assert_eq!(wake_delay_us(4_000.0, period, delay, budget), 0.0);
        // 6 ms in: too late for this VBlank, aim at the next deadline.
        assert!(close_to(
            wake_delay_us(6_000.0, period, delay, budget),
            period - 6_000.0 + delay
        ));
        // A long idle keeps the rhythm: 100 periods plus 1 ms is 1 ms in
        // (within f32 precision at that magnitude).
        let after_idle = wake_delay_us(100.0 * period + 1_000.0, period, delay, budget);
        assert!((after_idle - 2_000.0).abs() < 1.0, "{after_idle}");
    }

    fn close_to(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-2
    }
}
