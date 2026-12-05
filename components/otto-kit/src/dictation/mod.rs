//! Speech into a text field.
//!
//! A [`Dictation`] listens to the microphone and sends what it hears to a
//! speech-to-text [`Engine`] twice a second. Words two passes agree on are
//! settled and typed into the [`TextInput`] at its caret; the words after them
//! are drawn dimmed, and an equaliser moving with your voice stands in for
//! the caret. Stopping sends the whole clip once more and types what is left.
//!
//! With [`Recogniser::OttoStt`], otto-stt does the listening instead: the
//! words its model commits are typed as they come, the rest are drawn dimmed,
//! and its final text replaces what was typed when you stop.
//!
//! The field only draws; the app decides which keys start, stop and cancel a
//! dictation, and keeps calling [`Dictation::update`] while one runs.
//!
//! ```ignore
//! // A key starts it...
//! self.dictation = Some(Dictation::start(Engine::from_config(), &mut self.input));
//! // ...every frame, and when its poll fd wakes...
//! if let Some(dictation) = self.dictation.as_mut() {
//!     if dictation.update(&mut self.input) == Status::Done {
//!         self.dictation = None;
//!     }
//! }
//! ```

// Rust guideline compliant 2026-02-21

mod agreement;
mod bars;
mod capture;
mod engine;
mod service;
mod vocabulary;

use std::io::{ErrorKind, Read, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};

pub use agreement::{is_marker, Agreement, Update, Word};
pub use bars::{Bars, WINDOW};
pub use capture::{Capture, SAMPLE_RATE};
pub use engine::{Engine, Recogniser, TranscribeError};
pub use vocabulary::Vocabulary;

use crate::components::text_input::{DictationMark, KeyMods, TextInput, TextInputKey};
pub use service::{App, Client, Heard};

/// How often the equaliser moves while listening (~24 fps). An app keeps
/// calling [`Dictation::update`] at least this often.
pub const FRAME: Duration = Duration::from_millis(42);
/// How often a pass is sent while you speak.
const PASS_EVERY: Duration = Duration::from_millis(500);
/// Shortest clip worth sending: half a second.
const MIN_SAMPLES: usize = SAMPLE_RATE as usize / 2;
/// Once the buffer is longer than this, it is cut at the last settled word.
/// Shorter buffers keep the settled words as context for the engine.
const TRIM_AFTER: usize = SAMPLE_RATE as usize * 6;
/// Characters of already settled text sent as the prompt of each pass.
const PROMPT_CHARS: usize = 200;
/// Most names sent as hotwords with each pass.
const MAX_HOTWORDS: usize = 100;

/// Where a dictation is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Hearing you.
    Listening,
    /// Stopped; the last pass is on its way.
    Finishing,
    /// Everything is typed; the field is back to itself.
    Done,
}

/// A pass that came back from the engine.
struct Recognised {
    /// Which buffer it covered; a pass over a buffer since replaced is dropped.
    generation: u64,
    is_final: bool,
    words: Result<Vec<Word>, String>,
}

/// One dictation into one field, from start to its last words.
pub struct Dictation {
    engine: Engine,
    /// `None` once stopped.
    capture: Option<Capture>,
    in_flight: bool,
    last_sent: Instant,
    last_frame: Instant,
    agreement: Agreement,
    bars: Bars,
    /// Bumped whenever the buffer is replaced, so older passes are dropped.
    generation: u64,
    results: mpsc::Receiver<Recognised>,
    results_tx: mpsc::Sender<Recognised>,
    wake: UnixStream,
    wake_tx: Arc<UnixStream>,
    /// Where the dictated text starts in the field, and how many bytes of it
    /// were typed so far.
    start: usize,
    typed: usize,
    /// Everything settled so far, as context for the engine.
    heard: String,
    tentative: String,
    status: Status,
    vocabulary: Vocabulary,
    /// otto-stt's dictation, from the first update until it finishes.
    client: Option<Client>,
    /// The part of otto-stt's settled text already typed.
    settled: String,
    /// The desktop id of the app the text goes to, for otto-stt to show.
    app: String,
}

