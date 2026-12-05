//! Silero VAD through transcribe.cpp, on the CPU.
//!
//! Ported from Handy (`src-tauri/src/audio_toolkit/vad/silero.rs`,
//! github.com/cjpais/Handy, MIT). Handy runs it in its main process with
//! CPU backends only; here the process also hosts the recogniser, so the
//! backends are registered once in `engine` and the model is pinned to the
//! CPU at load.

// Rust guideline compliant 2026-02-21

use std::path::Path;

use anyhow::{anyhow, bail, Result};
use transcribe_cpp::{Backend, Model, ModelOptions, VadSession, VadSessionOptions};

use super::{VadFrame, VoiceActivityDetector};
use crate::SAMPLE_RATE;

/// Silero's speech probability above which a frame is voiced, as in Handy.
pub(crate) const SILERO_VAD_THRESHOLD: f32 = 0.3;

pub(crate) struct SileroVad {
    session: VadSession,
    frame_samples: usize,
    threshold: f32,
}

impl SileroVad {
    /// Loads the Silero model at `model_path`.
    ///
    /// # Errors
    ///
    /// Fails when the threshold is outside 0–1, or the model can't be loaded
    /// or isn't a 16 kHz VAD model.
    pub(crate) fn new(model_path: &Path, threshold: f32) -> Result<Self> {
        if !(0.0..=1.0).contains(&threshold) {
            bail!("threshold must be between 0.0 and 1.0");
        }
        let model = Model::load_with(
            model_path,
            &ModelOptions {
                backend: Backend::Cpu,
                device: None,
                ..Default::default()
            },
        )
        .map_err(|e| anyhow!("Failed to load VAD model: {e}"))?;

        let info = model
            .vad_info()
            .map_err(|e| anyhow!("Model does not support VAD: {e}"))?;
        if info.sample_rate != SAMPLE_RATE as i32 || info.frame_samples <= 0 {
            bail!(
                "unsupported VAD model: {} Hz, {} samples per frame",
                info.sample_rate,
                info.frame_samples
            );
        }

        // The session keeps the native model alive on its own.
        let session = model
            .vad_session_with(&VadSessionOptions { n_threads: 1 })
            .map_err(|e| anyhow!("Failed to create VAD session: {e}"))?;

        Ok(Self {
            session,
            frame_samples: info.frame_samples as usize,
            threshold,
        })
    }

    /// One speech probability per frame of `frames`, which must be whole
    /// frames. Scoring carries on from the frames scored before.
    fn score(&mut self, frames: &[f32]) -> Result<Vec<f32>> {
        if !frames.len().is_multiple_of(self.frame_samples) {
            bail!(
                "expected whole {}-sample frames, got {} samples",
                self.frame_samples,
                frames.len()
            );
        }
        let result = self
            .session
            .stream_feed(frames)
            .map_err(|e| anyhow!("Silero VAD error: {e}"))?;

        // Whole frames in must score exactly that many frames; anything else
        // means the stream is out of step with the caller's framing.
        let expected = frames.len() / self.frame_samples;
        if result.probs.len() != expected {
            bail!(
                "Silero VAD returned {} probabilities for {expected} frames",
                result.probs.len()
            );
        }
        Ok(result.probs)
    }
}

impl VoiceActivityDetector for SileroVad {
    fn push_frame<'a>(&'a mut self, frame: &'a [f32]) -> Result<VadFrame<'a>> {
        if frame.len() != self.frame_samples {
            bail!(
                "expected {} samples, got {}",
                self.frame_samples,
                frame.len()
            );
        }
        if self.score(frame)?[0] > self.threshold {
            Ok(VadFrame::Speech(frame))
        } else {
            Ok(VadFrame::Noise)
        }
    }

    fn frame_samples(&self) -> usize {
        self.frame_samples
    }

    fn reset(&mut self) {
        // Clear the LSTM state and frame context so a new recording doesn't
        // inherit recurrent context from the previous one.
        self.session.stream_reset();
    }
}
