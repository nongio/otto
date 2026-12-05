//! The Dictation activity: a live island while otto-stt listens for an app
//! that has nowhere to show the words, such as a field with no caret to
//! point at or a request to Ask. It shows who the words go to (the app's
//! icon), the microphone's bars and the words as they come, the latest
//! ones when they don't fit. A tap stops the dictation, and the app takes
//! what was said. A dictation into a field with a caret shows its words
//! there, and the island stays out of it.
//!
//! It follows `org.otto.Dictation1` through `otto_kit::dictation_status`,
//! with the current session's levels and words.

// Rust guideline compliant 2026-02-21

use std::sync::{Arc, Mutex};

use otto_kit::dictation::Bars;
use otto_kit::dictation_status::{Phase, Status};
use otto_kit::skia::{Canvas, Color, Rect};
use otto_kit::AppContext;
use zbus::Connection;

use crate::activity::ActivityId;
use crate::audio_viz::{self, BarStyle, COMPACT_BAR_GAP, COMPACT_BAR_W};
use crate::state::SharedState;
use crate::IslandMode;

/// `app_id` the Dictation activity is published under.
pub const DICTATION_APP_ID: &str = "org.otto.dictation";
/// The icon when the listening app is unknown.
const MICROPHONE_ICON: &str = "audio-input-microphone";
/// The recording colour, as the top bar's microphone draws it.
const RECORDING: Color = Color::from_argb(0xFF, 0xFF, 0x45, 0x3A);
/// Bars in the pill: one per speech band.
const COMPACT_BARS: usize = 5;
const COMPACT_H: f32 = 30.0;
const MINI_H: f32 = 28.0;
/// Space between the name and the bars, and after the bars.
const BARS_PAD: f32 = 10.0;
/// Readings kept while the loop is busy; older ones are dropped.
const MAX_PENDING: usize = 8;

#[derive(Default)]
struct Shared {
    status: Status,
    /// `Levels` readings not yet stepped into the bars, oldest first.
    pending: Vec<Vec<f32>>,
    /// The current dictation's words so far.
    words: String,
    connection: Option<Connection>,
}

/// Keeps the Dictation activity in step with otto-stt.
pub struct DictationMonitor {
    shared: Arc<Mutex<Shared>>,
    activity_id: Option<ActivityId>,
    bars: Bars,
}

impl DictationMonitor {
    /// Follows otto-stt from now on. Call from inside the tokio runtime.
    pub fn start() -> Self {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let follower = shared.clone();
        tokio::spawn(async move {
            if let Err(error) = follow(follower).await {
                tracing::warn!(%error, "dictation activity");
            }
        });
        Self {
            shared,
            activity_id: None,
            bars: Bars::default(),
        }
    }

    /// Create, update or dismiss the activity to match otto-stt: it is on
    /// screen while the microphone is.
    pub fn sync_to_island(&mut self, state: &SharedState) {
        let status = self.shared.lock().unwrap().status.clone();
        let words = self.shared.lock().unwrap().words.clone();
        let listening = status.phase == Phase::Listening && status.island;
        let mut island = state.lock().unwrap();
        match (listening, self.activity_id) {
            (true, None) => {
                let id = island.create_activity(
                    DICTATION_APP_ID.to_owned(),
                    title(&status, &words),
                    icon(&status),
                    None,
                    0, // until the dictation ends
                    crate::activity::Priority::Normal,
                    true, // live
                    false,
                );
                if let Some(activity) = island.activities.iter_mut().find(|a| a.id == id) {
                    activity.source = crate::activity::ActivitySource::Internal;
                }
                self.activity_id = Some(id);
                self.bars = Bars::default();
                self.shared.lock().unwrap().pending.clear();
            }
            (true, Some(id)) => {
                // Another app can start a dictation while one runs.
                let (title, icon) = (title(&status, &words), icon(&status));
                island.update_activity(id, &title, -1.0);
                if let Some(activity) = island.activities.iter_mut().find(|a| a.id == id) {
                    if activity.icon != icon {
                        activity.icon = icon;
                        island.dirty = true;
                    }
                }
            }
            (false, Some(id)) => {
                island.dismiss_activity(id);
                self.activity_id = None;
            }
            (false, None) => {}
        }
    }

    /// Steps the bars through the readings that arrived; whether they moved.
    pub fn step_bars(&mut self) -> bool {
        let pending = std::mem::take(&mut self.shared.lock().unwrap().pending);
        for reading in &pending {
            self.bars.step_levels(reading);
        }
        !pending.is_empty()
    }

    /// Stops the dictation; its app types what was said.
    pub fn stop(&self) {
        let (session, connection) = {
            let shared = self.shared.lock().unwrap();
            (shared.status.session.clone(), shared.connection.clone())
        };
        let (Some(session), Some(connection)) = (session, connection) else {
            return;
        };
        tokio::spawn(async move {
            if let Err(error) = otto_kit::dictation_status::stop(&connection, session).await {
                tracing::warn!(%error, "stopping dictation");
            }
        });
    }

