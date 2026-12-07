//! The speech gate: what of the microphone reaches the recogniser.
//!
//! Ported from Handy's capture sink (`src-tauri/src/audio_toolkit/audio/sink.rs`,
//! github.com/cjpais/Handy, MIT): audio arrives in whole detector frames, the
//! smoothed detector keeps speech with its pre-roll and hangover, and noise
//! is dropped.

// Rust guideline compliant 2026-02-21

use crate::vad::{
    frames_for_duration_ms, SileroVad, SmoothedVad, VadFrame, VoiceActivityDetector,
    VAD_OFFLINE_HANGOVER_MS, VAD_ONSET_MS, VAD_PREFILL_MS, VAD_STREAMING_HANGOVER_MS,
};
use crate::SAMPLE_RATE;

/// How frames are filtered for one recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VadPolicy {
    /// Every frame is kept.
    Disabled,
    /// The hangover for a model decoded at stop or in chunks.
    Offline,
    /// The longer hangover for a streaming model.
    Streaming,
}

/// The resident detector and the two hangover tails it is given, one per
/// policy. The policies never run at once, so one detector is reconfigured
/// for each recording rather than two kept loaded.
pub(crate) struct CaptureVad {
    detector: SmoothedVad,
    offline_hangover_frames: usize,
    streaming_hangover_frames: usize,
}

impl CaptureVad {
    /// Silero, smoothed with Handy's pre-roll, onset and hangovers.
    pub(crate) fn new(silero: SileroVad) -> Self {
        let frame_samples = silero.frame_samples();
        Self {
            detector: SmoothedVad::new(
                Box::new(silero),
                frames_for_duration_ms(VAD_PREFILL_MS, frame_samples),
                frames_for_duration_ms(VAD_OFFLINE_HANGOVER_MS, frame_samples),
                frames_for_duration_ms(VAD_ONSET_MS, frame_samples),
            ),
            offline_hangover_frames: frames_for_duration_ms(VAD_OFFLINE_HANGOVER_MS, frame_samples),
            streaming_hangover_frames: frames_for_duration_ms(
                VAD_STREAMING_HANGOVER_MS,
                frame_samples,
            ),
        }
    }
}

/// One recording's speech gate.
pub(crate) struct Gate<'a> {
    vad: &'a mut CaptureVad,
    policy: VadPolicy,
    /// Every sample kept, for a decode of the whole recording at stop.
    samples: Vec<f32>,
    /// Whether any speech got through yet.
    heard: bool,
    /// Frames dropped as noise since the last speech.
    quiet_frames: usize,
    /// How long the detector keeps passing frames after speech ends.
    hangover_ms: u64,
}

impl<'a> Gate<'a> {
    /// A gate over `vad`, reset for a new recording with the hangover
    /// `policy` asks for, so nothing carries over from the last one.
    pub(crate) fn new(vad: &'a mut CaptureVad, policy: VadPolicy) -> Self {
        let hangover_ms = match policy {
            VadPolicy::Streaming => VAD_STREAMING_HANGOVER_MS,
            VadPolicy::Offline => VAD_OFFLINE_HANGOVER_MS,
            VadPolicy::Disabled => 0,
        };
        if policy != VadPolicy::Disabled {
            let hangover = match policy {
                VadPolicy::Streaming => vad.streaming_hangover_frames,
                VadPolicy::Offline | VadPolicy::Disabled => vad.offline_hangover_frames,
            };
            vad.detector.set_hangover_frames(hangover);
            vad.detector.reset();
        }
        Self {
            vad,
            policy,
            samples: Vec::new(),
            heard: false,
            quiet_frames: 0,
            hangover_ms,
        }
    }

    /// How long it has been quiet since the last speech, counting the
    /// hangover the detector still passed on; `None` until someone spoke.
    pub(crate) fn silence_ms(&self) -> Option<u64> {
        let frame_ms = self.frame_samples() as u64 * 1000 / u64::from(SAMPLE_RATE);
        (self.heard && self.quiet_frames > 0)
            .then(|| self.hangover_ms + self.quiet_frames as u64 * frame_ms)
    }

    /// Samples per detector frame: the size [`Gate::push`] takes.
    pub(crate) fn frame_samples(&self) -> usize {
        self.vad.detector.frame_samples()
    }

    /// Feeds one frame of exactly [`Gate::frame_samples`] samples and returns
    /// the speech it releases, if any. A short last frame must be padded
    /// with zeros; at most one frame of silence then reaches the recording.
    pub(crate) fn push(&mut self, frame: &[f32]) -> Option<&[f32]> {
        let start = self.samples.len();
        if self.policy == VadPolicy::Disabled {
            self.samples.extend_from_slice(frame);
        } else {
            // A detector error keeps the frame, as Handy does.
            match self
                .vad
                .detector
                .push_frame(frame)
                .unwrap_or(VadFrame::Speech(frame))
            {
                VadFrame::Speech(speech) => {
                    self.heard = true;
                    self.quiet_frames = 0;
                    self.samples.extend_from_slice(speech);
                }
                VadFrame::Noise => {
                    self.quiet_frames += 1;
                    return None;
                }
            }
        }
        Some(&self.samples[start..])
    }

    /// Ends the recording and returns every sample kept.
    pub(crate) fn finish(self) -> Vec<f32> {
        if self.policy != VadPolicy::Disabled {
            if let Some(report) = self.vad.detector.tail_report() {
                tracing::debug!(
                    withheld_frames = report.withheld_frames,
                    withheld_ms =
                        report.withheld_frames * self.frame_samples() * 1000 / SAMPLE_RATE as usize,
                    withheld_voiced = report.withheld_voiced_frames,
                    in_speech = report.in_speech,
                    onset_counter = report.onset_counter,
                    hangover_counter = report.hangover_counter,
                    "VAD at stop"
                );
            }
        }
        self.samples
    }
}
