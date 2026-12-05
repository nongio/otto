//! The sounds a dictation makes when the microphone opens and closes, as
//! Handy's audio feedback plays them (its marimba sounds, bundled). They are
//! off unless `sounds = true` in `dictation.toml`, read as each dictation
//! starts.
//!
//! They play through `pw-cat` as event sounds, from copies written once to
//! the runtime folder: the files are inside the binary, so nothing has to
//! be installed beside it.

// Rust guideline compliant 2026-02-21

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// Which sound to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sound {
    /// The microphone opened.
    Start,
    /// The microphone closed, with the text to come.
    Stop,
}

impl Sound {
    fn name(self) -> &'static str {
        match self {
            Self::Start => "start.wav",
            Self::Stop => "stop.wav",
        }
    }

    fn bytes(self) -> &'static [u8] {
        match self {
            Self::Start => include_bytes!("../sounds/start.wav"),
            Self::Stop => include_bytes!("../sounds/stop.wav"),
        }
    }
}

/// Whether `dictation.toml` asks for the sounds.
pub(crate) fn wanted() -> bool {
    otto_foundations::xdg::otto_config_file("dictation.toml")
        .and_then(|path| std::fs::read_to_string(path).ok())
        .is_some_and(|text| wanted_in(&text))
}

/// The `sounds` key of a `dictation.toml`; off when unset.
fn wanted_in(text: &str) -> bool {
    text.parse::<toml::Table>()
        .ok()
        .and_then(|table| table.get("sounds")?.as_bool())
        .unwrap_or(false)
}

/// Plays `sound` without waiting for it.
pub(crate) fn play(sound: Sound) {
    let Some(dir) = folder() else {
        return;
    };
    let path = dir.join(sound.name());
    std::thread::spawn(move || {
        let status = Command::new("pw-cat")
            .args(["--playback", "--media-role", "Event"])
            .arg(&path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if let Err(error) = status {
            tracing::debug!(%error, "could not run pw-cat");
        }
    });
}

/// The folder the sounds are written to, the first time one is wanted.
fn folder() -> Option<&'static PathBuf> {
    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOLDER
        .get_or_init(|| {
            let dir = otto_foundations::xdg::runtime_dir()?.join("otto-stt");
            let written = std::fs::create_dir_all(&dir).and_then(|()| {
                [Sound::Start, Sound::Stop]
                    .into_iter()
                    .try_for_each(|sound| std::fs::write(dir.join(sound.name()), sound.bytes()))
            });
            match written {
                Ok(()) => Some(dir),
                Err(error) => {
                    tracing::warn!(%error, dir = %dir.display(), "can't write the dictation sounds");
                    None
                }
            }
        })
        .as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sounds_are_off_unless_asked_for() {
        assert!(!wanted_in(""));
        assert!(!wanted_in("model = \"x\""));
        assert!(!wanted_in("sounds = \"yes\""));
        assert!(wanted_in("sounds = true"));
        assert!(!wanted_in("sounds = false"));
    }

    #[test]
    fn the_bundled_sounds_are_wav() {
        for sound in [Sound::Start, Sound::Stop] {
            assert_eq!(&sound.bytes()[..4], b"RIFF");
        }
    }
}