impl Dictation {
    /// Start listening into `input`, at its caret. A selection is replaced,
    /// as typing would.
    ///
    /// With `OTTO_DICTATE_WAV` set, that file (16 kHz mono 16-bit) plays in
    /// place of the microphone.
    ///
    /// # Panics
    ///
    /// When the wake-up socket cannot be made.
    pub fn start(engine: Engine, input: &mut TextInput) -> Self {
        if engine.recogniser == Recogniser::OttoStt {
            // otto-stt captures the microphone itself (OTTO_STT_WAV plays a
            // file in its place).
            return Self::with_capture(engine, None, input);
        }
        let capture = std::env::var_os("OTTO_DICTATE_WAV")
            .and_then(|path| {
                Capture::from_wav(path.as_ref())
                    .inspect_err(|err| tracing::warn!(%err, "cannot read OTTO_DICTATE_WAV"))
                    .ok()
            })
            .unwrap_or_else(Capture::start);
        Self::with_capture(engine, Some(capture), input)
    }

    fn with_capture(engine: Engine, capture: Option<Capture>, input: &mut TextInput) -> Self {
        input.state.delete_selection();
        let (wake, wake_tx) = UnixStream::pair().expect("cannot create a wake-up socket");
        let _ = wake.set_nonblocking(true);
        let _ = wake_tx.set_nonblocking(true);
        let (results_tx, results) = mpsc::channel();
        let dictation = Self {
            engine,
            capture,
            in_flight: false,
            last_sent: Instant::now(),
            last_frame: Instant::now(),
            agreement: Agreement::default(),
            bars: Bars::default(),
            generation: 0,
            results,
            results_tx,
            wake,
            wake_tx: Arc::new(wake_tx),
            start: input.state.caret(),
            typed: 0,
            heard: String::new(),
            tentative: String::new(),
            status: Status::Listening,
            vocabulary: Vocabulary::default(),
            client: None,
            settled: String::new(),
            app: own_app_id(),
        };
        dictation.mark(input);
        tracing::info!("dictation started");
        dictation
    }

    /// Names the field expects, such as the items a list offers: what is
    /// heard close to one is written as it, and an engine that takes a
    /// prompt is told about them. Set it before the first
    /// [`Self::update`]: otto-stt is given the names when it starts.
    pub fn set_vocabulary(&mut self, vocabulary: Vocabulary) {
        tracing::info!(hotwords = %vocabulary.hotwords(MAX_HOTWORDS), "dictation vocabulary");
        self.vocabulary = vocabulary;
    }

    /// The desktop id of the app the text goes to, when it isn't this one:
    /// an input method types into another app. Set it before the first
    /// [`Self::update`].
    pub fn set_app(&mut self, app_id: impl Into<String>) {
        self.app = app_id.into();
    }

    /// The socket that becomes readable when a pass comes back.
    pub fn poll_fd(&self) -> RawFd {
        self.wake.as_raw_fd()
    }

    /// Where the dictation is.
    pub fn status(&self) -> Status {
        self.status
    }

    /// Move the equaliser, send a pass when one is due and type in what came
    /// back. Never blocks. Call it every [`FRAME`] while it isn't
    /// [`Status::Done`], and when [`Self::poll_fd`] wakes.
    pub fn update(&mut self, input: &mut TextInput) -> Status {
        self.drain_wake();
        while let Ok(result) = self.results.try_recv() {
            self.on_recognised(result, input);
        }
        if self.engine.recogniser == Recogniser::OttoStt {
            self.update_service(input);
        }
        if self.status == Status::Done {
            return Status::Done;
        }
        if self.last_frame.elapsed() >= FRAME {
            self.last_frame = Instant::now();
            if let Some(capture) = self.capture.as_ref() {
                self.bars.step(&capture.tail(WINDOW));
            }
        }
        let due = self
            .capture
            .as_ref()
            .is_some_and(|c| c.len() >= MIN_SAMPLES)
            && !self.in_flight
            && self.last_sent.elapsed() >= PASS_EVERY;
        if due {
            self.in_flight = true;
            self.last_sent = Instant::now();
            let samples = self
                .capture
                .as_ref()
                .map(Capture::samples)
                .unwrap_or_default();
            self.send(samples, false);
        }
        self.mark(input);
        self.status
    }

    /// Stop listening. The last pass types in what is left; [`Self::update`]
    /// reports [`Status::Done`] once it has.
    pub fn stop(&mut self) {
        if self.engine.recogniser == Recogniser::OttoStt {
            if self.status == Status::Listening {
                self.status = Status::Finishing;
                self.client().stop();
                tracing::info!("dictation stopped");
            }
            return;
        }
        let Some(capture) = self.capture.take() else {
            return;
        };
        tracing::info!(
            seconds = capture.len() as f32 / SAMPLE_RATE as f32,
            "dictation stopped"
        );
        self.status = Status::Finishing;
        self.in_flight = true;
        // A pass still in flight covers a buffer the final one supersedes.
        self.generation += 1;
        self.send(capture.samples(), true);
    }

