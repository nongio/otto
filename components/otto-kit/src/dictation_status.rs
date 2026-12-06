//! Whether otto-stt is dictating, for the island's Dictation activity and
//! anything else that shows a dictation, and the way to stop or cancel it.
//!
//! It follows `org.otto.Dictation1`'s properties (`State`, `Error`,
//! `ActiveSession`, `ActiveApp` and `ActiveInIsland`) without starting otto-stt: the
//! properties are read only while the service is on the bus. Its
//! `ModelMissing` signal says when a dictation needs a model downloaded.

// Rust guideline compliant 2026-02-21

use futures_util::StreamExt;
use zbus::zvariant::OwnedObjectPath;
use zbus::{Connection, MatchRule, MessageStream};

use crate::dbus::dictation::{
    DictationProxy, DictationSessionProxy, Finished, Levels, ModelMissing, Words, PATH, SERVICE,
};

/// The app a request to Ask is dictated for. The island shows its words,
/// holds the final text up for a moment, then starts an Ask session on it.
pub const ASK_APP: &str = "org.otto.Ask";

/// Where the current dictation is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    /// No dictation, or otto-stt isn't running.
    #[default]
    Idle,
    /// The microphone is on.
    Listening,
    /// The microphone is off and the last words are being worked out.
    Finishing,
}

impl Phase {
    /// The phase a `State` value names; anything unknown is idle.
    pub fn parse(state: &str) -> Self {
        match state {
            "listening" => Self::Listening,
            "finishing" => Self::Finishing,
            _ => Self::Idle,
        }
    }
}

/// What otto-stt last reported.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    pub phase: Phase,
    /// Why the last dictation failed; empty once the next one starts.
    pub error: String,
    /// The current dictation's session, `None` when there is none.
    pub session: Option<OwnedObjectPath>,
    /// The desktop id of the app the dictation types into.
    pub app: String,
    /// Whether the island shows the words, as the app has nowhere to.
    pub island: bool,
}

impl Status {
    /// The name of the app the dictation types into, if it said.
    pub fn app_name(&self) -> Option<String> {
        (!self.app.is_empty()).then(|| crate::desktop_entry::display_name_for_app(&self.app))
    }
}

/// Calls `on_change` with the status now and after every change, until the
/// session bus goes away.
///
/// # Errors
///
/// When the bus can't be reached or the signals can't be subscribed to.
pub async fn watch(connection: &Connection, mut on_change: impl FnMut(Status)) -> zbus::Result<()> {
    let proxy = DictationProxy::builder(connection)
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .await?;
    // Uncached proxies have no property streams; the signal itself is
    // listened to, which doesn't start otto-stt as a property read would.
    let properties = zbus::fdo::PropertiesProxy::builder(connection)
        .destination(SERVICE)?
        .path(PATH)?
        .build()
        .await?;
    let mut changes = properties.receive_properties_changed().await?;
    let mut owners = proxy.inner().receive_owner_changed().await?;
    let bus = zbus::fdo::DBusProxy::new(connection).await?;

    on_change(read(&bus, &proxy).await);
    loop {
        tokio::select! {
            Some(_) = changes.next() => {}
            Some(_) = owners.next() => {}
            else => return Ok(()),
        }
        on_change(read(&bus, &proxy).await);
    }
}

/// Everything there is to show, asked afresh; idle when otto-stt isn't on
/// the bus. It is asked only once it is, as a call to a name that isn't
/// would start it.
async fn read(bus: &zbus::fdo::DBusProxy<'_>, proxy: &DictationProxy<'_>) -> Status {
    let running = match zbus::names::BusName::try_from(SERVICE) {
        Ok(name) => bus.name_has_owner(name).await.unwrap_or(false),
        Err(_) => false,
    };
    if !running {
        return Status::default();
    }
    let Ok(state) = proxy.state().await else {
        return Status::default();
    };
    let session = proxy
        .active_session()
        .await
        .ok()
        .filter(|path| path.as_str() != "/");
    Status {
        phase: Phase::parse(&state),
        error: proxy.error().await.unwrap_or_default(),
        session,
        app: proxy.active_app().await.unwrap_or_default(),
        island: proxy.active_in_island().await.unwrap_or_default(),
    }
}

