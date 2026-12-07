//! One dictation: speech frames in, live text out, the final text at stop.
//!
//! Follows Handy's live decode (`src-tauri/src/managers/transcription/live.rs`
//! and `transcription.rs`, github.com/cjpais/Handy, MIT): a streaming model is
//! fed the gated audio as it arrives and finalized at stop; when the stream
//! fails or ends empty, the whole recording is decoded once instead. The text
//! is then cleaned up the same way.

// Rust guideline compliant 2026-02-21

use anyhow::{anyhow, Result};
use transcribe_cpp::{RunOptions, StreamOptions};

use crate::engine::Engine;
use crate::gate::{CaptureVad, Gate, VadPolicy};
use crate::policy::{live_decode, LiveDecode};
use crate::text::{apply_custom_words, normalize_transcription_output, remove_filler_words};
use crate::SAMPLE_RATE;

/// How long a pause after speech ends a dictation, unless asked otherwise.
pub(crate) const STOP_AFTER_SILENCE_MS: u64 = 2000;

/// Handy's default custom-word match threshold.
pub(crate) const WORD_CORRECTION_THRESHOLD: f64 = 0.18;

/// What a dictation is asked for.
#[derive(Clone, Debug)]
pub(crate) struct Options {
    /// `auto` or a language code.
    pub(crate) language: String,
    /// Words to prefer, most important first.
    pub(crate) custom_words: Vec<String>,
    pub(crate) word_correction_threshold: f64,
    pub(crate) filler_word_removal: bool,
    pub(crate) long_form_chunking: bool,
    /// The pause after speech that stops listening, in ms; 0 never stops.
    pub(crate) stop_after_silence_ms: u64,
}

impl Default for Options {
    /// Handy's defaults.
    fn default() -> Self {
        Self {
            language: "auto".to_owned(),
            custom_words: Vec::new(),
            word_correction_threshold: WORD_CORRECTION_THRESHOLD,
            filler_word_removal: true,
            long_form_chunking: true,
            stop_after_silence_ms: STOP_AFTER_SILENCE_MS,
        }
    }
}

