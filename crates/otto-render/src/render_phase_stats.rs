//! Per-phase render timing stats, gated behind the `perf-counters` feature.
//!
//! Splits the udev compose path into four phases so we can see whether the
//! cost lives in the lay-rs engine tick, the smithay element walk, the Skia
//! scene traversal, or the Skia GPU flush:
//!
//! 1. `engine_update` — `SceneElement::update` (lay-rs animation/layout tick)
//! 2. `render_frame` — `DrmCompositor::render_frame` (smithay walk + GPU dispatch)
//! 3. `scene_draw` — `render_node_tree` inside `SceneElement::draw`
//!    (CPU traversal that records Skia draw ops)
//! 4. `skia_flush` — `SkiaFrame::finish`'s `flush_and_submit_surface`
//!    (Skia resolves and submits GL commands; on EGL this can include
//!    implicit waits)
//!
//! On Vulkan, phase (4) is split further (`FlushStep`), next to the CPU time
//! the thread spent in it: a flush that takes long but little CPU is waiting.
//!
//! Phases (3) and (4) are recorded from shared rendering code and only
//! drained/logged from the udev path. The recording is a few relaxed atomic
//! adds per phase per frame.
//!
//! Besides the readable means and maxima (`otto::perf.compose`), every window
//! logs one `otto::perf.frame` line: each phase's histogram, the flips and
//! missed refreshes, and the size of the scene. Histograms add up across
//! windows, so `scripts/render-baseline.py` gets the percentiles of a whole
//! run out of them, which no mean of means can give.

#[cfg(feature = "perf-counters")]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(feature = "perf-counters")]
use std::sync::Mutex;
#[cfg(feature = "perf-counters")]
use std::time::{Duration, Instant};

#[cfg(feature = "perf-counters")]
struct Phase {
    total_ns: AtomicU64,
    count: AtomicU64,
    max_ns: AtomicU64,
    /// Samples per bucket since the last `drain_histogram`.
    buckets: [AtomicU64; BUCKETS],
}

/// Histogram buckets per doubling of the duration: each is about 4% wide.
#[cfg(feature = "perf-counters")]
const BUCKETS_PER_OCTAVE: f32 = 16.0;
/// Covers 1 µs to about one second; what lies outside lands in the first or
/// the last bucket.
#[cfg(feature = "perf-counters")]
const BUCKETS: usize = 320;

/// The histogram bucket of a duration: bucket `i` starts at `2^(i/16)` µs.
/// `scripts/render-baseline.py` maps the index back to a duration.
#[cfg(feature = "perf-counters")]
fn bucket_of(ns: u64) -> usize {
    let us = (ns as f32 / 1_000.0).max(1.0);
    ((us.log2() * BUCKETS_PER_OCTAVE) as usize).min(BUCKETS - 1)
}

#[cfg(feature = "perf-counters")]
impl Phase {
    const fn new() -> Self {
        Self {
            total_ns: AtomicU64::new(0),
            count: AtomicU64::new(0),
            max_ns: AtomicU64::new(0),
            buckets: [const { AtomicU64::new(0) }; BUCKETS],
        }
    }

    fn record(&self, ns: u64) {
        self.total_ns.fetch_add(ns, Ordering::Relaxed);
        self.count.fetch_add(1, Ordering::Relaxed);
        self.buckets[bucket_of(ns)].fetch_add(1, Ordering::Relaxed);
        // Lock-free max via CAS.
        let mut current = self.max_ns.load(Ordering::Relaxed);
        while ns > current {
            match self.max_ns.compare_exchange_weak(
                current,
                ns,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(observed) => current = observed,
            }
        }
    }

    /// Atomically read and reset the accumulators.
    fn drain(&self) -> (u64, u64, u64) {
        let total = self.total_ns.swap(0, Ordering::Relaxed);
        let count = self.count.swap(0, Ordering::Relaxed);
        let max = self.max_ns.swap(0, Ordering::Relaxed);
        (count, total, max)
    }