    /// Stop and take out everything this dictation typed.
    pub fn cancel(mut self, input: &mut TextInput) {
        tracing::info!("dictation cancelled");
        self.capture = None;
        if let Some(client) = self.client.take() {
            client.cancel();
        }
        self.remove_dictated(input);
        input.state.dictation = None;
    }

    /// Take out everything this dictation typed, leaving the caret where it
    /// started.
    fn remove_dictated(&mut self, input: &mut TextInput) {
        let end = (self.start + self.typed).min(input.state.value().len());
        if self.start < end {
            input.state.select_range(self.start..end);
            input.state.delete_selection();
        }
        self.typed = 0;
        input.set_value(input.value().to_string());
        input
            .state
            .set_caret(self.start.min(input.value().len()), false);
    }

    /// otto-stt's dictation, started on first use so it gets the vocabulary
    /// set after [`Self::start`].
    fn client(&mut self) -> &Client {
        self.client.get_or_insert_with(|| {
            Client::start(
                self.engine.language.clone(),
                self.vocabulary.names(MAX_HOTWORDS),
                App::Id(self.app.clone()),
                self.wake_tx.clone(),
            )
        })
    }

    /// Type in, show and draw what otto-stt sent since the last update.
    fn update_service(&mut self, input: &mut TextInput) {
        if self.status == Status::Done {
            return;
        }
        let heard: Vec<Heard> = self.client().heard.try_iter().collect();
        for heard in heard {
            self.on_heard(heard, input);
        }
    }

    fn on_heard(&mut self, heard: Heard, input: &mut TextInput) {
        {
            match heard {
                Heard::Words { settled, tentative } => {
                    self.type_settled(settled, input);
                    let tentative = tentative.trim();
                    let glued = tentative.starts_with(|c: char| c.is_ascii_punctuation());
                    self.tentative = if tentative.is_empty() || glued || !needs_space(input) {
                        tentative.to_owned()
                    } else {
                        format!(" {tentative}")
                    };
                }
                Heard::Levels(db) => {
                    if self.status == Status::Listening {
                        self.bars.step_levels(&db);
                    }
                }
                Heard::Finished(text) => {
                    self.type_final(&text, input);
                    self.finish(input);
                }
                Heard::Failed(error) => {
                    tracing::warn!(%error, "dictation failed");
                    self.finish(input);
                }
            }
        }
    }

    /// Type what otto-stt's `settled` text adds to what was typed. Settled
    /// text only grows; should it ever not, the final text puts it right.
    fn type_settled(&mut self, settled: String, input: &mut TextInput) {
        let Some(added) = settled.strip_prefix(self.settled.as_str()) else {
            tracing::debug!(%settled, typed = %self.settled, "settled text changed");
            return;
        };
        // A piece that starts a word: the first one, or one after a space.
        let new_word = self.settled.is_empty() || added.starts_with(char::is_whitespace);
        let body = added.trim_start();
        let glued = body.starts_with(|c: char| c.is_ascii_punctuation());
        let text = if new_word && !glued && needs_space(input) {
            format!(" {body}")
        } else {
            body.to_owned()
        };
        self.settled = settled;
        self.type_text(text, input);
    }

    /// Put otto-stt's final, cleaned-up `text` in place of what was typed
    /// while listening, unless they are the same.
    fn type_final(&mut self, text: &str, input: &mut TextInput) {
        let end = (self.start + self.typed).min(input.value().len());
        let typed = input.value().get(self.start..end).unwrap_or_default();
        if typed.trim() == text.trim() {
            return;
        }
        self.remove_dictated(input);
        self.heard.clear();
        let glued = text.starts_with(|c: char| c.is_ascii_punctuation());
        let text = if !text.is_empty() && !glued && needs_space(input) {
            format!(" {text}")
        } else {
            text.to_owned()
        };
        self.type_text(text, input);
    }

    fn finish(&mut self, input: &mut TextInput) {
        self.client = None;
        self.tentative.clear();
        self.status = Status::Done;
        input.state.dictation = None;
        tracing::info!(text = %self.heard, "dictation done");
    }

    /// Show what is pending and the equaliser at the caret, or nothing once
    /// done.
    fn mark(&self, input: &mut TextInput) {
        input.state.dictation = (self.status != Status::Done).then(|| DictationMark {
            pending: self.tentative.clone(),
            levels: if self.status == Status::Listening {
                self.bars.levels().to_vec()
            } else {
                // Stopped: the bars rest while the last words arrive.
                vec![0.1; self.bars.levels().len()]
            },
        });
    }

