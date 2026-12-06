//! Speech into a text field, through otto-stt.
//!
//! A [`Dictation`] asks otto-stt (`org.otto.Dictation1`) to listen. The words
//! its model commits are typed into the [`TextInput`] at its caret as they
//! come; the words after them are drawn dimmed, and an equaliser moving with
//! your voice stands in for the caret. When you stop, otto-stt's final,
//! cleaned-up text replaces what was typed if the two differ.
//!
//! The field only draws; the app decides which keys start, stop and cancel a
//! dictation, and keeps calling [`Dictation::update`] while one runs.
//!
//! ```ignore
//! // A key starts it...
//! self.dictation = Some(Dictation::start(&mut self.input));
//! // ...every frame, and when its poll fd wakes...
//! if let Some(dictation) = self.dictation.as_mut() {
//!     if dictation.update(&mut self.input) == Status::Done {
//!         self.dictation = None;
//!     }
//! }
//! ```

// Rust guideline compliant 2026-02-21

mod bars;
mod service;
mod vocabulary;

use std::io::{ErrorKind, Read};
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::Duration;

pub use bars::Bars;
pub use service::{App, Client, Heard};
pub use vocabulary::Vocabulary;

use crate::components::text_input::{DictationMark, KeyMods, TextInput, TextInputKey};

/// How often the equaliser moves while listening (~24 fps): otto-stt sends
/// its levels about this often.
pub const FRAME: Duration = Duration::from_millis(42);
/// Most names given to otto-stt as custom words.
const MAX_NAMES: usize = 100;
/// What `language` says to let the model detect the language.
const AUTO: &str = "auto";

/// Where a dictation is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Hearing you.
    Listening,
    /// Stopped; the last words are on their way.
    Finishing,
    /// Everything is typed; the field is back to itself.
    Done,
}

/// The language to dictate in, read as each dictation starts so a change
/// made in Settings applies to the next one: `OTTO_DICTATE_LANGUAGE`, else
/// `language` in `$XDG_CONFIG_HOME/otto/dictation.toml`, else the language
/// the locale names (see [`crate::i18n::env_language`]), else `auto`. An ISO
/// 639-1 code, or `auto` to let the model work it out.
pub fn language() -> String {
    let file = crate::xdg::otto_config_file("dictation.toml")
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| language_in(&text));
    resolve_language(
        std::env::var("OTTO_DICTATE_LANGUAGE").ok(),
        file,
        crate::i18n::env_language(),
    )
}

/// The `language` key of a `dictation.toml`. A file that does not parse
/// sets nothing: dictation still works on the defaults.
fn language_in(text: &str) -> Option<String> {
    let table = text.parse::<toml::Table>().ok()?;
    let language = table.get("language")?.as_str()?.trim();
    (!language.is_empty()).then(|| language.to_owned())
}

fn resolve_language(env: Option<String>, file: Option<String>, locale: Option<String>) -> String {
    env.filter(|language| !language.is_empty())
        .or(file)
        .or(locale)
        .unwrap_or_else(|| AUTO.into())
}

/// One dictation into one field, from start to its last words.
pub struct Dictation {
    bars: Bars,
    wake: UnixStream,
    wake_tx: Arc<UnixStream>,
    /// Where the dictated text starts in the field, and how many bytes of it
    /// were typed so far.
    start: usize,
    typed: usize,
    /// Everything typed so far, for the log.
    heard: String,
    tentative: String,
    status: Status,
    vocabulary: Vocabulary,
    language: String,
    /// otto-stt's dictation, from the first update until it finishes.
    client: Option<Client>,
    /// The part of otto-stt's settled text already typed.
    settled: String,
    /// The desktop id of the app the text goes to, for otto-stt to show.
    app: String,
}

impl Dictation {
    /// Start dictating into `input`, at its caret. A selection is replaced,
    /// as typing would. otto-stt is asked to listen at the first
    /// [`Self::update`], so the vocabulary and the app can be set first.
    ///
    /// # Panics
    ///
    /// When the wake-up socket cannot be made.
    pub fn start(input: &mut TextInput) -> Self {
        input.state.delete_selection();
        let (wake, wake_tx) = UnixStream::pair().expect("cannot create a wake-up socket");
        let _ = wake.set_nonblocking(true);
        let _ = wake_tx.set_nonblocking(true);
        let dictation = Self {
            bars: Bars::default(),
            wake,
            wake_tx: Arc::new(wake_tx),
            start: input.state.caret(),
            typed: 0,
            heard: String::new(),
            tentative: String::new(),
            status: Status::Listening,
            vocabulary: Vocabulary::default(),
            language: language(),
            client: None,
            settled: String::new(),
            app: own_app_id(),
        };
        dictation.mark(input);
        tracing::info!("dictation started");
        dictation
    }

