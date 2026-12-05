//! `org.otto.Dictation1`: speech to text, live while you speak.
//!
//! Served by otto-stt (`components/otto-stt/src/service.rs`). `Start` gives a
//! session object; its `Words`, `Levels` and `Finished` signals follow that
//! one dictation, and the manager's properties follow whichever is current.

use std::collections::HashMap;

use zbus::zvariant::{OwnedObjectPath, Value};

/// The well-known bus name.
pub const SERVICE: &str = "org.otto.Dictation";
/// The manager's object path.
pub const PATH: &str = "/org/otto/Dictation";

#[zbus::proxy(
    interface = "org.otto.Dictation1",
    default_service = "org.otto.Dictation",
    default_path = "/org/otto/Dictation"
)]
pub trait Dictation {
    /// Start listening; answers the session's path. Options: `vocabulary`
    /// (`as`, most important first), `language` (`s`, an ISO 639-1 code or
    /// `auto`) and `app` (`s`, the desktop id of the app the text goes to).
    /// A dictation already running ends with its text so far.
    fn start(&self, options: HashMap<&str, Value<'_>>) -> zbus::Result<OwnedObjectPath>;

    /// `idle`, `listening` or `finishing`.
    #[zbus(property)]
    fn state(&self) -> zbus::Result<String>;

    /// The speech model's id.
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
