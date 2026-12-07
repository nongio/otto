//! The models otto-stt can download: Handy's catalogue (`catalog.json`,
//! copied from github.com/cjpais/Handy, MIT), pinned to the revisions it
//! names on handy-computer's Hugging Face repositories.
//!
//! The speech models offered are the ones Handy curates, in its order, each
//! at the quantisation the catalogue declares for it (Handy's default file).
//! The Silero VAD comes from the same catalogue.

// Rust guideline compliant 2026-02-21

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

use serde::Deserialize;

/// The catalogue schema this file is read with.
const SCHEMA: u32 = 2;
/// The model a dictation uses when none was picked: Handy's default.
pub(crate) const DEFAULT_MODEL: &str = "parakeet-unified-en-0.6b";
/// The voice activity detector every dictation needs.
const VAD_MODEL: &str = "silero-vad-v6.2";

/// One downloadable model at the quantisation otto-stt uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Model {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) description: String,
    /// ISO 639-1 codes, as the catalogue lists them.
    pub(crate) languages: Vec<String>,
    pub(crate) repository: String,
    pub(crate) revision: String,
    pub(crate) file: File,
}

/// One file of a model's repository.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct File {
    pub(crate) filename: String,
    pub(crate) size: u64,
    pub(crate) sha256: String,
}

impl Model {
    /// Where the file is fetched from, at the pinned revision.
    pub(crate) fn url(&self) -> String {
        format!(
            "https://huggingface.co/{}/resolve/{}/{}",
            self.repository, self.revision, self.file.filename
        )
    }

    /// Whether the file is in `dir`, whole.
    pub(crate) fn is_in(&self, dir: &Path) -> bool {
        std::fs::metadata(dir.join(&self.file.filename))
            .is_ok_and(|meta| meta.is_file() && meta.len() == self.file.size)
    }
}

#[derive(Deserialize)]
struct Root {
    schema: u32,
    models: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    name: String,
    #[serde(default)]
    description: String,
    repository: String,
    revision: String,
    #[serde(default)]
    languages: Vec<String>,
    quant: String,
    role: String,
    #[serde(default)]
    curated: bool,
    files: BTreeMap<String, File>,
}

impl Entry {
    fn model(&self) -> Option<Model> {
        let file = self.files.get(&self.quant)?.clone();
        // A file in a subfolder of the repository isn't one Handy offers.
        if file.filename.contains('/') {
            return None;
        }
        Some(Model {
            id: self.id.clone(),
            name: self.name.clone(),
            description: self.description.clone(),
            languages: self.languages.clone(),
            repository: self.repository.clone(),
            revision: self.revision.clone(),
            file,
        })
    }
}

static ROOT: LazyLock<Root> = LazyLock::new(|| {
    let root: Root = serde_json::from_str(include_str!("catalog.json"))
        .expect("the bundled catalog.json parses");
    assert_eq!(
        root.schema, SCHEMA,
        "the bundled catalog.json has another schema"
    );
    root
});

static SPEECH: LazyLock<Vec<Model>> = LazyLock::new(|| {
    ROOT.models
        .iter()
        .filter(|entry| entry.role == "asr" && entry.curated)
        .filter_map(Entry::model)
        .collect()
});

static VAD: LazyLock<Model> = LazyLock::new(|| {
    ROOT.models
        .iter()
        .find(|entry| entry.id == VAD_MODEL)
        .and_then(Entry::model)
        .expect("the bundled catalog.json names the Silero VAD")
});

/// The speech models on offer, Handy's recommendation first.
pub(crate) fn speech_models() -> &'static [Model] {
    &SPEECH
}

/// The speech model with `id`, if it is on offer.
pub(crate) fn speech_model(id: &str) -> Option<&'static Model> {
    SPEECH.iter().find(|model| model.id == id)
}

/// The voice activity detector.
pub(crate) fn vad() -> &'static Model {
    &VAD
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_and_the_vad_are_in_the_catalogue() {
        let default = speech_model(DEFAULT_MODEL).expect("the default is offered");
        assert_eq!(default.file.filename, "parakeet-unified-en-0.6b-Q8_0.gguf");
        assert_eq!(speech_models()[0].id, DEFAULT_MODEL);
        assert_eq!(vad().file.filename, "silero-vad-v6.2-F32.gguf");
    }

    #[test]
    fn only_curated_speech_models_are_offered() {
        assert!(speech_models().len() > 10);
        assert!(speech_model("silero-vad-v6.2").is_none());
        assert!(speech_model("canary-1b").is_none(), "not curated");
        let mut ids: Vec<_> = speech_models().iter().map(|m| &m.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), speech_models().len());
    }

    #[test]
    fn urls_are_pinned_to_the_revision() {
        let vad = vad();
        assert_eq!(
            vad.url(),
            format!(
                "https://huggingface.co/handy-computer/silero-vad-v6.2-gguf/resolve/{}/silero-vad-v6.2-F32.gguf",
                vad.revision
            )
        );
    }
}
