//! Which model a dictation runs on: `model` in `dictation.toml` (the
//! Settings app's Dictation pane writes it), a catalogue id, read as each
//! dictation starts, so a change applies to the next one. `--model` and
//! `--vad` on the command line override it.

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

/// The catalogue id `dictation.toml` picks, or the default.
pub(crate) fn chosen_id() -> String {
    otto_foundations::xdg::otto_config_file("dictation.toml")
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| id_in(&text))
        .unwrap_or_else(|| DEFAULT_MODEL.to_owned())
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
            let id = chosen_id();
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
}
