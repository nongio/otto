//! Otto's opencode plugin that reports what opencode is doing to the
//! terminal it runs in, as an OSC 7501 program status: the report Claude
//! Code makes on its own. herdr-core reads it off the terminal, so a herdr
//! terminal shows opencode working, waiting or done wherever it was started.
//!
//! `otto-agents plugins install` writes it, and the herdr backend does when
//! the service starts with an opencode agent.

use std::path::{Path, PathBuf};

/// The plugin, as written.
pub const SOURCE: &str = include_str!("../assets/opencode-program-status.js");

/// How `plugins status` and `plugins install` name it, before its state.
pub const LABEL: &str = "opencode status report:";

/// Where the plugin stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// This version is there.
    Current,
    /// An older copy of ours is there.
    Stale,
    /// Not there.
    Absent,
    /// A file of that name is there without our marker: the person's own.
    Taken,
    /// opencode is not set up: neither its config folder nor its program.
    NoHarness,
}

/// What [`install`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Done {
    Created,
    Updated,
    Unchanged,
}

/// The plugin's path under `config` (`$XDG_CONFIG_HOME`).
pub fn path(config: &Path) -> PathBuf {
    config.join("opencode/plugins/otto-program-status.js")
}

/// Where the plugin stands under `config`.
pub fn status(config: &Path) -> State {
    if !set_up(config) {
        return State::NoHarness;
    }
    match std::fs::read_to_string(path(config)) {
        Ok(text) if text == SOURCE => State::Current,
        Ok(text) if !crate::vendors::ours(&text) => State::Taken,
        Ok(_) => State::Stale,
        Err(_) => State::Absent,
    }
}

/// Writes the plugin under `config` when opencode is set up and the file is
/// missing or an older copy of ours. `None` when it is left alone: opencode
/// is not set up, or the file is the person's.
pub fn install(config: &Path) -> std::io::Result<Option<Done>> {
    let done = match status(config) {
        State::NoHarness | State::Taken => return Ok(None),
        State::Current => return Ok(Some(Done::Unchanged)),
        State::Stale => Done::Updated,
        State::Absent => Done::Created,
    };
    let path = path(config);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, SOURCE)?;
    Ok(Some(done))
}

/// Whether opencode is set up: its config folder is there, or its program
/// is on `PATH` (an opencode that has not run yet).
fn set_up(config: &Path) -> bool {
    config.join("opencode").is_dir() || crate::cli::which("opencode").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn written_once_and_the_persons_file_is_kept() {
        let config = tempfile::tempdir().unwrap();
        std::fs::create_dir(config.path().join("opencode")).unwrap();
        assert_eq!(status(config.path()), State::Absent);
        assert_eq!(install(config.path()).unwrap(), Some(Done::Created));
        assert_eq!(status(config.path()), State::Current);
        assert_eq!(install(config.path()).unwrap(), Some(Done::Unchanged));

        let file = path(config.path());
        std::fs::write(&file, format!("// {} old\n", crate::vendors::MARKER)).unwrap();
        assert_eq!(status(config.path()), State::Stale);
        assert_eq!(install(config.path()).unwrap(), Some(Done::Updated));

        std::fs::write(&file, "// mine\n").unwrap();
        assert_eq!(status(config.path()), State::Taken);
        assert_eq!(install(config.path()).unwrap(), None);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "// mine\n");
    }
}