    /// Atomically read and reset the histogram, as `bucket:samples` pairs
    /// joined by commas; `-` when nothing was recorded.
    fn drain_histogram(&self) -> String {
        let pairs: Vec<String> = self
            .buckets
            .iter()
            .enumerate()
            .filter_map(|(i, bucket)| {
                let samples = bucket.swap(0, Ordering::Relaxed);
                (samples > 0).then(|| format!("{i}:{samples}"))
            })
            .collect();
        if pairs.is_empty() {
            "-".to_string()
        } else {
            pairs.join(",")
        }
    }
}

#[cfg(feature = "perf-counters")]
static ENGINE_UPDATE: Phase = Phase::new();
#[cfg(feature = "perf-counters")]
static RENDER_FRAME: Phase = Phase::new();
#[cfg(feature = "perf-counters")]
static SCENE_DRAW: Phase = Phase::new();
#[cfg(feature = "perf-counters")]
static SKIA_FLUSH: Phase = Phase::new();

/// Per-plane render timings, keyed by `SceneDmabufElement::label`
/// ("bg", "windows", "expose", "overlay", "dock", "switcher").
///
/// Under plane decomposition this is where the Skia work actually happens —
/// `render_frame` only hands Smithay already-rendered dmabufs, so the four
/// phases above show a near-empty compose path and say nothing about which
/// buffer is expensive. Recorded only when a plane really re-rendered
/// (`render()` returned true), so a skipped plane doesn't dilute the mean.
///
/// A `Mutex<Vec<_>>` rather than atomics: the label set is small and only
/// discovered at runtime, and this is locked a handful of times per frame.
/// Fields per label: (label, count, total_ns, max_ns, flush_ns).
///
/// `flush_ns` accumulates just the `flush_and_submit_surface(.., SyncCpu::Yes)`
/// call, which blocks the CPU until that plane's GPU work retires. Subtracting
/// it from `total_ns` gives the CPU-side draw-recording cost, so the two
/// questions — "is the GPU work expensive?" vs "are we merely waiting for it?"
/// — can be told apart. Only the second is recoverable by handing the plane an
/// IN_FENCE_FD instead of blocking (see the note at the call site).
#[cfg(feature = "perf-counters")]
type PlaneStat = (&'static str, u64, u64, u64, u64);

#[cfg(feature = "perf-counters")]
static PLANES: Mutex<Vec<PlaneStat>> = Mutex::new(Vec::new());

#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_plane_render(label: &'static str, elapsed: Duration) {
    let ns = elapsed.as_nanos() as u64;
    let mut planes = PLANES.lock().unwrap();
    match planes.iter_mut().find(|(l, ..)| *l == label) {
        Some((_, count, total, max, _)) => {
            *count += 1;
            *total += ns;
            *max = (*max).max(ns);
        }
        None => planes.push((label, 1, ns, ns, 0)),
    }
}

/// Record the blocking-flush portion of a plane render. Called from inside the
/// render, before `record_plane_render` closes out the same frame's entry.
#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_plane_flush(label: &'static str, elapsed: Duration) {
    let ns = elapsed.as_nanos() as u64;
    let mut planes = PLANES.lock().unwrap();
    match planes.iter_mut().find(|(l, ..)| *l == label) {
        Some((_, _, _, _, flush)) => *flush += ns,
        None => planes.push((label, 0, 0, 0, ns)),
    }
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_plane_render(_label: &'static str, _elapsed: std::time::Duration) {}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_plane_flush(_label: &'static str, _elapsed: std::time::Duration) {}

/// The single per-frame CPU wait for all plane buffers
/// (`SkiaRenderer::flush_planes_for_scanout`). This replaced one blocking
/// wait per plane, so it should be compared against the *sum* of the old
/// per-plane flush times, not against any single one.
#[cfg(feature = "perf-counters")]
static PLANE_SYNC: Phase = Phase::new();

#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_plane_sync(elapsed: Duration) {
    PLANE_SYNC.record(elapsed.as_nanos() as u64);
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_plane_sync(_elapsed: std::time::Duration) {}