    /// Names the field expects, such as the items a list offers: otto-stt
    /// writes what it hears close to one as it. Set it before the first
    /// [`Self::update`]: otto-stt is given the names when it starts.
    pub fn set_vocabulary(&mut self, vocabulary: Vocabulary) {
        tracing::info!(
            names = vocabulary.names(MAX_NAMES).len(),
            "dictation vocabulary"
        );
        self.vocabulary = vocabulary;
    }

    /// The desktop id of the app the text goes to, when it isn't this one:
    /// an input method types into another app. Set it before the first
    /// [`Self::update`].
    pub fn set_app(&mut self, app_id: impl Into<String>) {
        self.app = app_id.into();
    }

    /// The socket that becomes readable when otto-stt says something.
    pub fn poll_fd(&self) -> RawFd {
        self.wake.as_raw_fd()
    }

    /// Where the dictation is.
    pub fn status(&self) -> Status {
        self.status
    }

    /// Type in, show and draw what otto-stt sent since the last update.
    /// Never blocks. Call it when [`Self::poll_fd`] wakes, and every
    /// [`FRAME`] while it isn't [`Status::Done`].
    pub fn update(&mut self, input: &mut TextInput) -> Status {
        self.drain_wake();
        if self.status != Status::Done {
            let heard: Vec<Heard> = self.client().heard.try_iter().collect();
            for heard in heard {
                self.on_heard(heard, input);
            }
        }
        if self.status != Status::Done {
            self.mark(input);
        }
        self.status
    }

    /// Stop listening. otto-stt's final text follows; [`Self::update`]
    /// reports [`Status::Done`] once it is typed.
    pub fn stop(&mut self) {
        if self.status == Status::Listening {
            self.status = Status::Finishing;
            self.client().stop();
            tracing::info!("dictation stopped");
        }
    }

    /// Stop and take out everything this dictation typed.
    pub fn cancel(mut self, input: &mut TextInput) {
        tracing::info!("dictation cancelled");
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
                self.language.clone(),
                self.vocabulary.names(MAX_NAMES),
                App::Id(self.app.clone()),
                false, // the words are typed into the field
                self.wake_tx.clone(),
            )
        })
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
        tracing::info!(chars = self.heard.chars().count(), "dictation done");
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::text_input::TextInputStyle;

    fn field(value: &str) -> TextInput {
        let mut input = TextInput::new(value, TextInputStyle::default());
        input.state.set_focused(true);
        input.state.set_caret(value.len(), false);
        input
    }

    /// A dictation into otto-stt that hasn't reached the bus.
    fn dictate_service(input: &mut TextInput) -> Dictation {
        Dictation::start(input)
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
    fn cancelling_takes_out_only_what_was_dictated() {
        let mut input = field("Keep this");
        let mut dictation = dictate_service(&mut input);
        dictation.on_heard(words("and not this", ""), &mut input);
        assert_eq!(input.value(), "Keep this and not this");
        dictation.cancel(&mut input);
        assert_eq!(input.value(), "Keep this");
        assert_eq!(input.state.caret(), "Keep this".len());
        assert!(input.state.dictation.is_none());
    }

    #[test]
    fn the_language_is_the_environments_then_the_files_then_the_locales() {
        let it = || Some("it".to_string());
        assert_eq!(resolve_language(Some("de".into()), it(), it()), "de");
        assert_eq!(resolve_language(None, it(), Some("fr".into())), "it");
        assert_eq!(resolve_language(Some(String::new()), None, it()), "it");
        assert_eq!(resolve_language(None, None, None), "auto");
        assert_eq!(
            language_in("language = \"es\"\nmodel = \"x\"").as_deref(),
            Some("es")
        );
        assert_eq!(language_in("language = "), None);
    }
}
