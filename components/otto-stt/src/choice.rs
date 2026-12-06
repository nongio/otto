//! Which model a dictation runs on: `model` in `dictation.toml` (the
//! Settings app's Dictation pane writes it), a catalogue id, read as each
//! dictation starts, so a change applies to the next one. `--model` and
//! `--vad` on the command line override it.
//!
//! With no `model` set, the recommended model is the first in Handy's order
//! that hears the language and isn't much bigger than Handy's default; for
//! English, or when the language is unknown, Handy's default. It is used
//! when downloaded, else the first model that is, so the first download
//! works without picking it too.

// Rust guideline compliant 2026-02-21

use std::path::{Path, PathBuf};

use anyhow::{bail, Result};

use crate::catalog::{self, DEFAULT_MODEL};
use crate::worker::Models;

/// Model files given on the command line, used instead of the catalogue's.
#[derive(Debug, Clone, Default)]
pub(crate) struct Overrides {
    pub(crate) model: Option<PathBuf>,
    pub(crate) vad: Option<PathBuf>,
}

/// The most a recommended model may weigh, as a download: about Handy's
/// default.
const RECOMMENDED_MAX_SIZE: u64 = 1_000_000_000;

/// The catalogue id of the model the next dictation runs on, with the
/// models in `dir`.
pub(crate) fn chosen_id(dir: &Path) -> String {
    let text = otto_foundations::xdg::otto_config_file("dictation.toml")
        .and_then(|path| std::fs::read_to_string(path).ok())
        .unwrap_or_default();
    if let Some(id) = id_in(&text) {
        return id;
    }
    let language = language_in(&text).or_else(env_language);
    let recommended = recommended(language.as_deref());
    if recommended.is_in(dir) {
        return recommended.id.clone();
    }
    catalog::speech_models()
        .iter()
        .find(|model| model.is_in(dir))
        .unwrap_or(recommended)
        .id
        .clone()
}

/// The model to download first for `language`, an ISO 639-1 code.
pub(crate) fn recommended(language: Option<&str>) -> &'static catalog::Model {
    let default = catalog::speech_model(DEFAULT_MODEL).expect("the default is offered");
    let Some(language) = language.filter(|language| *language != "en" && *language != "auto")
    else {
        return default;
    };
    catalog::speech_models()
        .iter()
        .find(|model| model.file.size <= RECOMMENDED_MAX_SIZE && hears(model, language))
        .unwrap_or(default)
}

/// Whether `model` lists `language`; the catalogue writes some as `it-IT`.
fn hears(model: &catalog::Model, language: &str) -> bool {
    model
        .languages
        .iter()
        .any(|listed| listed.split('-').next() == Some(language))
}

/// The `language` key of a `dictation.toml`, when it names one.
fn language_in(text: &str) -> Option<String> {
    let table = text.parse::<toml::Table>().ok()?;
    let language = table.get("language")?.as_str()?.trim();
    (!language.is_empty()).then(|| language.to_owned())
}

/// The session's language, from the locale variables as POSIX orders them.
fn env_language() -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty())
        .and_then(|value| language_of(&value))
}

/// The language part of a POSIX locale such as `it_IT.UTF-8`.
fn language_of(locale: &str) -> Option<String> {
    let language = locale.split(['_', '.', '@']).next()?.to_ascii_lowercase();
    ((2..=3).contains(&language.len()) && language.chars().all(|c| c.is_ascii_lowercase()))
        .then_some(language)
}

/// The `model` key of a `dictation.toml`, when it names a model on offer.
fn id_in(text: &str) -> Option<String> {
    let table = text.parse::<toml::Table>().ok()?;
    let id = table.get("model")?.as_str()?.trim();
    catalog::speech_model(id).map(|model| model.id.clone())
}

/// The model to name and the files to load for the next dictation.
///
/// # Errors
///
/// When a catalogue file it needs isn't downloaded.
pub(crate) fn resolve(dir: &Path, overrides: &Overrides) -> Result<(String, Models)> {
    let model = match &overrides.model {
        Some(path) => (
            path.file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default(),
            path.clone(),
        ),
        None => {
            let id = chosen_id(dir);
            let model = catalog::speech_model(&id).expect("chosen ids are on offer");
            if !model.is_in(dir) {
                bail!("{} isn't downloaded", model.name);
            }
            (id, dir.join(&model.file.filename))
        }
    };
    let vad = match &overrides.vad {
        Some(path) => path.clone(),
        None => {
            let vad = catalog::vad();
            if !vad.is_in(dir) {
                bail!("the voice activity detector isn't downloaded");
            }
            dir.join(&vad.file.filename)
        }
    };
    Ok((
        model.0,
        Models {
            model: model.1,
            vad,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_model_key_must_name_a_model_on_offer() {
        assert_eq!(
            id_in("model = \"whisper-small\"\nlanguage = \"it\"").as_deref(),
            Some("whisper-small")
        );
        assert_eq!(id_in("model = \"no-such-model\""), None);
        assert_eq!(id_in("language = \"it\""), None);
        assert_eq!(id_in("not toml ["), None);
    }

    #[test]
    fn english_gets_handys_default_and_other_languages_a_model_that_hears_them() {
        assert_eq!(recommended(None).id, DEFAULT_MODEL);
        assert_eq!(recommended(Some("en")).id, DEFAULT_MODEL);
        assert_eq!(recommended(Some("auto")).id, DEFAULT_MODEL);
        for language in ["it", "de", "fr", "es", "ja", "ru"] {
            let model = recommended(Some(language));
            assert!(hears(model, language), "{language}: {}", model.id);
            assert!(
                model.file.size <= RECOMMENDED_MAX_SIZE,
                "{language}: {}",
                model.id
            );
        }
        assert_eq!(recommended(Some("xx")).id, DEFAULT_MODEL);
    }

    #[test]
    fn the_language_comes_from_the_file_or_the_locale() {
        assert_eq!(language_in("language = \"it\"").as_deref(), Some("it"));
        assert_eq!(language_in("language = \"\""), None);
        assert_eq!(language_of("it_IT.UTF-8").as_deref(), Some("it"));
        assert_eq!(language_of("de_DE@euro").as_deref(), Some("de"));
        assert_eq!(language_of("C.UTF-8"), None);
        assert_eq!(language_of("POSIX"), None);
    }
}
