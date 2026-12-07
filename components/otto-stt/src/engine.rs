//! The recogniser: transcribe.cpp's backends, the loaded model and its
//! session.

// Rust guideline compliant 2026-02-21

use std::path::Path;
use std::sync::OnceLock;

use anyhow::{anyhow, Result};
use transcribe_cpp::{Feature, Model, ModelOptions, Session};

use crate::policy::ModelTraits;

/// Registers transcribe.cpp's backends, once per process.
///
/// The allowed backends are fixed at the first registration, so the GPU
/// ones are registered here, before anything loads; Silero then asks for
/// the CPU when it loads.
///
/// # Errors
///
/// Fails when no compute device registered at all.
pub(crate) fn init_backends() -> Result<()> {
    static INIT: OnceLock<Result<(), String>> = OnceLock::new();
    INIT.get_or_init(|| {
        // Route native and ggml diagnostics into our log; must precede any
        // native call.
        transcribe_cpp::init_logging();
        transcribe_cpp::init_backends_default().map_err(|e| e.to_string())
    })
    .clone()
    .map_err(|e| anyhow!("Failed to initialize transcribe.cpp backends: {e}"))
}

/// A loaded speech model and the session that runs it.
pub(crate) struct Engine {
    pub(crate) session: Session,
    pub(crate) traits: ModelTraits,
    /// The languages the model advertises; empty for a language-agnostic one.
    pub(crate) languages: Vec<String>,
    pub(crate) supports_vocabulary: bool,
}

impl Engine {
    /// Loads the model at `path` on the backend's automatic device.
    ///
    /// # Errors
    ///
    /// Fails when the backends can't start or the model can't be loaded.
    pub(crate) fn load(path: &Path) -> Result<Self> {
        init_backends()?;
        let model = Model::load_with(path, &ModelOptions::default())
            .map_err(|e| anyhow!("Failed to load {}: {e}", path.display()))?;
        let capabilities = model
            .capabilities()
            .map_err(|e| anyhow!("Failed to read model capabilities: {e}"))?;
        tracing::info!(
            arch = %model.arch(),
            backend = %model.backend(),
            streaming = capabilities.supports_streaming,
            languages = ?capabilities.languages,
            "model loaded"
        );
        let traits = ModelTraits {
            streaming: capabilities.supports_streaming,
            long_form: model.supports(Feature::LongForm),
        };
        let supports_vocabulary = model.supports(Feature::Vocabulary);
        let session = model
            .session()
            .map_err(|e| anyhow!("Failed to create a session: {e}"))?;
        Ok(Self {
            session,
            traits,
            languages: capabilities.languages,
            supports_vocabulary,
        })
    }

    /// The language to run with for `requested` (`auto` or a code).
    ///
    /// A model with a single language always runs in it, as Handy's plan
    /// does when that is the only language the person speaks that the model
    /// knows. Otherwise the requested language is used if the model
    /// advertises it, and the model decides when it doesn't.
    pub(crate) fn language_for(&self, requested: &str) -> Option<String> {
        if let [only] = self.languages.as_slice() {
            return Some(only.clone());
        }
        (requested != "auto" && self.languages.iter().any(|l| l == requested))
            .then(|| requested.to_owned())
    }
}