/// GPU time of a pass's composite after it was submitted, as the udev loop
/// measures it from the primary fence (`watch_pass`), and the delay the
/// loop then chose for the next draw after the VBlank (`draw_delay_us`).
/// Together they say whether the scheduler's picture of the GPU matches the
/// phases above.
#[cfg(feature = "perf-counters")]
static GPU_TIME: Phase = Phase::new();
#[cfg(feature = "perf-counters")]
static DRAW_DELAY: Phase = Phase::new();
/// From a VBlank to the start of the pass it scheduled, and from a frame's
/// GPU work ending to the VBlank that shows it. With the pass itself they
/// account for the whole way from one flip to the next.
#[cfg(feature = "perf-counters")]
static PASS_START: Phase = Phase::new();
#[cfg(feature = "perf-counters")]
static FLIP_WAIT: Phase = Phase::new();

#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_gpu_time(elapsed: Duration) {
    GPU_TIME.record(elapsed.as_nanos() as u64);
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_gpu_time(_elapsed: std::time::Duration) {}

#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_draw_delay(delay: Duration) {
    DRAW_DELAY.record(delay.as_nanos() as u64);
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_draw_delay(_delay: std::time::Duration) {}

#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_pass_start(since_vblank: Duration) {
    PASS_START.record(since_vblank.as_nanos() as u64);
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_pass_start(_since_vblank: std::time::Duration) {}

#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_flip_wait(elapsed: Duration) {
    FLIP_WAIT.record(elapsed.as_nanos() as u64);
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_flip_wait(_elapsed: std::time::Duration) {}

/// The size of the scene, sampled once per logged window
/// (`SceneElement::scene_counts`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SceneCounts {
    /// Layers in the engine, hidden ones included.
    pub layers: usize,
    /// Layers in a shown subtree: what the engine's occlusion walk visits.
    pub shown: usize,
    /// Shown layers that can hide what is behind them.
    pub occluders: usize,
}

/// Completed page flips, and refreshes that passed without one although a
/// frame was due (`schedule::missed_refreshes` in the udev backend).
#[cfg(feature = "perf-counters")]
static FLIPS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "perf-counters")]
static MISSED: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "perf-counters")]
static CADENCE: Mutex<Cadence> = Mutex::new(Cadence::new());

/// How evenly frames are shown. A frame rate does not tell: a steady flip on
/// every second refresh and a mix of one and three add up to the same.
#[cfg(feature = "perf-counters")]
struct Cadence {
    /// Flips by how many refreshes after the previous one they came: one,
    /// two, three, four or more.
    after: [u64; 4],
    /// Flips that came after a different number of refreshes than the flip
    /// before them.
    uneven: u64,
    last: Option<u32>,
}

#[cfg(feature = "perf-counters")]
impl Cadence {
    const fn new() -> Self {
        Self {
            after: [0; 4],
            uneven: 0,
            last: None,
        }
    }

    /// `missed_refreshes` is `None` for a flip nobody was waiting for, the
    /// first after an idle spell: it says nothing about the rhythm.
    fn record(&mut self, missed_refreshes: Option<u32>) {
        let Some(missed) = missed_refreshes else {
            self.last = None;
            return;
        };
        self.after[(missed as usize).min(3)] += 1;
        if self.last.is_some_and(|last| last != missed) {
            self.uneven += 1;
        }
        self.last = Some(missed);
    }

    /// `(refreshes:flips, uneven)`, counting anew from here. The rhythm
    /// itself carries on into the next window.
    fn drain(&mut self) -> (String, u64) {
        let after = std::mem::take(&mut self.after);
        let after = after
            .iter()
            .enumerate()
            .map(|(i, flips)| format!("{}:{flips}", i + 1))
            .collect::<Vec<_>>()
            .join(",");
        (after, std::mem::take(&mut self.uneven))
    }
}

/// Rectangles the engine reported per tick with damage. One per damaged
/// layer, plus removed areas and blur shapes repainted whole.
#[cfg(feature = "perf-counters")]
static DAMAGE_TICKS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "perf-counters")]
static DAMAGE_RECTS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "perf-counters")]
static DAMAGE_RECTS_MAX: AtomicU64 = AtomicU64::new(0);

/// Counts a completed page flip and the refreshes missed before it, `None`
/// when no frame was due.
#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_flip(missed_refreshes: Option<u32>) {
    FLIPS.fetch_add(1, Ordering::Relaxed);
    MISSED.fetch_add(missed_refreshes.unwrap_or(0).into(), Ordering::Relaxed);
    if let Ok(mut cadence) = CADENCE.lock() {
        cadence.record(missed_refreshes);
    }
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_flip(_missed_refreshes: Option<u32>) {}

