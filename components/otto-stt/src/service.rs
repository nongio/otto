//! `org.otto.Dictation1` on the session bus.
//!
//! The manager at `/org/otto/Dictation` starts dictations; each gets a
//! session object under `/org/otto/Dictation/session/` that stops or cancels
//! it and carries its signals. The microphone is captured here, one stream
//! per dictation, and the audio goes to the recogniser's thread
//! (`worker.rs`), whose events come back as signals. A dictation whose
//! caller leaves the bus is cancelled, so no client can keep the microphone
//! open after it is gone.

// Rust guideline compliant 2026-02-21

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, MutexGuard};

use anyhow::{Context, Result};
use futures_util::StreamExt;
use otto_dbus::dictation::{PATH, SERVICE};
use tokio::sync::mpsc::UnboundedSender;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue};
use zbus::{fdo, interface, Connection};

use crate::capture::Capture;
use crate::dictation::Options;
use crate::levels::Levels;
use crate::worker::{self, Event, Job, Models};

/// Serves the interface until the bus connection ends.
///
/// # Errors
///
/// Fails when the session bus can't be reached or `org.otto.Dictation` is
/// already taken.
pub(crate) async fn serve(models: Models) -> Result<()> {
    let model = models
        .model
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (events_tx, mut events) = tokio::sync::mpsc::unbounded_channel();
    let daemon = Arc::new(Mutex::new(Daemon {
        model,
        error: String::new(),
        sessions: HashMap::new(),
        active: None,
        next_id: 1,
        worker: worker::spawn(models, events_tx.clone()),
        events: events_tx,
    }));

    let connection = zbus::connection::Builder::session()?
        .serve_at(
            PATH,
            Manager {
                daemon: daemon.clone(),
            },
        )?
        .name(SERVICE)?
        .build()
        .await
        .with_context(|| format!("serving {SERVICE} on the session bus"))?;
    tracing::info!("serving {SERVICE}");

    tokio::spawn(cancel_when_callers_leave(
        connection.clone(),
        daemon.clone(),
    ));

    while let Some(event) = events.recv().await {
        if let Err(error) = on_event(&connection, &daemon, event).await {
            tracing::warn!(%error, "signalling a dictation event failed");
        }
    }
    Ok(())
}

/// The dictations in progress and what the manager reports about them.
struct Daemon {
    model: String,
    error: String,
    /// Dictations listening or finishing, by id.
    sessions: HashMap<u64, Session>,
    /// The newest dictation, while it lasts.
    active: Option<u64>,
    next_id: u64,
    worker: mpsc::Sender<Job>,
    events: UnboundedSender<Event>,
}

struct Session {
    /// The unique bus name of the caller that started it.
    owner: String,
    app: String,
    /// The microphone, until the dictation stops.
    capture: Option<Capture>,
    cancelled: Arc<AtomicBool>,
}

impl Daemon {
    fn state(&self) -> &'static str {
        match self.active.and_then(|id| self.sessions.get(&id)) {
            Some(session) if session.capture.is_some() => "listening",
            Some(_) => "finishing",
            None => "idle",
        }
    }

    /// Stops listening; the recogniser finishes on what it has.
    fn stop(&mut self, id: u64) {
        if let Some(session) = self.sessions.get_mut(&id) {
            if session.capture.take().is_some() {
                tracing::info!(id, "dictation stopped");
            }
        }
    }

    fn cancel(&mut self, id: u64) {
        if let Some(session) = self.sessions.get_mut(&id) {
            session.cancelled.store(true, Ordering::Relaxed);
            session.capture = None;
            tracing::info!(id, "dictation cancelled");
        }
    }
}

fn lock(daemon: &Mutex<Daemon>) -> MutexGuard<'_, Daemon> {
    // The state stays consistent between statements, so a panic elsewhere
    // doesn't make it unusable.
    daemon
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn session_path(id: u64) -> OwnedObjectPath {
    ObjectPath::try_from(format!("{PATH}/session/{id}"))
        .expect("a path of ASCII segments")
        .into()
}

struct Manager {
    daemon: Arc<Mutex<Daemon>>,
}

