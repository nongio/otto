//! otto-stt: Otto's speech-to-text service.
//!
//! With no arguments it serves `org.otto.Dictation1` on the session bus.
//! `otto-stt --wav <file>` dictates a 16 kHz mono WAV as if it were the
//! microphone, printing the live text to stderr and the final text to stdout.

// Rust guideline compliant 2026-02-21

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

mod capture;
mod dictation;
mod engine;
mod gate;
mod levels;
mod policy;
mod service;
mod soundex;
mod text;
mod vad;
mod wav;
mod worker;

/// The sample rate of everything the recogniser and the VAD take.
pub(crate) const SAMPLE_RATE: u32 = 16_000;

/// The default model: Parakeet Unified English 0.6B, as chosen in Handy.
const DEFAULT_MODEL: &str = "parakeet-unified-en-0.6b-Q8_0.gguf";
/// Silero VAD v6.2, as Handy ships it.
const VAD_MODEL: &str = "silero-vad-v6.2-F32.gguf";

const USAGE: &str = "usage: otto-stt [--model <gguf>] [--vad <gguf>]\n       otto-stt --wav <file> [--model <gguf>] [--vad <gguf>] [--language <code|auto>] [--word <custom word>]...";

fn main() -> Result<()> {
    otto_foundations::logging::init("otto_stt=info");

    let mut wav_path = None;
    let mut model = None;
    let mut vad_model = None;
    let mut options = dictation::Options::default();
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .with_context(|| format!("{} needs a value\n{USAGE}", arg.to_string_lossy()))
        };
        match arg.to_str() {
            Some("--wav") => wav_path = Some(PathBuf::from(value()?)),
            Some("--model") => model = Some(PathBuf::from(value()?)),
            Some("--vad") => vad_model = Some(PathBuf::from(value()?)),
            Some("--language") => options.language = value()?.to_string_lossy().into_owned(),
            Some("--word") => options
                .custom_words
                .push(value()?.to_string_lossy().into_owned()),
            _ => bail!("unknown argument {}\n{USAGE}", arg.to_string_lossy()),
        }
    }
    let speech_dir = speech_dir()?;
    let models = worker::Models {
        model: model.unwrap_or_else(|| speech_dir.join(DEFAULT_MODEL)),
        vad: vad_model.unwrap_or_else(|| speech_dir.join(VAD_MODEL)),
    };

    match wav_path {
        Some(wav_path) => {
            let text = dictate_wav(&wav_path, &models, &options)?;
            println!("{text}");
            Ok(())
        }
        None => tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .context("starting the async runtime")?
            .block_on(service::serve(models)),
    }
}

/// Where models are kept: `$XDG_DATA_HOME/otto/speech`.
fn speech_dir() -> Result<PathBuf> {
    otto_foundations::xdg::data_home()
        .map(|data| data.join("otto/speech"))
        .context("neither XDG_DATA_HOME nor HOME is set")
}

/// Dictates the WAV at `wav_path` frame by frame, as the microphone would
/// deliver it.
fn dictate_wav(
    wav_path: &Path,
    models: &worker::Models,
    options: &dictation::Options,
) -> Result<String> {
    let bytes =
        std::fs::read(wav_path).with_context(|| format!("reading {}", wav_path.display()))?;
    let pcm = wav::samples(&bytes).with_context(|| format!("reading {}", wav_path.display()))?;

    let started = std::time::Instant::now();
    let mut engine = engine::Engine::load(&models.model)?;
    let mut vad =
        gate::CaptureVad::new(vad::SileroVad::new(&models.vad, vad::SILERO_VAD_THRESHOLD)?);
    tracing::info!(elapsed_ms = started.elapsed().as_millis(), "models loaded");

    let started = std::time::Instant::now();
    let mut position = 0;
    let text = dictation::run(
        &mut engine,
        &mut vad,
        options,
        |frame_samples| {
            let rest = pcm.get(position..).filter(|r| !r.is_empty())?;
            let take = rest.len().min(frame_samples);
            position += take;
            let mut frame = rest[..take].to_vec();
            frame.resize(frame_samples, 0.0);
            Some(frame)
        },
        |settled, tentative| eprintln!("… {settled}\x1b[2m{tentative}\x1b[0m"),
        || false,
    )?
    .unwrap_or_default();
    tracing::info!(
        audio_ms = pcm.len() as u64 * 1000 / u64::from(SAMPLE_RATE),
        elapsed_ms = started.elapsed().as_millis(),
        "dictation finished"
    );
    Ok(text)
}