    /// Island size for each mode. It never opens: a tap stops it.
    pub fn mode_size(mode: IslandMode, title: &str) -> (f32, f32) {
        match mode {
            IslandMode::Mini => (MINI_H, MINI_H),
            IslandMode::Compact | IslandMode::Expanded => (
                crate::renderer::pill_width(title) + bars_width() + BARS_PAD,
                COMPACT_H,
            ),
        }
    }

    /// Size and offset of the bars, relative to the island's top-left:
    /// (w, h, x, y).
    pub fn bars_layout(mode: IslandMode, w: f32, h: f32) -> (f32, f32, f32, f32) {
        match mode {
            IslandMode::Mini => (w, h, 0.0, 0.0),
            IslandMode::Compact | IslandMode::Expanded => {
                let v_pad = 7.0;
                let bars_w = bars_width();
                (bars_w, h - v_pad * 2.0, w - BARS_PAD - bars_w, v_pad)
            }
        }
    }

    /// Draws the bars; the canvas origin is the top-left of the bar area.
    pub fn draw_bars(&self, canvas: &Canvas, mode: IslandMode, w: f32, h: f32) {
        let style = match mode {
            IslandMode::Mini => BarStyle::Mini,
            IslandMode::Compact | IslandMode::Expanded => BarStyle::Compact(COMPACT_BARS),
        };
        audio_viz::draw_bars(
            canvas,
            Rect::from_xywh(0.0, 0.0, w, h),
            self.bars.levels(),
            RECORDING,
            style,
        );
    }
}

/// Draws everything but the bars: the app's icon and name, left of them.
pub fn draw_without_bars(
    canvas: &Canvas,
    mode: IslandMode,
    icon: &str,
    title: &str,
    w: f32,
    h: f32,
) {
    if mode == IslandMode::Mini {
        // The bars are all a mini island shows.
        return;
    }
    let text_w = w - bars_width() - BARS_PAD;
    crate::renderer::draw_pill(canvas, icon, title, None, Color::WHITE, text_w, h);
}

fn bars_width() -> f32 {
    COMPACT_BARS as f32 * COMPACT_BAR_W + (COMPACT_BARS as f32 - 1.0) * COMPACT_BAR_GAP
}

/// The words so far, or until there are any, who is listening.
fn title(status: &Status, words: &str) -> String {
    let words = words.trim();
    if !words.is_empty() {
        return crate::renderer::pill_tail(words);
    }
    match status.app_name() {
        Some(app) => otto_kit::t_owned!("islands-dictation-app", app = app),
        None => otto_kit::t!("islands-dictation").to_string(),
    }
}

fn icon(status: &Status) -> String {
    otto_kit::desktop_entry::lookup_app(&status.app)
        .and_then(|app| app.icon_name)
        .unwrap_or_else(|| MICROPHONE_ICON.to_owned())
}

async fn follow(shared: Arc<Mutex<Shared>>) -> zbus::Result<()> {
    let connection = Connection::session().await?;
    shared.lock().unwrap().connection = Some(connection.clone());

    let levels = otto_kit::dictation_status::watch_levels(&connection, |path, reading| {
        let mut shared = shared.lock().unwrap();
        // Only the current dictation's microphone.
        if Some(path) != shared.status.session.as_ref().map(|s| s.as_str()) {
            return;
        }
        if shared.pending.len() >= MAX_PENDING {
            shared.pending.remove(0);
        }
        shared.pending.push(reading);
        drop(shared);
        AppContext::request_wakeup();
    });
    let words = otto_kit::dictation_status::watch_words(&connection, |path, settled, tentative| {
        let mut shared = shared.lock().unwrap();
        if Some(path) != shared.status.session.as_ref().map(|s| s.as_str()) {
            return;
        }
        shared.words = format!("{settled}{tentative}");
        drop(shared);
        AppContext::request_wakeup();
    });
    let status = otto_kit::dictation_status::watch(&connection, |status| {
        let mut shared = shared.lock().unwrap();
        if shared.status != status {
            if shared.status.session != status.session {
                shared.words.clear();
            }
            shared.status = status;
            drop(shared);
            AppContext::request_wakeup();
        }
    });
    tokio::try_join!(status, levels, words)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::renderer::{pill_tail, pill_width};

    #[test]
    fn long_words_keep_their_end_and_fit_the_pill() {
        let words = "and then we went down to the harbour to watch the boats come in ".repeat(4);
        let tail = pill_tail(words.trim());
        assert!(tail.starts_with('…'));
        assert!(words.trim().ends_with(tail.trim_start_matches('…')));
        assert!(pill_width(&tail) <= 300.0);
        assert_eq!(pill_tail("short"), "short");
    }
}