#[interface(name = "org.otto.Dictation1")]
impl Manager {
    /// Starts listening and answers the new session's path.
    async fn start(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(object_server)] server: &zbus::ObjectServer,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        options: HashMap<String, OwnedValue>,
    ) -> fdo::Result<OwnedObjectPath> {
        let (options, app) = parse_options(options)?;
        let owner = header.sender().map(ToString::to_string).unwrap_or_default();
        let id = {
            let mut daemon = lock(&self.daemon);
            // One dictation at a time: the one running ends with its text so
            // far.
            if let Some(previous) = daemon.active {
                daemon.stop(previous);
            }
            let id = daemon.next_id;
            daemon.next_id += 1;

            let (audio_tx, audio) = mpsc::channel();
            let events = daemon.events.clone();
            let mut levels = Levels::default();
            let capture = Capture::start(move |samples| {
                if let Some(bands) = levels.push(samples) {
                    let _ = events.send(Event::Levels {
                        id,
                        bands: bands.map(f64::from).to_vec(),
                    });
                }
                let _ = audio_tx.send(samples.to_vec());
            });
            let cancelled = Arc::new(AtomicBool::new(false));
            daemon
                .worker
                .send(Job {
                    id,
                    options,
                    audio,
                    cancelled: cancelled.clone(),
                })
                .map_err(|_| fdo::Error::Failed("the recogniser has stopped".into()))?;
            tracing::info!(id, %owner, %app, "dictation started");
            daemon.sessions.insert(
                id,
                Session {
                    owner,
                    app,
                    capture: Some(capture),
                    cancelled,
                },
            );
            daemon.active = Some(id);
            daemon.error.clear();
            id
        };
        let path = session_path(id);
        server
            .at(
                &path,
                SessionObject {
                    id,
                    daemon: self.daemon.clone(),
                },
            )
            .await?;
        self.notify(&emitter).await;
        Ok(path)
    }

    #[zbus(property)]
    fn state(&self) -> String {
        lock(&self.daemon).state().to_owned()
    }

    #[zbus(property)]
    fn model(&self) -> String {
        lock(&self.daemon).model.clone()
    }

    #[zbus(property)]
    fn error(&self) -> String {
        lock(&self.daemon).error.clone()
    }

    #[zbus(property)]
    fn active_session(&self) -> OwnedObjectPath {
        lock(&self.daemon).active.map_or_else(
            || ObjectPath::from_static_str_unchecked("/").into(),
            session_path,
        )
    }

    #[zbus(property)]
    fn active_app(&self) -> String {
        let daemon = lock(&self.daemon);
        daemon
            .active
            .and_then(|id| daemon.sessions.get(&id))
            .map(|session| session.app.clone())
            .unwrap_or_default()
    }
}

impl Manager {
    /// Tells watchers the properties that follow the current dictation.
    async fn notify(&self, emitter: &SignalEmitter<'_>) {
        let results = [
            self.state_changed(emitter).await,
            self.error_changed(emitter).await,
            self.active_session_changed(emitter).await,
            self.active_app_changed(emitter).await,
        ];
        for error in results.into_iter().filter_map(Result::err) {
            tracing::warn!(%error, "announcing a property change failed");
        }
    }
}

/// The manager's properties changed: tell watchers.
async fn notify(connection: &Connection) -> zbus::Result<()> {
    let manager = connection
        .object_server()
        .interface::<_, Manager>(PATH)
        .await?;
    manager.get().await.notify(manager.signal_emitter()).await;
    Ok(())
}

struct SessionObject {
    id: u64,
    daemon: Arc<Mutex<Daemon>>,
}

#[interface(name = "org.otto.Dictation1.Session")]
impl SessionObject {
    /// Stops listening; `Finished` follows with the text.
    async fn stop(&self, #[zbus(connection)] connection: &Connection) -> fdo::Result<()> {
        lock(&self.daemon).stop(self.id);
        notify(connection).await?;
        Ok(())
    }

    /// Stops listening and drops the text; `Finished` follows, empty.
    async fn cancel(&self, #[zbus(connection)] connection: &Connection) -> fdo::Result<()> {
        lock(&self.daemon).cancel(self.id);
        notify(connection).await?;
        Ok(())
    }

    #[zbus(signal)]
    async fn levels(emitter: &SignalEmitter<'_>, bands: &[f64]) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn words(emitter: &SignalEmitter<'_>, settled: &str, tentative: &str)
        -> zbus::Result<()>;

