//! One log line per frame, to see what a slow one was doing.
//!
//! In a `debug-hooks` build, every frame logs a line under
//! `otto::frame_trace` while `/tmp/otto-frame-trace` exists. The per-second
//! statistics of `render_phase_stats` mix frames of different kinds; these
//! lines keep them apart. Times are milliseconds after the VBlank that came
//! before the pass, so work and waiting look different: a pass that works
//! ends later the more it paints, one held up by the display ends at the same
//! point of the refresh whatever it paints.

use std::time::Instant;

use layers::prelude::Layer;

use crate::workspaces::OutputWorkspaces;

/// What was on screen when a frame was submitted.
#[derive(Clone, Copy)]
pub(super) struct FrameTrace {
    vblank: Option<Instant>,
    started: Instant,
    submitted: Instant,
    exposed: bool,
    progress: f32,
    settling: bool,
    composited: bool,
    previews: usize,
    previews_mp: f32,
}

impl FrameTrace {
    /// Notes the frame just submitted, if the trace is asked for.
    pub(super) fn begin(
        vblank: Option<Instant>,
        started: Instant,
        output: Option<&OutputWorkspaces>,
        progress: f32,
        settling: bool,
        composited: bool,
    ) -> Option<Self> {
        if !crate::debug_hooks::toggle("/tmp/otto-frame-trace") {
            return None;
        }
        let exposed = output.filter(|output| !output.expose_layer.hidden());
        let (previews, previews_px) = exposed.map(painted_previews).unwrap_or_default();
        Some(Self {
            vblank,
            started,
            submitted: Instant::now(),
            exposed: exposed.is_some(),
            progress,
            settling,
            composited,
            previews,
            previews_mp: previews_px / 1e6,
        })
    }

    /// Logs the frame, whose GPU work ended at `done`.
    pub(super) fn end(self, done: Instant) {
        let vblank = self.vblank.unwrap_or(self.started);
        let ms = |at: Instant| at.saturating_duration_since(vblank).as_secs_f32() * 1000.0;
        tracing::info!(
            target: "otto::frame_trace",
            "exposed={} progress={:.3} settling={} composited={} previews={} previews_mp={:.1} \
             start={:.2} submit={:.2} done={:.2} gpu={:.2}",
            self.exposed,
            self.progress,
            self.settling,
            self.composited,
            self.previews,
            self.previews_mp,
            ms(self.started),
            ms(self.submitted),
            ms(done),
            ms(done) - ms(self.submitted),
        );
    }
}

/// How many window previews reach into the output, and how many pixels of it
/// they paint together: what overlaps is counted each time, as it is drawn.
/// The shadows around them are left out.
fn painted_previews(output: &OutputWorkspaces) -> (usize, f32) {
    let origin = output.output_layer.render_position();
    let size = output.expose_layer.render_size();
    let screen = layers::skia::Rect::from_xywh(origin.x, origin.y, size.x, size.y);
    output
        .workspace_views
        .iter()
        .flat_map(|view| {
            view.window_selector_view
                .window_selector_windows_container
                .children()
        })
        .filter(|preview: &Layer| !preview.hidden())
        .filter_map(|preview| {
            let mut seen = preview.render_bounds_transformed();
            seen.intersect(screen).then_some(seen)
        })
        .fold((0, 0.0), |(count, px), seen| {
            (count + 1, px + seen.width() * seen.height())
        })
}
