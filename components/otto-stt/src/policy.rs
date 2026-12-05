//! How audio is decoded: the one place the model's traits choose between
//! streaming, chunking at pauses and a single run.
//!
//! Ported from Handy (`src-tauri/src/managers/transcription/policy.rs`,
//! github.com/cjpais/Handy, MIT).

// Rust guideline compliant 2026-02-21

/// What a model can do that decides how its audio is decoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ModelTraits {
    /// Decodes audio incrementally as it is recorded.
    pub(crate) streaming: bool,
    /// Keeps its accuracy on audio longer than its native window in one run.
    pub(crate) long_form: bool,
}

/// How a recording is decoded while it is still going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LiveDecode {
    /// The model decodes the audio as it arrives.
    Stream,
    /// Long audio is cut at pauses and each chunk decoded once its cut is
    /// certain.
    Chunked,
    /// Nothing until the recording stops; then it is decoded in one run.
    None,
}

/// Streaming wins: a streaming model handles long audio itself. Otherwise
/// long audio is chunked unless the model keeps its accuracy on it.
pub(crate) fn live_decode(model: ModelTraits, long_form_chunking: bool) -> LiveDecode {
    if model.streaming {
        LiveDecode::Stream
    } else if long_form_chunking && !model.long_form {
        LiveDecode::Chunked
    } else {
        LiveDecode::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STREAMING: ModelTraits = ModelTraits {
        streaming: true,
        long_form: false,
    };
    const OFFLINE: ModelTraits = ModelTraits {
        streaming: false,
        long_form: false,
    };
    const LONG_FORM: ModelTraits = ModelTraits {
        streaming: false,
        long_form: true,
    };

    #[test]
    fn a_streaming_model_streams_whatever_the_setting() {
        assert_eq!(live_decode(STREAMING, true), LiveDecode::Stream);
        assert_eq!(live_decode(STREAMING, false), LiveDecode::Stream);
    }

    #[test]
    fn an_offline_model_is_chunked_when_chunking_is_on() {
        assert_eq!(live_decode(OFFLINE, true), LiveDecode::Chunked);
        assert_eq!(live_decode(OFFLINE, false), LiveDecode::None);
    }

    #[test]
    fn a_long_form_model_is_decoded_once() {
        assert_eq!(live_decode(LONG_FORM, true), LiveDecode::None);
    }
}
