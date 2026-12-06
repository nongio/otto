//! The Dictation activity: a live island while otto-stt listens for an app
//! that has nowhere to show the words, such as a field with no caret to
//! point at or a request to Ask. Its first line shows who the words go to
//! (the app's icon), that it is listening, the microphone's bars and a
//! cancel button; the words follow underneath as they come, on up to two
//! lines with the latest kept when they don't fit. A tap stops the
//! dictation, and the app takes what was said; the cancel button drops it.
//! A dictation into a field with a caret shows its words there, and the
//! island stays out of it.
//!
//! A request to Ask is the island's to send: when the dictation finishes,
//! the final text stays up for [`REVIEW`] so it can be read, and then starts
//! an Ask session. A tap meanwhile sends it at once; the cancel button, or a
//! new dictation, drops it. While a request to Ask is up the island holds
//! the keyboard: Escape cancels and Enter stops, or sends.
//!
//! When a dictation can't start because its model isn't downloaded, a card
//! says so for [`SETUP_TIMEOUT_MS`], and a tap opens Settings ▸ Dictation,
//! where it downloads.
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
/// `app_id` of the card that asks for a model to be downloaded.
pub const SETUP_APP_ID: &str = "org.otto.dictation.setup";
/// How long that card stays up.
const SETUP_TIMEOUT_MS: u32 = 8000;
/// How long after its session ends a dictation's `Finished` may still come.
const FINISHED_GRACE: Duration = Duration::from_secs(2);
/// How long a request to Ask stays up after the dictation, before it is
/// sent.
pub const REVIEW: Duration = Duration::from_secs(2);
/// The icon when the listening app is unknown.
const MICROPHONE_ICON: &str = "audio-input-microphone";
/// Ask's icon, which has no desktop entry: the Otto mark, drawn here. Not a
/// theme name, so no theme icon stands in for it.
const ASK_ICON: &str = "otto-mark";
/// The mark's two dots: radius and centre to centre, in the top bar's
/// proportions, across the icon's width.
const MARK_DOT_RADIUS: f32 = ICON * 3.25 / 17.5;
const MARK_DOT_SPACING: f32 = ICON * 11.0 / 17.5;
/// The recording colour, as the top bar's microphone draws it.
const RECORDING: Color = Color::from_argb(0xFF, 0xFF, 0x45, 0x3A);
/// Bars in the pill: one per speech band.
const COMPACT_BARS: usize = 5;
/// The first line's height: icon, label, bars and cancel button.
const HEADER_H: f32 = 30.0;
const MINI_H: f32 = 28.0;
/// Lines of words the pill shows at most.
const MAX_LINES: usize = 2;
/// Space around the icon and the text.
const PAD: f32 = 8.0;
/// Between the icon and the words.
const ICON_GAP: f32 = 6.0;
/// The icon's side.
const ICON: f32 = HEADER_H - PAD * 2.0;
/// The widest the words get, before they wrap.
const TEXT_MAX_W: f32 = 260.0;
/// Space between the label and the bars, and between the bars and the
/// cancel button.
const BARS_PAD: f32 = 10.0;
/// The bars' height.
const BARS_H: f32 = HEADER_H - 14.0;
/// The cancel button's side.
const CANCEL: f32 = 18.0;
/// Baseline to baseline, for the words.
const LINE_H: f32 = 15.0;
/// How far the words tuck up under the first line.
const WORDS_TUCK: f32 = 4.0;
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
    /// A dictation couldn't start for want of a model, not yet shown.
    model_missing: bool,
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
        let model_missing = std::mem::take(&mut self.shared.lock().unwrap().model_missing);
        if model_missing {
            show_setup(state);
        }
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
        let title = if review.is_some() {
            otto_kit::t!("islands-dictation-sending").to_string()
        } else {
            otto_kit::t!("islands-dictation").to_string()
        };
        let body = match &review {
            Some(review) => review.text.clone(),
            None => words.trim().to_owned(),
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
                    activity.body = body;
                }
                self.activity_id = Some(id);
                self.bars = Bars::default();
                self.shared.lock().unwrap().pending.clear();
            }
            (true, Some(id)) => {
                // Another app can start a dictation while one runs.
                island.update_activity(id, &title, -1.0);
                if let Some(activity) = island.activities.iter_mut().find(|a| a.id == id) {
                    if activity.body != body {
                        activity.body = body;
                        island.dirty = true;
                    }
                }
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

    /// A tap, or Enter: sends a request to Ask that is held up, or else
    /// stops the dictation, and its app takes what was said.
    pub fn stop(&self) {
        let mut shared = self.shared.lock().unwrap();
        if let Some(review) = shared.review.take() {
            drop(shared);
            send_to_ask(&review.text);
            AppContext::request_wakeup();
            return;
        }
        let (session, connection) = (shared.status.session.clone(), shared.connection.clone());
        drop(shared);
        let (Some(session), Some(connection)) = (session, connection) else {
            return;
        };
        tokio::spawn(async move {
            if let Err(error) = otto_kit::dictation_status::stop(&connection, session).await {
                tracing::warn!(%error, "stopping dictation");
            }
        });
    }

    /// The cancel button, or Escape: drops a request to Ask that is held up,
    /// or else cancels the dictation, and nothing is typed or sent.
    pub fn cancel(&self) {
        let mut shared = self.shared.lock().unwrap();
        if shared.review.take().is_some() {
            tracing::info!("request to Ask dropped");
            drop(shared);
            AppContext::request_wakeup();
            return;
        }
        // Its final text, empty, has nothing to send.
        shared.ask_session = None;
        let (session, connection) = (shared.status.session.clone(), shared.connection.clone());
        drop(shared);
        let (Some(session), Some(connection)) = (session, connection) else {
            return;
        };
        tracing::info!("dictation cancelled from the island");
        tokio::spawn(async move {
            if let Err(error) = otto_kit::dictation_status::cancel(&connection, session).await {
                tracing::warn!(%error, "cancelling dictation");
            }
        });
    }

    /// Whether the island holds the keyboard: while a request to Ask is
    /// dictated or held up, nothing else has a field to take Escape.
    pub fn wants_keyboard(&self) -> bool {
        let shared = self.shared.lock().unwrap();
        shared.ask_session.is_some() || shared.review.is_some()
    }

    /// Whether the point `(x, y)`, from the island's top-left, is on the
    /// cancel button of an island `w` wide.
    pub fn is_on_cancel(mode: IslandMode, x: f32, y: f32, w: f32) -> bool {
        if mode == IslandMode::Mini {
            return false;
        }
        // A little slack around the button, as it is small.
        let (cx, cy) = cancel_center(w);
        (x - cx).abs() <= CANCEL && (y - cy).abs() <= HEADER_H / 2.0
    }

    /// Island size for each mode, from its label and words. It never opens:
    /// a tap stops it. Once there are words it takes their full width, so it
    /// doesn't twitch as they come.
    pub fn mode_size(mode: IslandMode, title: &str, words: &str) -> (f32, f32) {
        match mode {
            IslandMode::Mini => (MINI_H, MINI_H),
            IslandMode::Compact | IslandMode::Expanded => {
                let label_w = label_font().measure_str(title, None).0.ceil();
                let header_w =
                    text_x() + label_w + BARS_PAD + bars_width() + BARS_PAD + CANCEL + PAD;
                let lines = wrap(words, &words_font()).len();
                if lines == 0 {
                    return (header_w, HEADER_H);
                }
                (
                    header_w.max(text_x() + TEXT_MAX_W + PAD),
                    HEADER_H - WORDS_TUCK + LINE_H * lines as f32 + PAD,
                )
            }
        }
    }

    /// Where the island's centre goes in a row `bar_h` high: its first line
    /// sits where a one-line island would, and the words hang below it.
    pub fn center_y(bar_h: f32, h: f32) -> f32 {
        (bar_h - HEADER_H) / 2.0 + h / 2.0
    }

    /// The corner radius: the first line's, whatever the height.
    pub fn radius(h: f32) -> f32 {
        h.min(HEADER_H) / 2.0
    }

    /// Size and offset of the bars, relative to the island's top-left:
    /// (w, h, x, y).
    pub fn bars_layout(mode: IslandMode, w: f32, h: f32) -> (f32, f32, f32, f32) {
        match mode {
            IslandMode::Mini => (w, h, 0.0, 0.0),
            IslandMode::Compact | IslandMode::Expanded => {
                let _ = h;
                let bars_w = bars_width();
                let x = cancel_center(w).0 - CANCEL / 2.0 - BARS_PAD - bars_w;
                (bars_w, BARS_H, x, (HEADER_H - BARS_H) / 2.0)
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

/// Draws everything but the bars: the app's icon, the label and the cancel
/// button on the first line, and the words under them.
pub fn draw_without_bars(
    canvas: &Canvas,
    mode: IslandMode,
    icon: &str,
    title: &str,
    words: &str,
    w: f32,
) {
    if mode == IslandMode::Mini {
        // The bars are all a mini island shows.
        return;
    }
    draw_icon(canvas, icon);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    paint.set_color(Color::from_argb(0xB3, 0xFF, 0xFF, 0xFF));
    let label = label_font();
    let (_, bounds) = label.measure_str(title, None);
    let baseline = HEADER_H / 2.0 - bounds.center_y();
    canvas.draw_str(title, (text_x(), baseline), &label, &paint);

    draw_cancel(canvas, cancel_center(w));

    paint.set_color(Color::WHITE);
    let font = words_font();
    for (i, line) in wrap(words, &font).iter().enumerate() {
        let baseline = HEADER_H - WORDS_TUCK + LINE_H * (i as f32 + 1.0) - 4.0;
        canvas.draw_str(line, (text_x(), baseline), &font, &paint);
    }
}

/// The app's icon at the start of the first line; Ask's is the Otto mark,
/// in white.
fn draw_icon(canvas: &Canvas, icon: &str) {
    let (x, y) = (PAD, (HEADER_H - ICON) / 2.0);
    if icon != ASK_ICON {
        crate::renderer::draw_app_icon(canvas, icon, x, y, ICON);
        return;
    }
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(Color::WHITE);
    let (cx, cy) = (x + ICON / 2.0, y + ICON / 2.0);
    for dx in [-MARK_DOT_SPACING / 2.0, MARK_DOT_SPACING / 2.0] {
        canvas.draw_circle((cx + dx, cy), MARK_DOT_RADIUS, &paint);
    }
}

/// A round button with a cross, centred on `(cx, cy)`.
fn draw_cancel(canvas: &Canvas, (cx, cy): (f32, f32)) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(Color::from_argb(0x40, 0xFF, 0xFF, 0xFF));
    canvas.draw_circle((cx, cy), CANCEL / 2.0, &paint);
    paint.set_color(Color::WHITE);
    paint.set_style(otto_kit::skia::PaintStyle::Stroke);
    paint.set_stroke_width(1.5);
    paint.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    let arm = CANCEL * 0.18;
    canvas.draw_line((cx - arm, cy - arm), (cx + arm, cy + arm), &paint);
    canvas.draw_line((cx - arm, cy + arm), (cx + arm, cy - arm), &paint);
}

/// The cancel button's centre, from the island's top-left.
fn cancel_center(w: f32) -> (f32, f32) {
    (w - PAD - CANCEL / 2.0, HEADER_H / 2.0)
}

fn label_font() -> Font {
    TextStyle {
        family: "Inter",
        weight: 600,
        size: 11.0,
    }
    .font()
}

fn words_font() -> Font {
    TextStyle {
        family: "Inter",
        weight: 500,
        size: 12.0,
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

fn icon(status: &Status) -> String {
    if status.app == ASK_APP {
        return ASK_ICON.to_owned();
    }
    otto_kit::desktop_entry::lookup_app(&status.app)
        .and_then(|app| app.icon_name)
        .unwrap_or_else(|| MICROPHONE_ICON.to_owned())
}

/// Puts up the card that asks for a model, once: a second failed start
/// while it is up keeps the one there.
fn show_setup(state: &SharedState) {
    let mut island = state.lock().unwrap();
    if island.activities.iter().any(|a| a.app_id == SETUP_APP_ID) {
        return;
    }
    let id = island.create_activity(
        SETUP_APP_ID.to_owned(),
        otto_kit::t!("islands-dictation-needs-model").to_string(),
        MICROPHONE_ICON.to_owned(),
        None,
        SETUP_TIMEOUT_MS,
        crate::activity::Priority::Normal,
        false,
        false,
    );
    if let Some(activity) = island.activities.iter_mut().find(|a| a.id == id) {
        activity.source = crate::activity::ActivitySource::Internal;
        activity.body = otto_kit::t!("islands-dictation-needs-model-body").to_string();
    }
}

/// A tap on the card that asks for a model: Settings, on Dictation.
pub fn open_dictation_settings() {
    tracing::info!("opening Settings on Dictation");
    let spawned = std::process::Command::new("otto-settings")
        .args(["--pane", "microphone"])
        .spawn();
    match spawned {
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
        }
        Err(error) => tracing::warn!(%error, "could not open Settings"),
    }
}

/// Starts an Ask session with `text`, in the launcher.
fn send_to_ask(text: &str) {
    tracing::info!(chars = text.chars().count(), "request to Ask sent");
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
    let shared_for_status = Arc::clone(&shared);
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
                } else if let Some(ended) = shared.ask_session.clone() {
                    // Its `Finished` comes first and clears it; when otto-stt
                    // went away mid-dictation none comes, and the island
                    // mustn't hold the keyboard with nothing on screen.
                    let shared = Arc::clone(&shared_for_status);
                    tokio::spawn(async move {
                        tokio::time::sleep(FINISHED_GRACE).await;
                        let mut shared = shared.lock().unwrap();
                        if shared.ask_session.as_deref() == Some(ended.as_str()) {
                            tracing::warn!("dictation to Ask ended without its text");
                            shared.ask_session = None;
                            drop(shared);
                            AppContext::request_wakeup();
                        }
                    });
                }
            }
            shared.status = status;
            drop(shared);
            AppContext::request_wakeup();
        }
    });
    let missing = otto_kit::dictation_status::watch_model_missing(&connection, |id| {
        tracing::info!(model = %id, "dictation needs a model");
        shared.lock().unwrap().model_missing = true;
        AppContext::request_wakeup();
    });
    tokio::try_join!(status, levels, words, finished, missing)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_words_are_one_line() {
        assert!(wrap("", &words_font()).is_empty());
        assert_eq!(wrap("hello there", &words_font()), ["hello there"]);
    }

    #[test]
    fn long_words_keep_the_last_two_lines() {
        let words = "and then we went down to the harbour to watch the boats come in ".repeat(6);
        let font = words_font();
        let lines = wrap(words.trim(), &font);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with('…'));
        assert!(words.trim().ends_with(lines[1].as_str()));
        for line in &lines {
            assert!(font.measure_str(line, None).0 <= TEXT_MAX_W);
        }
    }
}
