//! Voice activity detection: which microphone frames are speech.
//!
//! Ported from Handy (`src-tauri/src/audio_toolkit/vad/mod.rs`,
//! github.com/cjpais/Handy, MIT), with Handy's timings.

// Rust guideline compliant 2026-02-21

use anyhow::Result;

use crate::SAMPLE_RATE;

mod silero;
mod smoothed;

pub(crate) use silero::{SileroVad, SILERO_VAD_THRESHOLD};
pub(crate) use smoothed::SmoothedVad;

/// Audio kept from before speech is confirmed.
pub(crate) const VAD_PREFILL_MS: u64 = 450;
/// Audio kept after speech ends, for a model decoded once at stop.
pub(crate) const VAD_OFFLINE_HANGOVER_MS: u64 = 450;
/// Audio kept after speech ends, for a streaming model.
pub(crate) const VAD_STREAMING_HANGOVER_MS: u64 = 1650;
/// Speech needed before it counts as speech.
pub(crate) const VAD_ONSET_MS: u64 = 60;

/// Converts a VAD timing to whole detector frames, rounding up.
pub(crate) const fn frames_for_duration_ms(duration_ms: u64, frame_samples: usize) -> usize {
    assert!(frame_samples > 0, "VAD frame size must be non-zero");
    let numerator = duration_ms * SAMPLE_RATE as u64;
    let denominator = frame_samples as u64 * 1000;
    numerator.div_ceil(denominator) as usize
}

/// A detector's decision on one frame.
pub(crate) enum VadFrame<'a> {
    /// Speech: may aggregate several frames (prefill + current + hangover).
    Speech(&'a [f32]),
    /// Non-speech (silence, noise), which is dropped.
    Noise,
}

impl VadFrame<'_> {
    #[inline]
    pub(crate) fn is_speech(&self) -> bool {
        matches!(self, VadFrame::Speech(_))
    }
}

/// A frame-by-frame voice detector.
pub(crate) trait VoiceActivityDetector: Send {
    /// Feeds one detector-sized frame and returns whether to keep it.
    fn push_frame<'a>(&'a mut self, frame: &'a [f32]) -> Result<VadFrame<'a>>;

    /// Mono 16 kHz samples per decision.
    fn frame_samples(&self) -> usize;

    /// Sets the post-speech tail, for detectors that smooth.
    fn set_hangover_frames(&mut self, _frames: usize) {}

    fn is_voice(&mut self, frame: &[f32]) -> Result<bool> {
        Ok(self.push_frame(frame)?.is_speech())
    }

    /// The state at the end of a recording, for the log. It never changes
    /// what the detector emits.
    fn tail_report(&self) -> Option<VadTailReport> {
        None
    }

    fn reset(&mut self) {}
}

/// A smoothing detector's state at the end of a recording.
///
/// Voiced frames in the withheld tail suggest, but don't prove, a last word
/// cut off at the stop.
#[derive(Debug, Clone, Copy)]
pub(crate) struct VadTailReport {
    /// Trailing frames buffered but never emitted.
    pub(crate) withheld_frames: usize,
    /// How many of those the inner detector judged voiced.
    pub(crate) withheld_voiced_frames: usize,
    pub(crate) in_speech: bool,
    /// Voiced frames counted toward an onset not yet confirmed.
    pub(crate) onset_counter: usize,
    pub(crate) hangover_counter: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_profiles_preserve_silero_timings() {
        assert_eq!(frames_for_duration_ms(VAD_PREFILL_MS, 512), 15);
        assert_eq!(frames_for_duration_ms(VAD_OFFLINE_HANGOVER_MS, 512), 15);
        assert_eq!(frames_for_duration_ms(VAD_STREAMING_HANGOVER_MS, 512), 52);
        assert_eq!(frames_for_duration_ms(VAD_ONSET_MS, 512), 2);
    }
}