#[cfg(feature = "perf-counters")]
#[inline]
pub(crate) fn record_damage_rects(rects: usize) {
    DAMAGE_TICKS.fetch_add(1, Ordering::Relaxed);
    DAMAGE_RECTS.fetch_add(rects as u64, Ordering::Relaxed);
    DAMAGE_RECTS_MAX.fetch_max(rects as u64, Ordering::Relaxed);
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub(crate) fn record_damage_rects(_rects: usize) {}

#[cfg(feature = "perf-counters")]
static LAST_LOG: Mutex<Option<Instant>> = Mutex::new(None);

#[cfg(feature = "perf-counters")]
const LOG_INTERVAL: Duration = Duration::from_secs(1);

#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_engine_update(elapsed: Duration) {
    ENGINE_UPDATE.record(elapsed.as_nanos() as u64);
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_engine_update(_elapsed: std::time::Duration) {}

#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_render_frame(elapsed: Duration) {
    RENDER_FRAME.record(elapsed.as_nanos() as u64);
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_render_frame(_elapsed: std::time::Duration) {}

#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_scene_draw(elapsed: Duration) {
    SCENE_DRAW.record(elapsed.as_nanos() as u64);
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_scene_draw(_elapsed: std::time::Duration) {}

#[cfg(feature = "perf-counters")]
#[inline]
pub fn record_skia_flush(elapsed: Duration) {
    SKIA_FLUSH.record(elapsed.as_nanos() as u64);
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn record_skia_flush(_elapsed: std::time::Duration) {}

/// What the Vulkan renderer does inside a `skia_flush`, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlushStep {
    /// Skia turns the recorded draws into command buffers.
    Draws,
    /// The command buffers go to the queue.
    Submit,
    /// The frame's fence is made and attached, finished work is freed.
    Sync,
}

#[cfg(feature = "perf-counters")]
static FLUSH_DRAWS: Phase = Phase::new();
#[cfg(feature = "perf-counters")]
static FLUSH_SUBMIT: Phase = Phase::new();
#[cfg(feature = "perf-counters")]
static FLUSH_SYNC: Phase = Phase::new();
/// CPU time of the thread over all three steps.
#[cfg(feature = "perf-counters")]
static FLUSH_CPU: Phase = Phase::new();

/// Times the steps of one flush; free without `perf-counters`.
#[derive(Debug)]
pub struct FlushTimer {
    #[cfg(feature = "perf-counters")]
    last: Instant,
    #[cfg(feature = "perf-counters")]
    cpu_start: Duration,
}

#[cfg(feature = "perf-counters")]
fn thread_cpu_time() -> Duration {
    let mut now = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `now` is a valid timespec to write to. On failure it stays zero.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut now) };
    Duration::new(now.tv_sec as u64, now.tv_nsec as u32)
}

#[cfg(feature = "perf-counters")]
impl FlushTimer {
    #[inline]
    pub fn start() -> Self {
        Self {
            last: Instant::now(),
            cpu_start: thread_cpu_time(),
        }
    }

    /// Ends `step`; the next one starts now.
    #[inline]
    pub fn finish_step(&mut self, step: FlushStep) {
        let now = Instant::now();
        let phase = match step {
            FlushStep::Draws => &FLUSH_DRAWS,
            FlushStep::Submit => &FLUSH_SUBMIT,
            FlushStep::Sync => &FLUSH_SYNC,
        };
        phase.record((now - self.last).as_nanos() as u64);
        self.last = now;
        if step == FlushStep::Sync {
            let cpu = thread_cpu_time().saturating_sub(self.cpu_start);
            FLUSH_CPU.record(cpu.as_nanos() as u64);
        }
    }
}

#[cfg(not(feature = "perf-counters"))]
impl FlushTimer {
    #[inline]
    pub fn start() -> Self {
        Self {}
    }

    #[inline]
    pub fn finish_step(&mut self, _step: FlushStep) {}
}