    fn on_recognised(&mut self, result: Recognised, input: &mut TextInput) {
        if result.generation != self.generation {
            return;
        }
        self.in_flight = false;
        let words = result.words.unwrap_or_else(|error| {
            tracing::warn!(%error, "transcription failed");
            Vec::new()
        });
        if result.is_final {
            let rest = self.agreement.finish(words);
            self.type_in(&rest, input);
            self.tentative.clear();
            self.status = Status::Done;
            input.state.dictation = None;
            tracing::info!(text = %self.heard, "dictation done");
            return;
        }
        let update = self.agreement.step(words);
        self.type_in(&update.settled, input);
        self.tentative = self.vocabulary.correct(&join(
            &update.tentative,
            needs_space(input) || !update.settled.is_empty(),
        ));

        // Cut the audio at the last settled word once the buffer is long, so
        // passes stay short however long you talk.
        let cut = self.agreement.settled_end();
        if let Some(capture) = self.capture.as_ref() {
            if capture.len() > TRIM_AFTER && cut > 0.0 {
                capture.trim((cut * SAMPLE_RATE as f32) as usize);
                self.agreement.trimmed(cut);
            }
        }
    }

    /// Type settled `words` at the caret.
    fn type_in(&mut self, words: &[Word], input: &mut TextInput) {
        let text = self.vocabulary.correct(&join(words, needs_space(input)));
        self.type_text(text, input);
    }

    /// Type `text` at the caret, as dictated.
    fn type_text(&mut self, text: String, input: &mut TextInput) {
        if text.is_empty() {
            return;
        }
        let before = input.value().len();
        input.on_key(TextInputKey::Text(text.clone()), KeyMods::default());
        self.typed += input.value().len().saturating_sub(before);
        self.heard.push_str(&text);
    }

    /// Transcribe `samples` on a thread of its own.
    fn send(&self, samples: Vec<f32>, is_final: bool) {
        let engine = self.engine.clone();
        let results = self.results_tx.clone();
        let wake = self.wake_tx.clone();
        let generation = self.generation;
        let prompt = prompt(&self.vocabulary, &self.heard);
        let hotwords = self.vocabulary.hotwords(MAX_HOTWORDS);
        thread::spawn(move || {
            let words = if samples.len() < MIN_SAMPLES {
                Ok(Vec::new())
            } else {
                engine
                    .transcribe(&samples, &prompt, &hotwords)
                    .map_err(|e| e.to_string())
            };
            if results
                .send(Recognised {
                    generation,
                    is_final,
                    words,
                })
                .is_ok()
            {
                // A full socket already has a wake-up in it.
                let _ = (&*wake).write(&[1]);
            }
        });
    }

