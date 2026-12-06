//! `org.otto.Dictation1`: speech to text, live while you speak.
//!
//! Served by otto-stt (`components/otto-stt/src/service.rs`). `Start` gives a
//! session object; its `Words`, `Levels` and `Finished` signals follow that
//! one dictation, and the manager's properties follow whichever is current.
//! The manager also lists, downloads and removes the speech models.

use std::collections::HashMap;

use zbus::zvariant::{OwnedObjectPath, Value};

/// The well-known bus name.
pub const SERVICE: &str = "org.otto.Dictation";
/// The manager's object path.
pub const PATH: &str = "/org/otto/Dictation";

/// A model in `ListModels`: id, name, description, languages (ISO 639-1),
/// size in bytes, and whether it is downloaded.
pub type WireModel = (String, String, String, Vec<String>, u64, bool);

#[zbus::proxy(
    interface = "org.otto.Dictation1",
    default_service = "org.otto.Dictation",
    default_path = "/org/otto/Dictation"
)]
pub trait Dictation {
    /// Start listening; answers the session's path. Options: `vocabulary`
    /// (`as`, most important first), `language` (`s`, an ISO 639-1 code or
    /// `auto`), `app` (`s`, the desktop id of the app the text goes to),
    /// `island` (`b`, the island shows the words, as the app has nowhere to)
    /// and `stop_after_silence` (`u`, the pause after speech that stops it,
    /// in ms; 0 never stops, 2000 by default). A dictation already running
    /// ends with its text so far.
    fn start(&self, options: HashMap<&str, Value<'_>>) -> zbus::Result<OwnedObjectPath>;

    /// `idle`, `listening` or `finishing`.
    #[zbus(property)]
    fn state(&self) -> zbus::Result<String>;

    /// The catalogue id of the model the next dictation runs on, as
    /// `model` in `dictation.toml` picks it.
    #[zbus(property)]
    fn model(&self) -> zbus::Result<String>;

    /// Why the last dictation failed; empty once the next one starts.
    #[zbus(property)]
    fn error(&self) -> zbus::Result<String>;

    /// The current dictation's session, `/` when there is none.
    #[zbus(property)]
    fn active_session(&self) -> zbus::Result<OwnedObjectPath>;

    /// The desktop id of the app the current dictation types into.
    #[zbus(property)]
    fn active_app(&self) -> zbus::Result<String>;

    /// Whether the island shows the current dictation's words.
    #[zbus(property)]
    fn active_in_island(&self) -> zbus::Result<bool>;

    /// Every model on offer: id, name, description, languages (ISO 639-1),
    /// size in bytes, and whether it is downloaded. The recommended first.
    fn list_models(&self) -> zbus::Result<Vec<WireModel>>;

    /// Download a model; `DownloadProgress` follows, then
    /// `DownloadFinished`.
    fn download(&self, id: &str) -> zbus::Result<()>;

    /// Stop a download.
    fn cancel_download(&self, id: &str) -> zbus::Result<()>;

    /// Delete a downloaded model.
    fn remove(&self, id: &str) -> zbus::Result<()>;

    /// The ids of the models downloading.
    #[zbus(property)]
    fn downloading(&self) -> zbus::Result<Vec<String>>;

    /// A dictation couldn't start because model `id`, the one it would run
    /// on, or the voice activity detector isn't downloaded; downloading `id`
    /// fetches both.
    #[zbus(signal)]
    fn model_missing(&self, id: String) -> zbus::Result<()>;

    /// How far a download got, in bytes.
    #[zbus(signal)]
    fn download_progress(&self, id: String, done: u64, total: u64) -> zbus::Result<()>;

    /// A download ended: `downloaded` when the model is on disk, `error`
    /// saying why not when it failed; a cancelled one has neither.
    #[zbus(signal)]
    fn download_finished(&self, id: String, downloaded: bool, error: String) -> zbus::Result<()>;
}

#[zbus::proxy(
    interface = "org.otto.Dictation1.Session",
    default_service = "org.otto.Dictation"
)]
pub trait DictationSession {
    /// Stop listening; `Finished` follows with the text.
    fn stop(&self) -> zbus::Result<()>;

    /// Stop listening and drop the text; `Finished` follows, empty.
    fn cancel(&self) -> zbus::Result<()>;

    /// Each speech band's level in dB, low to high, about 24 times a second.
    #[zbus(signal)]
    fn levels(&self, bands: Vec<f64>) -> zbus::Result<()>;

    /// The text so far: `settled` only grows, `tentative` is replaced.
    #[zbus(signal)]
    fn words(&self, settled: String, tentative: String) -> zbus::Result<()>;

    /// The final text, cleaned up; empty when cancelled or nothing was said.
    #[zbus(signal)]
    fn finished(&self, text: String) -> zbus::Result<()>;
}