/// If at least `LOG_INTERVAL` has passed since the previous log, drain the
/// counters and emit a single `tracing::debug!` line summarising each phase
/// over that window. Cheap to call every frame: `scene_counts` walks the
/// whole scene, so it is only called when a line is due.
#[cfg(feature = "perf-counters")]
pub fn log_if_due(scene_counts: impl FnOnce() -> SceneCounts) {
    let mut last = LAST_LOG.lock().unwrap();
    let now = Instant::now();
    let Some(started) = *last else {
        *last = Some(now);
        return;
    };
    let window = now.duration_since(started);
    if window < LOG_INTERVAL {
        return;
    }
    *last = Some(now);

    let scene = scene_counts();
    let (flips_after, uneven) = CADENCE
        .lock()
        .map(|mut cadence| cadence.drain())
        .unwrap_or_default();
    // `key=value` pairs read by scripts/render-baseline.py: rename there too.
    tracing::debug!(
        target: "otto::perf.frame",
        window_ms = window.as_millis() as u64,
        flips = FLIPS.swap(0, Ordering::Relaxed),
        missed = MISSED.swap(0, Ordering::Relaxed),
        flips_after = %flips_after,
        uneven,
        layers = scene.layers,
        shown = scene.shown,
        occluders = scene.occluders,
        damage_ticks = DAMAGE_TICKS.swap(0, Ordering::Relaxed),
        damage_rects = DAMAGE_RECTS.swap(0, Ordering::Relaxed),
        damage_rects_max = DAMAGE_RECTS_MAX.swap(0, Ordering::Relaxed),
        engine_update = %ENGINE_UPDATE.drain_histogram(),
        render_frame = %RENDER_FRAME.drain_histogram(),
        scene_draw = %SCENE_DRAW.drain_histogram(),
        skia_flush = %SKIA_FLUSH.drain_histogram(),
        plane_sync = %PLANE_SYNC.drain_histogram(),
        gpu_time = %GPU_TIME.drain_histogram(),
        draw_delay = %DRAW_DELAY.drain_histogram(),
        pass_start = %PASS_START.drain_histogram(),
        flip_wait = %FLIP_WAIT.drain_histogram(),
        "frame window",
    );

    let (eu_n, eu_total, eu_max) = ENGINE_UPDATE.drain();
    let (rf_n, rf_total, rf_max) = RENDER_FRAME.drain();
    let (sd_n, sd_total, sd_max) = SCENE_DRAW.drain();
    let (sf_n, sf_total, sf_max) = SKIA_FLUSH.drain();
    let (ps_n, ps_total, ps_max) = PLANE_SYNC.drain();
    let (gt_n, gt_total, gt_max) = GPU_TIME.drain();
    let (dd_n, dd_total, dd_max) = DRAW_DELAY.drain();

    let mean_us = |n: u64, total: u64| -> f32 {
        if n == 0 {
            0.0
        } else {
            (total as f32 / n as f32) / 1_000.0
        }
    };
    let max_us = |max: u64| -> f32 { max as f32 / 1_000.0 };

    tracing::debug!(
        target: "otto::perf.compose",
        engine_update_n = eu_n,
        engine_update_mean_us = mean_us(eu_n, eu_total),
        engine_update_max_us = max_us(eu_max),
        render_frame_n = rf_n,
        render_frame_mean_us = mean_us(rf_n, rf_total),
        render_frame_max_us = max_us(rf_max),
        scene_draw_n = sd_n,
        scene_draw_mean_us = mean_us(sd_n, sd_total),
        scene_draw_max_us = max_us(sd_max),
        skia_flush_n = sf_n,
        skia_flush_mean_us = mean_us(sf_n, sf_total),
        skia_flush_max_us = max_us(sf_max),
        plane_sync_n = ps_n,
        plane_sync_mean_us = mean_us(ps_n, ps_total),
        plane_sync_max_us = max_us(ps_max),
        gpu_time_n = gt_n,
        gpu_time_mean_us = mean_us(gt_n, gt_total),
        gpu_time_max_us = max_us(gt_max),
        draw_delay_n = dd_n,
        draw_delay_mean_us = mean_us(dd_n, dd_total),
        draw_delay_max_us = max_us(dd_max),
        "compose phase timings (per-second window)",
    );

    let (fd_n, fd_total, fd_max) = FLUSH_DRAWS.drain();
    let (fu_n, fu_total, fu_max) = FLUSH_SUBMIT.drain();
    let (fy_n, fy_total, fy_max) = FLUSH_SYNC.drain();
    let (fc_n, fc_total, fc_max) = FLUSH_CPU.drain();
    if fd_n > 0 {
        tracing::debug!(
            target: "otto::perf.compose",
            n = fd_n,
            draws_mean_us = mean_us(fd_n, fd_total),
            draws_max_us = max_us(fd_max),
            submit_mean_us = mean_us(fu_n, fu_total),
            submit_max_us = max_us(fu_max),
            sync_mean_us = mean_us(fy_n, fy_total),
            sync_max_us = max_us(fy_max),
            cpu_mean_us = mean_us(fc_n, fc_total),
            cpu_max_us = max_us(fc_max),
            "flush step timings (per-second window)",
        );
    }

    // One line per plane that re-rendered in this window. Separate lines
    // rather than fields on the line above: the label set is dynamic, and a
    // plane that never redrew should be absent rather than logged as zero.
    let drained: Vec<_> = {
        let mut planes = PLANES.lock().unwrap();
        let snapshot = planes.clone();
        planes.clear();
        snapshot
    };
    for (label, count, total, max, flush) in drained {
        // draw = everything that is not the blocking flush: Skia op recording,
        // swapchain acquire, surface setup.
        let draw = total.saturating_sub(flush);
        tracing::debug!(
            target: "otto::perf.compose",
            plane = label,
            n = count,
            mean_us = mean_us(count, total),
            draw_mean_us = mean_us(count, draw),
            flush_mean_us = mean_us(count, flush),
            max_us = max_us(max),
            "plane render timings (per-second window)",
        );
    }
}

