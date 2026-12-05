//! The Dictation activity: a live island while otto-stt listens for an app
//! that has nowhere to show the words, such as a field with no caret to
//! point at or a request to Ask. It shows who the words go to (the app's
//! icon), the words as they come, on up to two lines with the latest kept
//! when they don't fit, and the microphone's bars. A tap stops the
//! dictation, and the app takes what was said. A dictation into a field
//! with a caret shows its words there, and the island stays out of it.
//!
//! A request to Ask is the island's to send: when the dictation finishes,
//! the final text stays up for [`REVIEW`] so it can be read, and then starts
//! an Ask session. A tap meanwhile, or a new dictation, drops it.
//!
//! It follows `org.otto.Dictation1` through `otto_kit::dictation_status`,
//! with the current session's levels, words and final text.

// Rust guideline compliant 2026-02-21

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use otto_kit::dictation::Bars;
use otto_kit::dictation_status::{Phase, Status, ASK_APP};
use otto_kit::skia::{Canvas, Color, Font, Paint, Rect};
use otto_kit::typography::TextStyle;
use otto_kit::AppContext;
use zbus::Connection;

use crate::activity::ActivityId;
use crate::audio_viz::{self, BarStyle, COMPACT_BAR_GAP, COMPACT_BAR_W};
use crate::state::SharedState;
use crate::IslandMode;

/// `app_id` the Dictation activity is published under.
pub const DICTATION_APP_ID: &str = "org.otto.dictation";
/// How long a request to Ask stays up after the dictation, before it is
/// sent.
pub const REVIEW: Duration = Duration::from_secs(2);
/// The icon when the listening app is unknown.
const MICROPHONE_ICON: &str = "audio-input-microphone";
/// The recording colour, as the top bar's microphone draws it.
const RECORDING: Color = Color::from_argb(0xFF, 0xFF, 0x45, 0x3A);
/// Bars in the pill: one per speech band.
const COMPACT_BARS: usize = 5;
/// The pill's height with one line of words, and with two.
const ONE_LINE_H: f32 = 30.0;
const TWO_LINES_H: f32 = 44.0;
const MINI_H: f32 = 28.0;
/// Lines of words the pill shows at most.
const MAX_LINES: usize = 2;
/// Space around the icon and the text.
const PAD: f32 = 8.0;
/// Between the icon and the words.
const ICON_GAP: f32 = 6.0;
/// The icon's side.
const ICON: f32 = ONE_LINE_H - PAD * 2.0;
/// The widest the words get, before they wrap.
const TEXT_MAX_W: f32 = 260.0;
/// Space between the words and the bars, and after the bars.
const BARS_PAD: f32 = 10.0;
/// The bars' height, whatever the pill's.
const BARS_H: f32 = ONE_LINE_H - 14.0;
/// Baseline to baseline.
const LINE_H: f32 = 14.0;
/// Readings kept while the loop is busy; older ones are dropped.
const MAX_PENDING: usize = 8;

/// A request to Ask, held up before it is sent.
#[derive(Debug, Clone)]
struct Review {
    text: String,
    until: Instant,
}

