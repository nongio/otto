//! The routing file as the window keeps it.
//!
//! The window is not the file's only writer: otto-bar's sound menu turns
//! effects on and off in it too. So the window reads it again whenever it
//! changed on disk since the window last read or wrote it, before showing
//! it and before changing it, and never writes back a stale copy.

// Rust guideline compliant 2026-02-21

use std::cell::Cell;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use otto_audio_graph::{Routing, RoutingError};

/// What tells one version of the file from another without reading it.
/// The file is replaced whole, so a new version is a new inode as well as a
/// new modification time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stamp {
    modified: Option<SystemTime>,
    inode: u64,
    len: u64,
}

/// The routing file at one path, and the version of it last read or
/// written.
#[derive(Debug)]
pub struct RoutingFile {
    path: Option<PathBuf>,
    /// `None` while the file is not there.
    seen: Cell<Option<Stamp>>,
}

impl RoutingFile {
    /// The person's own file, [`Routing::path`].
    #[must_use]
    pub fn new() -> Self {
        Self::with_path(Routing::path())
    }

    /// The file at `path`.
    #[must_use]
    pub fn at(path: PathBuf) -> Self {
        Self::with_path(Some(path))
    }

    fn with_path(path: Option<PathBuf>) -> Self {
        Self {
            path,
            seen: Cell::new(None),
        }
    }

    /// Read the file. One that cannot be read or parsed is an empty
    /// routing, and says why in the log.
    #[must_use]
    pub fn load(&self) -> Routing {
        self.read().unwrap_or_else(|error| {
            tracing::warn!(%error, "the saved routing could not be read");
            Routing::default()
        })
    }

    /// The file read again, if it changed on disk since it was last read or
    /// written here. `None` when it did not, or when it cannot be read or
    /// parsed now, which leaves the copy in hand as it is.
    #[must_use]
    pub fn changed(&self) -> Option<Routing> {
        let path = self.path.as_deref()?;
        if stamp(path) == self.seen.get() {
            return None;
        }
        match self.read() {
            Ok(routing) => Some(routing),
            Err(error) => {
                tracing::warn!(%error, "the changed routing could not be read");
                None
            }
        }
    }

    /// Write `routing` to the file.
    ///
    /// # Errors
    ///
    /// When there is no configuration directory or the file cannot be
    /// written.
    pub fn save(&self, routing: &Routing) -> Result<(), RoutingError> {
        let Some(path) = self.path.as_deref() else {
            return routing.save();
        };
        routing.save_to(path)?;
        self.seen.set(stamp(path));
        Ok(())
    }

    fn read(&self) -> Result<Routing, RoutingError> {
        let Some(path) = self.path.as_deref() else {
            return Routing::load();
        };
        // Stamped before reading, so a write landing during the read is
        // read again next time rather than missed.
        self.seen.set(stamp(path));
        Routing::load_from(path)
    }
}

impl Default for RoutingFile {
    fn default() -> Self {
        Self::new()
    }
}

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = std::fs::metadata(path).ok()?;
    Some(Stamp {
        modified: meta.modified().ok(),
        inode: meta.ino(),
        len: meta.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use otto_audio_graph::{EffectKind, EffectSide};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "otto-mixer-routing-file-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("routing.toml")
    }

    #[test]
    fn a_change_another_program_writes_is_read_before_the_window_writes() {
        let path = scratch("other-writer");
        let window = RoutingFile::at(path.clone());
        let mut routing = window.load();
        let id = routing.add_effect("Mic", EffectKind::Equaliser, EffectSide::Input, "mic");
        window.save(&routing).unwrap();
        assert!(window.changed().is_none(), "its own write is no change");

        // The bar turns the effect off.
        let mut bar = Routing::load_from(&path).unwrap();
        assert!(bar.set_effect_enabled(&id, false));
        bar.save_to(&path).unwrap();

        let mut fresh = window.changed().expect("the bar's write is seen");
        assert!(!fresh.effect(&id).unwrap().enabled);
        assert!(window.changed().is_none(), "read once");

        // The window's next edit keeps the bar's.
        assert!(fresh.update_effect(&id, |e| e.name = "Voice".into()));
        window.save(&fresh).unwrap();
        let saved = Routing::load_from(&path).unwrap();
        let effect = saved.effect(&id).unwrap();
        assert!(!effect.enabled);
        assert_eq!(effect.name, "Voice");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_file_made_or_removed_by_another_program_is_a_change() {
        let path = scratch("made-removed");
        let window = RoutingFile::at(path.clone());
        assert_eq!(window.load(), Routing::default());
        assert!(window.changed().is_none(), "still not there");

        let mut other = Routing::default();
        other.airplay = true;
        other.save_to(&path).unwrap();
        assert!(window.changed().is_some_and(|r| r.airplay));

        std::fs::remove_file(&path).unwrap();
        assert_eq!(window.changed(), Some(Routing::default()));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