/// Calls `on_reading` with every dictation's band levels in dB, low to
/// high, and the session they belong to, until the session bus goes away.
///
/// # Errors
///
/// When the signal can't be subscribed to.
pub async fn watch_levels(
    connection: &Connection,
    mut on_reading: impl FnMut(&str, Vec<f32>),
) -> zbus::Result<()> {
    watch_sessions(connection, "Levels", |path, message| {
        let Some(Ok(bands)) = Levels::from_message(message).map(|l| l.args().map(|a| a.bands))
        else {
            return;
        };
        on_reading(path, bands.into_iter().map(|db| db as f32).collect());
    })
    .await
}

/// Calls `on_words` with every dictation's text so far, settled and
/// tentative, and the session it belongs to, until the session bus goes
/// away.
///
/// # Errors
///
/// When the signal can't be subscribed to.
pub async fn watch_words(
    connection: &Connection,
    mut on_words: impl FnMut(&str, String, String),
) -> zbus::Result<()> {
    watch_sessions(connection, "Words", |path, message| {
        if let Some(Ok(args)) =
            Words::from_message(message).map(|w| w.args().map(|a| (a.settled, a.tentative)))
        {
            on_words(path, args.0, args.1);
        }
    })
    .await
}

/// Calls `on_finished` with every dictation's final text and the session it
/// belongs to, until the session bus goes away.
///
/// # Errors
///
/// When the signal can't be subscribed to.
pub async fn watch_finished(
    connection: &Connection,
    mut on_finished: impl FnMut(&str, String),
) -> zbus::Result<()> {
    watch_sessions(connection, "Finished", |path, message| {
        if let Some(Ok(text)) = Finished::from_message(message).map(|f| f.args().map(|a| a.text)) {
            on_finished(path, text);
        }
    })
    .await
}

/// Calls `on_missing` with the model's id whenever a dictation couldn't
/// start because its model isn't downloaded, until the session bus goes
/// away.
///
/// # Errors
///
/// When the signal can't be subscribed to.
pub async fn watch_model_missing(
    connection: &Connection,
    mut on_missing: impl FnMut(String),
) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(SERVICE)?
        .path(PATH)?
        .interface("org.otto.Dictation1")?
        .member("ModelMissing")?
        .build();
    let mut signals = MessageStream::for_match_rule(rule, connection, None).await?;
    while let Some(message) = signals.next().await {
        let Ok(message) = message else { continue };
        if let Some(Ok(args)) = ModelMissing::from_message(message).map(|m| m.args().map(|a| a.id))
        {
            on_missing(args);
        }
    }
    Ok(())
}

/// Calls `on_signal` with every session's `member` signal and its path.
async fn watch_sessions(
    connection: &Connection,
    member: &'static str,
    mut on_signal: impl FnMut(&str, zbus::Message),
) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(SERVICE)?
        .interface("org.otto.Dictation1.Session")?
        .member(member)?
        .build();
    let mut signals = MessageStream::for_match_rule(rule, connection, None).await?;
    while let Some(message) = signals.next().await {
        let Ok(message) = message else { continue };
        let Some(path) = message.header().path().map(|p| p.to_string()) else {
            continue;
        };
        on_signal(&path, message);
    }
    Ok(())
}

/// Stops the dictation at `session`; its app types what was said.
///
/// # Errors
///
/// When the session is gone or the bus fails.
pub async fn stop(connection: &Connection, session: OwnedObjectPath) -> zbus::Result<()> {
    DictationSessionProxy::builder(connection)
        .path(session)?
        .build()
        .await?
        .stop()
        .await
}

/// Cancels the dictation at `session`; what was said is dropped.
///
/// # Errors
///
/// When the session is gone or the bus fails.
pub async fn cancel(connection: &Connection, session: OwnedObjectPath) -> zbus::Result<()> {
    DictationSessionProxy::builder(connection)
        .path(session)?
        .build()
        .await?
        .cancel()
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_parse_and_anything_else_is_idle() {
        assert_eq!(Phase::parse("listening"), Phase::Listening);
        assert_eq!(Phase::parse("finishing"), Phase::Finishing);
        assert_eq!(Phase::parse("idle"), Phase::Idle);
        assert_eq!(Phase::parse("bogus"), Phase::Idle);
    }
}