#[derive(Default)]
struct Shared {
    status: Status,
    /// `Levels` readings not yet stepped into the bars, oldest first.
    pending: Vec<Vec<f32>>,
    /// The current dictation's words so far.
    words: String,
    /// The request to Ask being dictated, by its session's path.
    ask_session: Option<String>,
    review: Option<Review>,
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
    /// screen while the microphone is on for an app with nowhere to show the
    /// words, and while a request to Ask is held up. A request whose time is
    /// up is sent from here.
    pub fn sync_to_island(&mut self, state: &SharedState) {
        let (status, words, review) = {
            let mut shared = self.shared.lock().unwrap();
            if shared
                .review
                .as_ref()
                .is_some_and(|review| Instant::now() >= review.until)
            {
                if let Some(review) = shared.review.take() {
                    send_to_ask(&review.text);
                }
            }
            (
                shared.status.clone(),
                shared.words.clone(),
                shared.review.clone(),
            )
        };
        let listening = status.phase == Phase::Listening && status.island;
        // Up while the last words are worked out too, so a request to Ask
        // goes straight from the words to the review.
        let shown = (status.phase != Phase::Idle && status.island) || review.is_some();
        let title = match &review {
            Some(review) => review.text.clone(),
            None => title(&status, &words),
        };
        let mut island = state.lock().unwrap();
        match (shown, self.activity_id) {
            (true, None) => {
                let id = island.create_activity(
                    DICTATION_APP_ID.to_owned(),
                    title,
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
                island.update_activity(id, &title, -1.0);
                if listening {
                    let icon = icon(&status);
                    if let Some(activity) = island.activities.iter_mut().find(|a| a.id == id) {
                        if activity.icon != icon {
                            activity.icon = icon;
                            island.dirty = true;
                        }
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

    /// A tap: drops a request to Ask that is held up, or else stops the
    /// dictation, and its app takes what was said.
    pub fn stop(&self) {
        let (session, connection) = {
            let mut shared = self.shared.lock().unwrap();
            if shared.review.take().is_some() {
                tracing::info!("request to Ask dropped");
                drop(shared);
                AppContext::request_wakeup();
                return;
            }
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
            IslandMode::Compact | IslandMode::Expanded => {
                let font = font();
                let lines = wrap(title, &font);
                let text_w = lines
                    .iter()
                    .map(|line| font.measure_str(line, None).0)
                    .fold(0.0, f32::max);
                let h = if lines.len() > 1 {
                    TWO_LINES_H
                } else {
                    ONE_LINE_H
                };
                (
                    text_x() + text_w.ceil() + BARS_PAD + bars_width() + BARS_PAD,
                    h,
                )
            }
        }
    }

    /// Size and offset of the bars, relative to the island's top-left:
    /// (w, h, x, y).
    pub fn bars_layout(mode: IslandMode, w: f32, h: f32) -> (f32, f32, f32, f32) {
        match mode {
            IslandMode::Mini => (w, h, 0.0, 0.0),
            IslandMode::Compact | IslandMode::Expanded => {
                let bars_w = bars_width();
                (bars_w, BARS_H, w - BARS_PAD - bars_w, (h - BARS_H) / 2.0)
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

/// Draws everything but the bars: the app's icon and the words, left of
/// them.
pub fn draw_without_bars(canvas: &Canvas, mode: IslandMode, icon: &str, title: &str, h: f32) {
    if mode == IslandMode::Mini {
        // The bars are all a mini island shows.
        return;
    }
    crate::renderer::draw_app_icon(canvas, icon, PAD, (h - ICON) / 2.0, ICON);
    let font = font();
    let lines = wrap(title, &font);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(Color::WHITE);
    // The block of lines sits in the middle, each on its baseline.
    let top = (h - LINE_H * lines.len() as f32) / 2.0;
    for (i, line) in lines.iter().enumerate() {
        let baseline = top + LINE_H * (i as f32 + 1.0) - 3.0;
        canvas.draw_str(line, (text_x(), baseline), &font, &paint);
    }
}

fn font() -> Font {
    TextStyle {
        family: "Inter",
        weight: 600,
        size: 11.0,
    }
    .font()
}

fn text_x() -> f32 {
    PAD + ICON + ICON_GAP
}

fn bars_width() -> f32 {
    COMPACT_BARS as f32 * COMPACT_BAR_W + (COMPACT_BARS as f32 - 1.0) * COMPACT_BAR_GAP
}

/// `text` broken into lines no wider than [`TEXT_MAX_W`], the last
/// [`MAX_LINES`] of them: the latest words matter. An ellipsis starts the
/// first line when earlier ones were left out.
fn wrap(text: &str, font: &Font) -> Vec<String> {
    let fits = |line: &str| font.measure_str(line, None).0 <= TEXT_MAX_W;
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if fits(&format!("{line} {word}")) => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    if lines.len() > MAX_LINES {
        lines.drain(..lines.len() - MAX_LINES);
        lines[0].insert(0, '…');
    }
    // A line too wide (one long word, or the ellipsis) keeps its end.
    let dropped = lines.len() == MAX_LINES && lines[0].starts_with('…');
    for (i, line) in lines.iter_mut().enumerate() {
        let mut rest: String = line.trim_start_matches('…').to_owned();
        let marked = (i == 0 && dropped) || !fits(line);
        while !fits(&if marked {
            format!("…{rest}")
        } else {
            rest.clone()
        }) {
            rest.remove(0);
        }
        *line = if marked { format!("…{rest}") } else { rest };
    }
    lines
}

/// The words so far, or until there are any, who is listening.
fn title(status: &Status, words: &str) -> String {
    let words = words.trim();
    if !words.is_empty() {
        return words.to_owned();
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

/// Starts an Ask session with `text`, in the launcher.
fn send_to_ask(text: &str) {
    tracing::info!(%text, "request to Ask sent");
    // After `--`, the request is words even if it looks like an option.
    let spawned = std::process::Command::new("otto-launcher")
        .args(["--ask", "--send", "--", text])
        .spawn();
    match spawned {
        // Reaped on a thread of its own, so it never lingers as a zombie.
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
        }
        Err(error) => tracing::warn!(%error, "could not start a request in the launcher"),
    }
}

async fn follow(shared: Arc<Mutex<Shared>>) -> zbus::Result<()> {
    let connection = Connection::session().await?;
    shared.lock().unwrap().connection = Some(connection.clone());

    let is_current = |shared: &Shared, path: &str| {
        Some(path) == shared.status.session.as_ref().map(|s| s.as_str())
    };
    let levels = otto_kit::dictation_status::watch_levels(&connection, |path, reading| {
        let mut shared = shared.lock().unwrap();
        // Only the current dictation's microphone.
        if !is_current(&shared, path) {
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
        if !is_current(&shared, path) {
            return;
        }
        shared.words = format!("{settled}{tentative}");
        drop(shared);
        AppContext::request_wakeup();
    });
    let finished = otto_kit::dictation_status::watch_finished(&connection, |path, text| {
        let mut shared = shared.lock().unwrap();
        if shared.ask_session.as_deref() != Some(path) {
            return;
        }
        shared.ask_session = None;
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        shared.review = Some(Review {
            text: text.to_owned(),
            until: Instant::now() + REVIEW,
        });
        drop(shared);
        AppContext::request_wakeup();
        // Look again when its time is up, to send it.
        tokio::spawn(async {
            tokio::time::sleep(REVIEW).await;
            AppContext::request_wakeup();
        });
    });
    let status = otto_kit::dictation_status::watch(&connection, |status| {
        let mut shared = shared.lock().unwrap();
        if shared.status != status {
            if shared.status.session != status.session {
                shared.words.clear();
                if let Some(session) = &status.session {
                    // A new dictation drops a request held up.
                    shared.review = None;
                    shared.ask_session =
                        (status.app == ASK_APP).then(|| session.as_str().to_owned());
                }
            }
            shared.status = status;
            drop(shared);
            AppContext::request_wakeup();
        }
    });
    tokio::try_join!(status, levels, words, finished)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_words_are_one_line() {
        assert_eq!(wrap("hello there", &font()), ["hello there"]);
    }

    #[test]
    fn long_words_keep_the_last_two_lines() {
        let words = "and then we went down to the harbour to watch the boats come in ".repeat(6);
        let font = font();
        let lines = wrap(words.trim(), &font);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with('…'));
        assert!(words.trim().ends_with(lines[1].as_str()));
        for line in &lines {
            assert!(font.measure_str(line, None).0 <= TEXT_MAX_W);
        }
    }
}
