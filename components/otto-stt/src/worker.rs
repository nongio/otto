//! The recogniser's thread: it loads the models on the first dictation, runs
//! one dictation at a time, and unloads them after five minutes idle, as
//! Handy does by default.

// Rust guideline compliant 2026-02-21

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Result;
use tokio::sync::mpsc::UnboundedSender;

use crate::dictation::{self, Options};
use crate::engine::Engine;
use crate::gate::CaptureVad;
use crate::vad::{SileroVad, SILERO_VAD_THRESHOLD};

/// How long the models stay loaded after a dictation: Handy's default.
const IDLE_UNLOAD: Duration = Duration::from_secs(5 * 60);

/// The model files to load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Models {
    pub(crate) model: PathBuf,
    pub(crate) vad: PathBuf,
}

/// What happens to a dictation, for the service to signal.
#[derive(Debug)]
pub(crate) enum Event {
    /// Band levels in dB, from the capture.
    Levels { id: u64, bands: Vec<f64> },
    /// The model changed the settled or the tentative text.
    Words {
        id: u64,
        settled: String,
        tentative: String,
    },
    /// The speaker paused long enough: listening stops.
    Silent { id: u64 },
    /// The dictation reached [`crate::service::MAX_LENGTH`]: listening stops.
    TooLong { id: u64 },
    /// The final text, or `None` when the dictation was cancelled.
    Finished { id: u64, text: Option<String> },
    /// The dictation could not run.
    Failed { id: u64, error: String },
}

/// One dictation for the worker.
pub(crate) struct Job {
    pub(crate) id: u64,
    /// The models to run on; others loaded are swapped for them.
    pub(crate) models: Models,
    pub(crate) options: Options,
    /// The microphone, until the capture is dropped.
    pub(crate) audio: mpsc::Receiver<Vec<f32>>,
    pub(crate) cancelled: Arc<AtomicBool>,
}

struct Loaded {
    models: Models,
    engine: Engine,
    vad: CaptureVad,
}

/// Starts the worker. It ends when the returned sender is dropped.
pub(crate) fn spawn(events: UnboundedSender<Event>) -> mpsc::Sender<Job> {
    let (jobs, rx) = mpsc::channel();
    thread::Builder::new()
        .name("otto-stt-worker".into())
        .spawn(move || work(&rx, &events))
        .expect("spawning the recogniser thread");
    jobs
}

fn work(jobs: &mpsc::Receiver<Job>, events: &UnboundedSender<Event>) {
    let mut loaded: Option<Loaded> = None;
    loop {
        let job = if loaded.is_some() {
            match jobs.recv_timeout(IDLE_UNLOAD) {
                Ok(job) => job,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    loaded = None;
                    tracing::info!("models unloaded after five minutes idle");
                    continue;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        } else {
            match jobs.recv() {
                Ok(job) => job,
                Err(mpsc::RecvError) => return,
            }
        };
        // Another model was picked since the last dictation.
        if loaded
            .as_ref()
            .is_some_and(|speech| speech.models != job.models)
        {
            loaded = None;
        }
        let speech = match loaded.as_mut() {
            Some(speech) => speech,
            None => match load(&job.models) {
                Ok(speech) => loaded.insert(speech),
                Err(error) => {
                    tracing::error!(error = format!("{error:#}"), "loading the models failed");
                    let _ = events.send(Event::Failed {
                        id: job.id,
                        error: format!("{error:#}"),
                    });
                    continue;
                }
            },
        };
        let id = job.id;
        let event = match run(speech, job, events) {
            Ok(text) => Event::Finished { id, text },
            Err(error) => {
                tracing::error!(error = format!("{error:#}"), "dictation failed");
                Event::Failed {
                    id,
                    error: format!("{error:#}"),
                }
            }
        };
        let _ = events.send(event);
    }
}

fn load(models: &Models) -> Result<Loaded> {
    let started = Instant::now();
    let engine = Engine::load(&models.model)?;
    let vad = CaptureVad::new(SileroVad::new(&models.vad, SILERO_VAD_THRESHOLD)?);
    tracing::info!(elapsed_ms = started.elapsed().as_millis(), "models loaded");
    Ok(Loaded {
        models: models.clone(),
        engine,
        vad,
    })
}

fn run(speech: &mut Loaded, job: Job, events: &UnboundedSender<Event>) -> Result<Option<String>> {
    let Job {
        id,
        models: _,
        options,
        audio,
        cancelled,
    } = job;
    let is_cancelled = || cancelled.load(Ordering::Relaxed);
    let mut pending: Vec<f32> = Vec::new();
    dictation::run(
        &mut speech.engine,
        &mut speech.vad,
        &options,
        |frame_samples| {
            while pending.len() < frame_samples && !is_cancelled() {
                match audio.recv() {
                    Ok(chunk) => pending.extend_from_slice(&chunk),
                    Err(mpsc::RecvError) => break,
                }
            }
            if pending.is_empty() || is_cancelled() {
                return None;
            }
            let take = pending.len().min(frame_samples);
            let mut frame: Vec<f32> = pending.drain(..take).collect();
            frame.resize(frame_samples, 0.0);
            Some(frame)
        },
        |settled, tentative| {
            let _ = events.send(Event::Words {
                id,
                settled: settled.to_owned(),
                tentative: tentative.to_owned(),
            });
        },
        || {
            let _ = events.send(Event::Silent { id });
        },
        is_cancelled,
    )
}