    #[zbus(signal)]
    async fn finished(emitter: &SignalEmitter<'_>, text: &str) -> zbus::Result<()>;
}

/// Turns one event from the capture or the recogniser into signals.
async fn on_event(connection: &Connection, daemon: &Mutex<Daemon>, event: Event) -> Result<()> {
    let (id, ended) = match &event {
        Event::Levels { id, .. } | Event::Words { id, .. } => (*id, false),
        Event::Finished { id, .. } | Event::Failed { id, .. } => (*id, true),
    };
    let path = session_path(id);
    let emitter = SignalEmitter::new(connection, &path)?;
    match event {
        Event::Levels { bands, .. } => SessionObject::levels(&emitter, &bands).await?,
        Event::Words {
            settled, tentative, ..
        } => SessionObject::words(&emitter, &settled, &tentative).await?,
        Event::Finished { text, .. } => {
            let text = text.unwrap_or_default();
            tracing::info!(id, %text, "dictation finished");
            SessionObject::finished(&emitter, &text).await?;
        }
        Event::Failed { error, .. } => {
            lock(daemon).error = error;
            SessionObject::finished(&emitter, "").await?;
        }
    }
    if ended {
        {
            let mut daemon = lock(daemon);
            daemon.sessions.remove(&id);
            if daemon.active == Some(id) {
                daemon.active = None;
            }
        }
        connection
            .object_server()
            .remove::<SessionObject, _>(&path)
            .await?;
        notify(connection).await?;
    }
    Ok(())
}

/// Cancels the dictations of every caller that leaves the bus.
async fn cancel_when_callers_leave(connection: Connection, daemon: Arc<Mutex<Daemon>>) {
    let changes = match fdo::DBusProxy::new(&connection).await {
        Ok(bus) => bus.receive_name_owner_changed().await,
        Err(error) => Err(error),
    };
    let mut changes = match changes {
        Ok(changes) => changes,
        Err(error) => {
            tracing::warn!(%error, "can't follow callers leaving the bus");
            return;
        }
    };
    while let Some(change) = changes.next().await {
        let Ok(args) = change.args() else { continue };
        if args.new_owner().is_some() {
            continue;
        }
        let gone = args.name().as_str();
        let cancelled = {
            let mut daemon = lock(&daemon);
            let ids: Vec<u64> = daemon
                .sessions
                .iter()
                .filter(|(_, session)| session.owner == gone && session.capture.is_some())
                .map(|(id, _)| *id)
                .collect();
            for id in &ids {
                daemon.cancel(*id);
            }
            !ids.is_empty()
        };
        if cancelled {
            tracing::info!(
                caller = gone,
                "caller left the bus; its dictation is cancelled"
            );
            if let Err(error) = notify(&connection).await {
                tracing::warn!(%error, "announcing a property change failed");
            }
        }
    }
}

/// The dictation options and the app the text goes to, from `Start`'s
/// `a{sv}`. Unknown keys are ignored.
fn parse_options(mut raw: HashMap<String, OwnedValue>) -> fdo::Result<(Options, String)> {
    fn take<T: TryFrom<OwnedValue>>(
        raw: &mut HashMap<String, OwnedValue>,
        key: &str,
        signature: &str,
    ) -> fdo::Result<Option<T>> {
        raw.remove(key)
            .map(|value| {
                T::try_from(value)
                    .map_err(|_| fdo::Error::InvalidArgs(format!("{key} must be {signature}")))
            })
            .transpose()
    }
    let mut options = Options::default();
    if let Some(words) = take::<Vec<String>>(&mut raw, "vocabulary", "as")? {
        options.custom_words = words;
    }
    if let Some(language) = take::<String>(&mut raw, "language", "s")? {
        if !language.is_empty() {
            options.language = language;
        }
    }
    let app = take::<String>(&mut raw, "app", "s")?.unwrap_or_default();
    Ok((options, app))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::Value;

    fn owned(value: Value<'_>) -> OwnedValue {
        value.try_into().unwrap()
    }

    #[test]
    fn options_read_vocabulary_language_and_app() {
        let raw = HashMap::from([
            (
                "vocabulary".to_owned(),
                owned(Value::from(vec!["Otto", "Parakeet"])),
            ),
            ("language".to_owned(), owned(Value::from("it"))),
            ("app".to_owned(), owned(Value::from("org.otto.Files"))),
            ("unknown".to_owned(), owned(Value::from(1u32))),
        ]);
        let (options, app) = parse_options(raw).unwrap();
        assert_eq!(options.custom_words, ["Otto", "Parakeet"]);
        assert_eq!(options.language, "it");
        assert_eq!(app, "org.otto.Files");
    }

    #[test]
    fn missing_options_keep_handys_defaults() {
        let (options, app) = parse_options(HashMap::new()).unwrap();
        assert_eq!(options.language, "auto");
        assert!(options.custom_words.is_empty());
        assert!(app.is_empty());
    }

    #[test]
    fn a_wrongly_typed_option_is_refused() {
        let raw = HashMap::from([("language".to_owned(), owned(Value::from(3u32)))]);
        assert!(parse_options(raw).is_err());
    }
}