/// Runs one dictation to its end.
///
/// `next_frame` yields the microphone in frames of `frame_samples` samples
/// (the last one zero-padded) and `None` at stop. `on_text` gets the settled
/// and tentative text each time the model changes them. After speech, a
/// pause of `options.stop_after_silence_ms` ends the recording as a stop
/// would, and `on_silence` is called. Once `cancelled`
/// answers true after the last frame, nothing more is decoded and the result
/// is `None`.
///
/// # Errors
///
/// Fails when the stream can't start and the decode at stop fails too.
pub(crate) fn run(
    engine: &mut Engine,
    vad: &mut CaptureVad,
    options: &Options,
    mut next_frame: impl FnMut(usize) -> Option<Vec<f32>>,
    mut on_text: impl FnMut(&str, &str),
    mut on_silence: impl FnMut(),
    cancelled: impl Fn() -> bool,
) -> Result<Option<String>> {
    let mode = live_decode(engine.traits, options.long_form_chunking);
    let policy = if mode == LiveDecode::Stream {
        VadPolicy::Streaming
    } else {
        VadPolicy::Offline
    };
    let mut gate = Gate::new(vad, policy);
    let frame_samples = gate.frame_samples();
    let limit = options.stop_after_silence_ms;
    // The next frame, or `None` at stop or once the pause is long enough.
    let mut next_frame = move |gate: &Gate<'_>| {
        if limit > 0 && gate.silence_ms().is_some_and(|ms| ms >= limit) {
            tracing::info!(ms = limit, "stopped after a pause");
            on_silence();
            return None;
        }
        next_frame(frame_samples)
    };

    let language = engine.language_for(&options.language);
    let vocabulary = if engine.supports_vocabulary {
        options.custom_words.clone()
    } else {
        Vec::new()
    };
    let custom_words_prompted = !vocabulary.is_empty();
    let run_options = RunOptions {
        language: language.clone(),
        vocabulary,
        ..Default::default()
    };
    tracing::info!(?mode, ?language, "dictation started");

    let mut streamed = None;
    if mode == LiveDecode::Stream {
        // StreamOptions::default() is CommitPolicy::Auto and lets the family
        // pick its own streaming strategy, as in Handy.
        match engine
            .session
            .stream(&run_options, &StreamOptions::default())
        {
            Ok(mut stream) => {
                let mut failed = false;
                while let Some(frame) = next_frame(&gate) {
                    let Some(speech) = gate.push(&frame) else {
                        continue;
                    };
                    if failed {
                        continue;
                    }
                    match stream.feed(speech) {
                        Ok(update) if update.committed_changed || update.tentative_changed => {
                            let text = stream.text();
                            on_text(&text.committed, &text.tentative);
                        }
                        Ok(_) => {}
                        Err(e) => {
                            tracing::warn!(error = %e, "stream feed failed; decoding at stop");
                            failed = true;
                        }
                    }
                }
                if !failed && !cancelled() {
                    match stream.finalize() {
                        // After finalize the committed text is the whole text.
                        Ok(_) => streamed = Some(stream.text().full),
                        Err(e) => tracing::warn!(error = %e, "stream finalize failed"),
                    }
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "stream failed to start; decoding at stop");
                while let Some(frame) = next_frame(&gate) {
                    let _ = gate.push(&frame);
                }
            }
        }
    } else {
        // Chunked decoding while recording isn't ported yet: these models
        // are decoded once at stop.
        while let Some(frame) = next_frame(&gate) {
            let _ = gate.push(&frame);
        }
    }

    let mut samples = gate.finish();
    if cancelled() {
        tracing::info!("dictation cancelled");
        return Ok(None);
    }
    let raw = match streamed {
        Some(text) if !text.trim().is_empty() => text,
        _ if samples.is_empty() => String::new(),
        _ => {
            // A stream can miss what a run over the whole recording finds.
            if mode == LiveDecode::Stream {
                tracing::info!("live transcription produced no text; decoding the recording");
            }
            // Handy pads a recording shorter than a second to 1.25 s.
            if samples.len() < SAMPLE_RATE as usize {
                samples.resize(SAMPLE_RATE as usize * 5 / 4, 0.0);
            }
            engine
                .session
                .run(&samples, &run_options)
                .map_err(|e| anyhow!("Transcription failed: {e}"))?
                .text
        }
    };

    Ok(Some(clean_up(
        raw,
        options,
        custom_words_prompted,
        language.as_deref(),
    )))
}

/// Handy's clean-up of the final text: custom words (unless the model was
/// already given them), filler words, stutters and spacing. Text with no
/// letters or digits, such as a lone ".", becomes empty.
fn clean_up(
    raw: String,
    options: &Options,
    custom_words_prompted: bool,
    language: Option<&str>,
) -> String {
    let corrected = if !options.custom_words.is_empty() && !custom_words_prompted {
        apply_custom_words(
            &raw,
            &options.custom_words,
            options.word_correction_threshold,
        )
    } else {
        raw
    };
    let without_fillers =
        remove_filler_words(&corrected, language, &None, options.filler_word_removal);
    let text = normalize_transcription_output(&without_fillers);
    if text.chars().any(char::is_alphanumeric) {
        text
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_up_removes_fillers_in_a_known_language() {
        let text = clean_up(
            "Um, so I I I think".to_owned(),
            &Options::default(),
            false,
            Some("en"),
        );
        assert_eq!(text, "So I think");
    }

    #[test]
    fn clean_up_drops_punctuation_only_text() {
        assert_eq!(
            clean_up(".".to_owned(), &Options::default(), false, Some("en")),
            ""
        );
    }

    #[test]
    fn clean_up_skips_custom_words_the_model_was_given() {
        let options = Options {
            custom_words: vec!["ChargeBee".to_owned()],
            ..Options::default()
        };
        assert_eq!(
            clean_up("Charge B".to_owned(), &options, true, Some("en")),
            "Charge B"
        );
        assert_eq!(
            clean_up("Charge B".to_owned(), &options, false, Some("en")),
            "ChargeBee"
        );
    }
}