#[cfg(not(feature = "perf-counters"))]
#[inline]
pub fn log_if_due(_scene_counts: impl FnOnce() -> SceneCounts) {}

#[cfg(all(test, feature = "perf-counters"))]
mod tests {
    use super::*;

    #[test]
    fn buckets_are_sixteenths_of_an_octave_from_one_microsecond() {
        assert_eq!(bucket_of(0), 0);
        assert_eq!(bucket_of(1_000), 0);
        assert_eq!(bucket_of(2_000), 16);
        assert_eq!(bucket_of(1_024_000), 160);
        assert_eq!(bucket_of(u64::MAX), BUCKETS - 1);
    }

    #[test]
    fn a_waiting_flush_uses_little_cpu() {
        let mut timer = FlushTimer::start();
        std::thread::sleep(Duration::from_millis(20));
        timer.finish_step(FlushStep::Draws);
        timer.finish_step(FlushStep::Submit);
        timer.finish_step(FlushStep::Sync);

        let (n, wall, _) = FLUSH_DRAWS.drain();
        assert_eq!(n, 1);
        assert!(wall >= 20_000_000);
        let (n, cpu, _) = FLUSH_CPU.drain();
        assert_eq!(n, 1);
        assert!(cpu < wall / 2, "slept {wall} ns, counted {cpu} ns of CPU");
    }

    #[test]
    fn the_cadence_tells_steady_from_uneven() {
        let mut steady = Cadence::new();
        let mut mixed = Cadence::new();
        for i in 0..10 {
            steady.record(Some(1));
            mixed.record(Some(if i % 2 == 0 { 0 } else { 2 }));
        }
        assert_eq!(steady.drain(), ("1:0,2:10,3:0,4:0".to_string(), 0));
        assert_eq!(mixed.drain(), ("1:5,2:0,3:5,4:0".to_string(), 9));
        // Draining keeps the rhythm; an idle spell ends it.
        steady.record(Some(0));
        steady.record(None);
        steady.record(Some(7));
        assert_eq!(steady.drain(), ("1:1,2:0,3:0,4:1".to_string(), 1));
    }

    #[test]
    fn a_histogram_drains_once() {
        let phase = Phase::new();
        assert_eq!(phase.drain_histogram(), "-");
        phase.record(1_024_000);
        phase.record(1_024_000);
        phase.record(2_000);
        assert_eq!(phase.drain_histogram(), "16:1,160:2");
        assert_eq!(phase.drain_histogram(), "-");
    }
}
