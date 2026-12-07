//! `org.otto.Dictation1` on the session bus.
//!
//! The manager at `/org/otto/Dictation` starts dictations; each gets a
//! session object under `/org/otto/Dictation/session/` that stops or cancels
//! it and carries its signals. The microphone is captured here, one stream
//! per dictation, and the audio goes to the recogniser's thread
//! (`worker.rs`), whose events come back as signals. A dictation whose
//! caller leaves the bus is cancelled, so no client can keep the microphone
//! open after it is gone, and one still listening after [`MAX_LENGTH`] is
//! stopped, so neither can a client that forgot it.
//!
//! The manager also lists the catalogue's models and downloads or removes
//! them; which one a dictation runs on is `dictation.toml`'s (`choice.rs`).

// Rust guideline compliant 2026-02-21

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use futures_util::StreamExt;
use otto_dbus::dictation::{WireModel, PATH, SERVICE};
use tokio::sync::mpsc::UnboundedSender;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue};
use zbus::{fdo, interface, Connection};

use crate::capture::Capture;
use crate::catalog;
use crate::choice::{self, Overrides};
use crate::dictation::Options;
use crate::download;
use crate::levels::Levels;
use crate::sounds::{self, Sound};
use crate::worker::{self, Event, Job};

/// How long a dictation may listen; then it stops as the stop key would.
pub(crate) const MAX_LENGTH: Duration = Duration::from_secs(5 * 60);
/// How often a download says how far it got.
const PROGRESS_EVERY: Duration = Duration::from_millis(250);