    fn drain_wake(&mut self) {
        let mut buffer = [0u8; 64];
        loop {
            match self.wake.read(&mut buffer) {
                Ok(0) => break,
                Ok(_) => continue,
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
    }
}

/// This app's desktop id: Otto's apps are installed under their program's
/// name.
fn own_app_id() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_default()
}

/// Whether the character before the caret is not a space, so what is typed
/// next needs one in front.
fn needs_space(input: &TextInput) -> bool {
    input.value()[..input.state.caret()]
        .chars()
        .next_back()
        .is_some_and(|c| !c.is_whitespace())
}

/// `words` as text, with a space in front when it follows other text, unless
/// it starts with punctuation.
pub fn join(words: &[Word], after_text: bool) -> String {
    let raw: String = words.iter().map(|w| w.text.as_str()).collect();
    let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let glued = text.starts_with(|c: char| c.is_ascii_punctuation());
    if after_text && !glued && !text.is_empty() {
        format!(" {text}")
    } else {
        text
    }
}

/// Context for the engine: the names expected, then the end of what was
/// settled.
fn prompt(vocabulary: &Vocabulary, heard: &str) -> String {
    let start = heard
        .char_indices()
        .rev()
        .nth(PROMPT_CHARS)
        .map_or(0, |(i, _)| i);
    let said = heard[start..].trim();
    let names = vocabulary.prompt(PROMPT_CHARS);
    match (names.is_empty(), said.is_empty()) {
        (true, _) => said.to_string(),
        (false, true) => format!("{names}."),
        (false, false) => format!("{names}. {said}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::text_input::TextInputStyle;

    fn word(text: &str) -> Word {
        Word {
            text: text.into(),
            start: 0.0,
            end: 0.0,
        }
    }

    /// A dictation that hears nothing: no microphone in tests.
    fn dictate(input: &mut TextInput) -> Dictation {
        Dictation::with_capture(Engine::from_env(), Some(Capture::silent()), input)
    }

    fn field(value: &str) -> TextInput {
        let mut input = TextInput::new(value, TextInputStyle::default());
        input.state.set_focused(true);
        input.state.set_caret(value.len(), false);
        input
    }

    /// A dictation into otto-stt that hasn't reached the bus.
    fn dictate_service(input: &mut TextInput) -> Dictation {
        let engine = Engine {
            recogniser: Recogniser::OttoStt,
            ..Engine::from_env()
        };
        Dictation::with_capture(engine, None, input)
    }

    fn words(settled: &str, tentative: &str) -> Heard {
        Heard::Words {
            settled: settled.into(),
            tentative: tentative.into(),
        }
    }

    #[test]
    fn otto_stt_settled_text_is_typed_as_it_grows() {
        let mut input = field("Note:");
        let mut dictation = dictate_service(&mut input);
        dictation.on_heard(words("Remind", " me"), &mut input);
        assert_eq!(input.value(), "Note: Remind");
        assert_eq!(dictation.tentative, " me");
        dictation.on_heard(words("Remind me to go shop", ""), &mut input);
        dictation.on_heard(words("Remind me to go shopping.", ""), &mut input);
        assert_eq!(input.value(), "Note: Remind me to go shopping.");
    }

    #[test]
    fn otto_stt_final_text_replaces_what_was_typed() {
        let mut input = field("");
        let mut dictation = dictate_service(&mut input);
        dictation.on_heard(words("Um, so I I think", ""), &mut input);
        dictation.on_heard(Heard::Finished("So I think".into()), &mut input);
        assert_eq!(input.value(), "So I think");
        assert_eq!(dictation.status(), Status::Done);
    }

    #[test]
    fn otto_stt_failure_keeps_what_was_typed() {
        let mut input = field("");
        let mut dictation = dictate_service(&mut input);
        dictation.on_heard(words("Hello", ""), &mut input);
        dictation.on_heard(Heard::Failed("no model".into()), &mut input);
        assert_eq!(input.value(), "Hello");
        assert_eq!(dictation.status(), Status::Done);
    }

    #[test]
    fn words_join_with_single_spaces_and_hug_punctuation() {
        assert_eq!(
            join(&[word(" Hello"), word(" world")], false),
            "Hello world"
        );
        assert_eq!(join(&[word(" again")], true), " again");
        assert_eq!(join(&[word(","), word(" then")], true), ", then");
        assert_eq!(join(&[], true), "");
    }

    #[test]
    fn settled_words_are_typed_at_the_caret_with_a_space_after_text() {
        let mut input = field("Ask");
        let mut dictation = dictate(&mut input);
        dictation.type_in(&[word(" about"), word(" this")], &mut input);
        assert_eq!(input.value(), "Ask about this");
        assert!(
            input.state.dictation.is_some(),
            "the mark stays while listening"
        );
    }

    #[test]
    fn heard_names_are_typed_as_the_vocabulary_writes_them() {
        let mut input = field("");
        let mut dictation = dictate(&mut input);
        dictation.set_vocabulary(Vocabulary::new(["Ghostty", "Firefox"]));
        dictation.type_in(&[word(" ghost"), word(" tea")], &mut input);
        assert_eq!(input.value(), "Ghostty");
        assert_eq!(
            prompt(&dictation.vocabulary, &dictation.heard),
            "Ghostty, Firefox. Ghostty"
        );
    }

    #[test]
    fn cancelling_takes_out_only_what_was_dictated() {
        let mut input = field("Keep this");
        let mut dictation = dictate(&mut input);
        dictation.type_in(&[word(" and"), word(" not"), word(" this")], &mut input);
        assert_eq!(input.value(), "Keep this and not this");
        dictation.cancel(&mut input);
        assert_eq!(input.value(), "Keep this");
        assert_eq!(input.state.caret(), "Keep this".len());
        assert!(input.state.dictation.is_none());
    }

    #[test]
    fn the_last_pass_types_the_rest_and_ends() {
        let mut input = field("");
        let mut dictation = dictate(&mut input);
        dictation.status = Status::Finishing;
        let generation = dictation.generation;
        dictation.on_recognised(
            Recognised {
                generation,
                is_final: true,
                words: Ok(vec![word(" Hello"), word(" there.")]),
            },
            &mut input,
        );
        assert_eq!(input.value(), "Hello there.");
        assert_eq!(dictation.status(), Status::Done);
        assert!(input.state.dictation.is_none());
    }
}