/// Serves the interface until the bus connection ends.
///
/// # Errors
///
/// Fails when the session bus can't be reached or `org.otto.Dictation` is
/// already taken.
pub(crate) async fn serve(speech_dir: PathBuf, overrides: Overrides) -> Result<()> {
    let (events_tx, mut events) = tokio::sync::mpsc::unbounded_channel();
    let daemon = Arc::new(Mutex::new(Daemon {
        error: String::new(),
        sessions: HashMap::new(),
        active: None,
        next_id: 1,
        worker: worker::spawn(events_tx.clone()),
        events: events_tx,
        speech_dir,
        overrides,
        downloads: HashMap::new(),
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
    error: String,
    /// Dictations listening or finishing, by id.
    sessions: HashMap<u64, Session>,
    /// The newest dictation, while it lasts.
    active: Option<u64>,
    next_id: u64,
    worker: mpsc::Sender<Job>,
    events: UnboundedSender<Event>,
    /// Where the catalogue's models are kept.
    speech_dir: PathBuf,
    overrides: Overrides,
    /// Downloads in progress by model id, with the flag that cancels each.
    downloads: HashMap<String, Arc<AtomicBool>>,
}

struct Session {
    /// The unique bus name of the caller that started it.
    owner: String,
    /// Who the text goes to.
    caller: Caller,
    /// The microphone, until the dictation stops.
    capture: Option<Capture>,
    /// Whether the microphone opening and closing make a sound.
    sounds: bool,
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
                if session.sounds {
                    sounds::play(Sound::Stop);
                }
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
        let (options, caller) = parse_options(options)?;
        let owner = header.sender().map(ToString::to_string).unwrap_or_default();
        let resolved = {
            let daemon = lock(&self.daemon);
            choice::resolve(&daemon.speech_dir, &daemon.overrides)
        };
        let (model, models) = match resolved {
            Ok(resolved) => resolved,
            Err(error) => {
                let error = format!("{error:#}");
                tracing::warn!(%error, "dictation can't start");
                let missing = {
                    let mut daemon = lock(&self.daemon);
                    daemon.error.clone_from(&error);
                    // Only a catalogue file can be missing; a file given on
                    // the command line is the user's to fix.
                    (daemon.overrides.model.is_none())
                        .then(|| choice::chosen_id(&daemon.speech_dir))
                };
                self.notify(&emitter).await;
                if let Some(id) = missing {
                    if let Err(error) = Self::model_missing(&emitter, &id).await {
                        tracing::warn!(%error, "signalling a missing model failed");
                    }
                }
                return Err(fdo::Error::Failed(error));
            }
        };
        let (id, job) = {
            let mut daemon = lock(&self.daemon);
            tracing::info!(%model, "dictation starting");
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
            let sounds = sounds::wanted();
            if sounds {
                sounds::play(Sound::Start);
            }
            let job = Job {
                id,
                models,
                options,
                audio,
                cancelled: cancelled.clone(),
            };
            tracing::info!(id, %owner, app = %caller.app, island = caller.island, "dictation started");
            daemon.sessions.insert(
                id,
                Session {
                    owner,
                    caller,
                    capture: Some(capture),
                    sounds,
                    cancelled,
                },
            );
            daemon.active = Some(id);
            daemon.error.clear();
            let events = daemon.events.clone();
            tokio::spawn(async move {
                tokio::time::sleep(MAX_LENGTH).await;
                let _ = events.send(Event::TooLong { id });
            });
            (id, job)
        };
        // The session's object is there before the recogniser starts, so a
        // dictation that fails at once still finds it to remove.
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
        if lock(&self.daemon).worker.send(job).is_err() {
            {
                let mut daemon = lock(&self.daemon);
                daemon.cancel(id);
                daemon.sessions.remove(&id);
                daemon.active = None;
            }
            let _ = server.remove::<SessionObject, _>(&path).await;
            self.notify(&emitter).await;
            return Err(fdo::Error::Failed("the recogniser has stopped".into()));
        }
        self.notify(&emitter).await;
        Ok(path)
    }

    #[zbus(property)]
    fn state(&self) -> String {
        lock(&self.daemon).state().to_owned()
    }

    /// The catalogue id of the model the next dictation runs on: the one
    /// `dictation.toml` picks, or the recommended or a downloaded one.
    #[zbus(property)]
    fn model(&self) -> String {
        let daemon = lock(&self.daemon);
        match &daemon.overrides.model {
            Some(path) => path
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default(),
            None => choice::chosen_id(&daemon.speech_dir),
        }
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

    /// Every model on offer: id, name, description, languages, size in
    /// bytes, and whether it is downloaded. Handy's recommendation first.
    fn list_models(&self) -> Vec<WireModel> {
        let dir = lock(&self.daemon).speech_dir.clone();
        catalog::speech_models()
            .iter()
            .map(|model| {
                (
                    model.id.clone(),
                    model.name.clone(),
                    model.description.clone(),
                    model.languages.clone(),
                    model.file.size,
                    model.is_in(&dir),
                )
            })
            .collect()
    }

    /// Downloads a model, and the voice activity detector if it is missing.
    /// `DownloadProgress` follows, then `DownloadFinished`.
    async fn download(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        id: String,
    ) -> fdo::Result<()> {
        let model = catalog::speech_model(&id)
            .ok_or_else(|| fdo::Error::InvalidArgs(format!("no model {id}")))?;
        let (dir, cancelled) = {
            let mut daemon = lock(&self.daemon);
            if daemon.downloads.contains_key(&id) {
                return Ok(());
            }
            let cancelled = Arc::new(AtomicBool::new(false));
            daemon.downloads.insert(id.clone(), cancelled.clone());
            (daemon.speech_dir.clone(), cancelled)
        };
        tokio::spawn(run_download(
            connection.clone(),
            self.daemon.clone(),
            model,
            dir,
            cancelled,
        ));
        if let Err(error) = self.downloading_changed(&emitter).await {
            tracing::warn!(%error, "announcing a property change failed");
        }
        Ok(())
    }

    /// Stops a download; `DownloadFinished` follows, not downloaded.
    fn cancel_download(&self, id: &str) {
        if let Some(cancelled) = lock(&self.daemon).downloads.get(id) {
            cancelled.store(true, Ordering::Relaxed);
        }
    }

    /// Deletes a downloaded model.
    async fn remove(
        &self,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        id: &str,
    ) -> fdo::Result<()> {
        let model = catalog::speech_model(id)
            .ok_or_else(|| fdo::Error::InvalidArgs(format!("no model {id}")))?;
        let dir = {
            let daemon = lock(&self.daemon);
            if daemon.downloads.contains_key(id) {
                return Err(fdo::Error::Failed(format!("{} is downloading", model.name)));
            }
            daemon.speech_dir.clone()
        };
        match std::fs::remove_file(dir.join(&model.file.filename)) {
            Ok(()) => {
                tracing::info!(model = id, "model removed");
                // With nothing picked, the model in use may have been this.
                if let Err(error) = self.model_changed(&emitter).await {
                    tracing::warn!(%error, "announcing a property change failed");
                }
                Ok(())
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(fdo::Error::Failed(error.to_string())),
        }
    }

    /// A dictation couldn't start because model `id`, the one it would run
    /// on, or the voice activity detector isn't downloaded; downloading `id`
    /// fetches both.
    #[zbus(signal)]
    async fn model_missing(emitter: &SignalEmitter<'_>, id: &str) -> zbus::Result<()>;

    /// How far a download got, in bytes.
    #[zbus(signal)]
    async fn download_progress(
        emitter: &SignalEmitter<'_>,
        id: &str,
        done: u64,
        total: u64,
    ) -> zbus::Result<()>;

    /// A download ended: `downloaded` when the model is now on disk, with
    /// `error` saying why not when it failed. A cancelled one has neither.
    #[zbus(signal)]
    async fn download_finished(
        emitter: &SignalEmitter<'_>,
        id: &str,
        downloaded: bool,
        error: &str,
    ) -> zbus::Result<()>;

    /// The ids of the models downloading.
    #[zbus(property)]
    fn downloading(&self) -> Vec<String> {
        lock(&self.daemon).downloads.keys().cloned().collect()
    }

    #[zbus(property)]
    fn active_app(&self) -> String {
        let daemon = lock(&self.daemon);
        daemon
            .active
            .and_then(|id| daemon.sessions.get(&id))
            .map(|session| session.caller.app.clone())
            .unwrap_or_default()
    }

    #[zbus(property)]
    fn active_in_island(&self) -> bool {
        let daemon = lock(&self.daemon);
        daemon
            .active
            .and_then(|id| daemon.sessions.get(&id))
            .is_some_and(|session| session.caller.island)
    }
}

impl Manager {
    /// Tells watchers the properties that follow the current dictation.
    async fn notify(&self, emitter: &SignalEmitter<'_>) {
        let results = [
            self.state_changed(emitter).await,
            self.model_changed(emitter).await,
            self.error_changed(emitter).await,
            self.active_session_changed(emitter).await,
            self.active_app_changed(emitter).await,
            self.active_in_island_changed(emitter).await,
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
        Event::Levels { id, .. }
        | Event::Words { id, .. }
        | Event::Silent { id }
        | Event::TooLong { id } => (*id, false),
        Event::Finished { id, .. } | Event::Failed { id, .. } => (*id, true),
    };
    let path = session_path(id);
    let emitter = SignalEmitter::new(connection, &path)?;
    match event {
        Event::Levels { bands, .. } => SessionObject::levels(&emitter, &bands).await?,
        Event::Words {
            settled, tentative, ..
        } => SessionObject::words(&emitter, &settled, &tentative).await?,
        Event::Silent { .. } => {
            lock(daemon).stop(id);
            notify(connection).await?;
        }
        Event::TooLong { .. } => {
            let listening = {
                let mut daemon = lock(daemon);
                let listening = daemon
                    .sessions
                    .get(&id)
                    .is_some_and(|session| session.capture.is_some());
                daemon.stop(id);
                listening
            };
            if listening {
                tracing::info!(id, "dictation reached its length limit");
                notify(connection).await?;
            }
        }
        Event::Finished { text, .. } => {
            let text = text.unwrap_or_default();
            tracing::info!(id, chars = text.chars().count(), "dictation finished");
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

/// Downloads `model` (and the VAD first, when it is missing), reporting on
/// the manager.
async fn run_download(
    connection: Connection,
    daemon: Arc<Mutex<Daemon>>,
    model: &'static catalog::Model,
    dir: PathBuf,
    cancelled: Arc<AtomicBool>,
) {
    let (progress_tx, mut progress) = tokio::sync::mpsc::unbounded_channel();
    let fetch = tokio::task::spawn_blocking(move || -> Result<bool> {
        let vad = catalog::vad();
        if !vad.is_in(&dir) && !download::fetch(vad, &dir, &cancelled, |_, _| {})? {
            return Ok(false);
        }
        if model.is_in(&dir) {
            return Ok(true);
        }
        let mut last: Option<Instant> = None;
        download::fetch(model, &dir, &cancelled, |done, total| {
            if done == total || last.is_none_or(|at| at.elapsed() >= PROGRESS_EVERY) {
                last = Some(Instant::now());
                let _ = progress_tx.send((done, total));
            }
        })
    });
    let emitter = SignalEmitter::new(&connection, PATH).expect("the manager's path is valid");
    while let Some((done, total)) = progress.recv().await {
        if let Err(error) = Manager::download_progress(&emitter, &model.id, done, total).await {
            tracing::warn!(%error, "signalling download progress failed");
        }
    }
    let (downloaded, error) = match fetch.await {
        Ok(Ok(true)) => {
            tracing::info!(model = %model.id, "model downloaded");
            (true, String::new())
        }
        Ok(Ok(false)) => {
            tracing::info!(model = %model.id, "download cancelled");
            (false, String::new())
        }
        Ok(Err(error)) => (false, format!("{error:#}")),
        Err(error) => (false, error.to_string()),
    };
    if !error.is_empty() {
        tracing::warn!(model = %model.id, %error, "download failed");
    }
    lock(&daemon).downloads.remove(&model.id);
    let results = [
        Manager::download_finished(&emitter, &model.id, downloaded, &error).await,
        downloading_changed(&connection).await,
    ];
    // With nothing picked, the first model downloaded is the one in use.
    if downloaded {
        if let Err(error) = notify(&connection).await {
            tracing::warn!(%error, "announcing a property change failed");
        }
    }
    for error in results.into_iter().filter_map(Result::err) {
        tracing::warn!(%error, "announcing the end of a download failed");
    }
}

/// The downloads changed: tell watchers.
async fn downloading_changed(connection: &Connection) -> zbus::Result<()> {
    let manager = connection
        .object_server()
        .interface::<_, Manager>(PATH)
        .await?;
    let result = manager
        .get()
        .await
        .downloading_changed(manager.signal_emitter())
        .await;
    result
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

/// Who a dictation's text goes to, as `Start` says.
#[derive(Debug, Default, PartialEq, Eq)]
struct Caller {
    /// The desktop id of the app.
    app: String,
    /// Whether the island shows the words, as the app has nowhere to.
    island: bool,
}

/// The dictation options and who the text goes to, from `Start`'s `a{sv}`.
/// Unknown keys are ignored.
fn parse_options(mut raw: HashMap<String, OwnedValue>) -> fdo::Result<(Options, Caller)> {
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
    if let Some(ms) = take::<u32>(&mut raw, "stop_after_silence", "u")? {
        options.stop_after_silence_ms = u64::from(ms);
    }
    let caller = Caller {
        app: take::<String>(&mut raw, "app", "s")?.unwrap_or_default(),
        island: take::<bool>(&mut raw, "island", "b")?.unwrap_or_default(),
    };
    Ok((options, caller))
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
            ("island".to_owned(), owned(Value::from(true))),
            ("stop_after_silence".to_owned(), owned(Value::from(0u32))),
            ("unknown".to_owned(), owned(Value::from(1u32))),
        ]);
        let (options, caller) = parse_options(raw).unwrap();
        assert_eq!(options.custom_words, ["Otto", "Parakeet"]);
        assert_eq!(options.language, "it");
        assert_eq!(options.stop_after_silence_ms, 0);
        assert_eq!(caller.app, "org.otto.Files");
        assert!(caller.island);
    }

    #[test]
    fn missing_options_keep_handys_defaults() {
        let (options, caller) = parse_options(HashMap::new()).unwrap();
        assert_eq!(options.language, "auto");
        assert!(options.custom_words.is_empty());
        assert_eq!(options.stop_after_silence_ms, 2000);
        assert_eq!(caller, Caller::default());
    }

    #[test]
    fn a_wrongly_typed_option_is_refused() {
        let raw = HashMap::from([("language".to_owned(), owned(Value::from(3u32)))]);
        assert!(parse_options(raw).is_err());
    }
}
