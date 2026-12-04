//! `otto-system-config`: writes Otto's system-wide configuration.
//!
//! The compositor runs it through `pkexec` (polkit action
//! `org.otto.settings.system`) when the Settings app saves something
//! system-wide. It runs as root, so it does as little as possible: it takes no
//! arguments and reads no environment, reads one request from standard input,
//! and edits `/etc/otto/config.toml`. One setting reaches past Otto:
//! `power_management.hibernate_delay` is systemd-sleep's `HibernateDelaySec`,
//! so setting it also writes `/etc/systemd/sleep.conf.d/50-otto.conf`, and
//! removing it removes that file. A drop-in is read after `sleep.conf`, so it
//! wins over a delay set there.
//!
//! The request is a TOML document:
//!
//! ```toml
//! remove = ["dock.autohide"]   # keys to take out of the file
//! lock = ["dock.size"]         # keys to add to `locked`
//! unlock = ["lock.on_suspend"] # keys to take out of `locked`
//!
//! [set]                        # keys to write, with their values
//! "dock.size" = 1.5
//! "login.greeter_args" = ["--fullscreen"]
//! ```
//!
//! Keys are dotted paths of plain names (`[A-Za-z0-9_-]`). Values are scalars
//! or arrays of scalars. `locked` cannot be set or removed directly; `lock`
//! and `unlock` are the way to change it. The edit keeps every other key and
//! comment in the file, and the new file replaces the old one in a single
//! rename, mode 0644. Whether a key is a setting Otto knows is the caller's
//! check: the compositor validates against its schema before running this.
//!
//! Exit status: 0 written; 64 called with arguments; 65 a request or a
//! configuration file it will not edit; 74 a read or write failed; 77 not
//! running as root. (126 and 127 are `pkexec`'s own.)

// Rust guideline compliant 2026-02-21

use std::fs::{DirBuilder, OpenOptions, Permissions};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::process::ExitCode;

use toml_edit::{Array, DocumentMut, Item, Table, Value};

/// The file this program edits. Fixed: a path from the caller would turn the
/// helper into "write any file as root".
const SYSTEM_CONFIG: &str = "/etc/otto/config.toml";

/// systemd-sleep's drop-in for the hibernate delay. Fixed, like
/// [`SYSTEM_CONFIG`].
const SLEEP_DROPIN: &str = "/etc/systemd/sleep.conf.d/50-otto.conf";

/// The setting the drop-in carries.
const HIBERNATE_DELAY: &str = "power_management.hibernate_delay";

/// The top-level key listing locked settings. The compositor's loader reads
/// the same name (`LOCKED_KEY` in `src/config/mod.rs`).
const LOCKED: &str = "locked";

/// The largest request read from standard input. A real request is a pane's
/// worth of settings, a few kilobytes at most.
const MAX_REQUEST: u64 = 1 << 20;

/// Exit statuses, after `sysexits.h`, clear of `pkexec`'s 126 and 127.
const EX_USAGE: u8 = 64;
const EX_DATAERR: u8 = 65;
const EX_IOERR: u8 = 74;
const EX_NOPERM: u8 = 77;

/// Why a request was not written.
#[derive(Debug)]
enum Failure {
    /// The request, or the file as it stands, is not something to edit.
    Data(String),
    /// Reading or writing failed.
    Io(String),
}

impl Failure {
    fn status(&self) -> u8 {
        match self {
            Failure::Data(_) => EX_DATAERR,
            Failure::Io(_) => EX_IOERR,
        }
    }

    fn message(&self) -> &str {
        match self {
            Failure::Data(message) | Failure::Io(message) => message,
        }
    }
}

/// One parsed request.
#[derive(Debug, Default)]
struct Request {
    set: Vec<(String, Value)>,
    remove: Vec<String>,
    lock: Vec<String>,
    unlock: Vec<String>,
}

fn main() -> ExitCode {
    if std::env::args_os().len() > 1 {
        eprintln!("otto-system-config takes no arguments; it reads a request on stdin");
        return ExitCode::from(EX_USAGE);
    }
    // SAFETY: geteuid has no preconditions and cannot fail.
    if unsafe { libc::geteuid() } != 0 {
        eprintln!("otto-system-config must run as root (through pkexec)");
        return ExitCode::from(EX_NOPERM);
    }

    let mut input = String::new();
    if let Err(err) = std::io::stdin()
        .take(MAX_REQUEST)
        .read_to_string(&mut input)
    {
        eprintln!("cannot read the request: {err}");
        return ExitCode::from(EX_IOERR);
    }

    match run(&input, Path::new(SYSTEM_CONFIG), Path::new(SLEEP_DROPIN)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{}", failure.message());
            ExitCode::from(failure.status())
        }
    }
}

/// Apply the request in `input` to the configuration file at `target`, and
/// to systemd-sleep's drop-in at `dropin` when it touches the hibernate delay.
///
/// `main` always passes [`SYSTEM_CONFIG`] and [`SLEEP_DROPIN`]; tests pass
/// temporary files.
fn run(input: &str, target: &Path, dropin: &Path) -> Result<(), Failure> {
    let request = parse_request(input).map_err(Failure::Data)?;
    let delay = hibernate_delay(&request).map_err(Failure::Data)?;

    let current = match std::fs::read_to_string(target) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => {
            return Err(Failure::Io(format!(
                "cannot read {}: {err}",
                target.display()
            )))
        }
    };
    // A file that does not parse is left alone: writing over it would lose
    // whatever the administrator was in the middle of.
    let mut doc = current
        .parse::<DocumentMut>()
        .map_err(|err| Failure::Data(format!("cannot parse {}: {err}", target.display())))?;

    apply(&mut doc, &request).map_err(Failure::Data)?;
    match delay {
        Some(Some(secs)) => write_atomically(dropin, &sleep_dropin(secs)).map_err(Failure::Io)?,
        Some(None) => match std::fs::remove_file(dropin) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => {
                return Err(Failure::Io(format!(
                    "cannot remove {}: {err}",
                    dropin.display()
                )))
            }
        },
        None => {}
    }
    write_atomically(target, &doc.to_string()).map_err(Failure::Io)
}

/// What the request does to the hibernate delay: `Some(Some(secs))` sets it,
/// `Some(None)` removes it, `None` leaves it alone. A delay that is not a
/// whole number of seconds from 1 up is refused.
fn hibernate_delay(request: &Request) -> Result<Option<Option<u32>>, String> {
    if let Some((_, value)) = request.set.iter().find(|(key, _)| key == HIBERNATE_DELAY) {
        return value
            .as_integer()
            .and_then(|secs| u32::try_from(secs).ok())
            .filter(|secs| *secs > 0)
            .map(|secs| Some(Some(secs)))
            .ok_or_else(|| format!("`{HIBERNATE_DELAY}` must be a whole number of seconds"));
    }
    Ok(request
        .remove
        .iter()
        .any(|key| key == HIBERNATE_DELAY)
        .then_some(None))
}

/// The drop-in's contents for a delay of `secs`.
fn sleep_dropin(secs: u32) -> String {
    format!(
        "# Written by otto-system-config for {HIBERNATE_DELAY} in {SYSTEM_CONFIG}.\n\
         [Sleep]\nHibernateDelaySec={secs}s\n"
    )
}

fn parse_request(input: &str) -> Result<Request, String> {
    let doc = input
        .parse::<DocumentMut>()
        .map_err(|err| format!("the request is not TOML: {err}"))?;
    let mut request = Request::default();

    for (name, item) in doc.iter() {
        match name {
            "set" => {
                let table = item
                    .as_table_like()
                    .ok_or("`set` must be a table of keys and values")?;
                for (key, value) in table.iter() {
                    check_key(key)?;
                    let value = value
                        .as_value()
                        .ok_or_else(|| format!("`{key}` must be a value, not a table"))?;
                    check_value(key, value)?;
                    request.set.push((key.to_string(), value.clone()));
                }
            }
            "remove" => request.remove = key_list(name, item)?,
            "lock" => request.lock = key_list(name, item)?,
            "unlock" => request.unlock = key_list(name, item)?,
            other => return Err(format!("unknown request field `{other}`")),
        }
    }
    Ok(request)
}

/// A request field that lists keys.
fn key_list(name: &str, item: &Item) -> Result<Vec<String>, String> {
    let array = item
        .as_array()
        .ok_or_else(|| format!("`{name}` must be a list of keys"))?;
    array
        .iter()
        .map(|entry| {
            let key = entry
                .as_str()
                .ok_or_else(|| format!("`{name}` must list keys as strings"))?;
            check_key(key)?;
            Ok(key.to_string())
        })
        .collect()
}

/// A dotted path of plain names, and not `locked` itself.
fn check_key(key: &str) -> Result<(), String> {
    let plain = |segment: &str| {
        !segment.is_empty()
            && segment
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };
    if !key.split('.').all(plain) {
        return Err(format!("`{key}` is not a setting key"));
    }
    if key == LOCKED || key.starts_with("locked.") {
        return Err(format!("`{LOCKED}` changes only through lock and unlock"));
    }
    Ok(())
}

/// A scalar, or an array of scalars.
fn check_value(key: &str, value: &Value) -> Result<(), String> {
    match value {
        Value::InlineTable(_) => Err(format!("`{key}` must not be a table")),
        Value::Array(items) => {
            if items
                .iter()
                .any(|item| matches!(item, Value::Array(_) | Value::InlineTable(_)))
            {
                Err(format!("`{key}` must be a list of plain values"))
            } else {
                Ok(())
            }
        }
        _ => Ok(()),
    }
}

/// Apply `request` to `doc`: removals, then values, then locks.
fn apply(doc: &mut DocumentMut, request: &Request) -> Result<(), String> {
    for key in &request.remove {
        remove_key(doc, key);
    }
    for (key, value) in &request.set {
        set_key(doc, key, value.clone())?;
    }
    if !request.lock.is_empty() || !request.unlock.is_empty() {
        update_locks(doc, &request.lock, &request.unlock)?;
    }
    Ok(())
}

/// Set the dotted `key`, creating the tables on its way. A segment that holds
/// something other than a table is an error rather than overwritten.
fn set_key(doc: &mut DocumentMut, key: &str, value: Value) -> Result<(), String> {
    let segments: Vec<&str> = key.split('.').collect();
    let Some((leaf, parents)) = segments.split_last() else {
        return Err("empty key".to_string());
    };
    let mut table = doc.as_table_mut();
    for segment in parents {
        table = table
            .entry(segment)
            .or_insert_with(|| Item::Table(Table::new()))
            .as_table_mut()
            .ok_or_else(|| format!("`{segment}` in `{key}` is not a table"))?;
    }
    replace_value(table, leaf, value);
    Ok(())
}

/// Put `value` at `key` in `table`. A value that replaces another keeps its
/// key, its place and its line's comment; only the value changes.
fn replace_value(table: &mut Table, key: &str, mut value: Value) {
    value.decor_mut().clear();
    match table.entry(key) {
        toml_edit::Entry::Occupied(mut entry) => {
            if let Some(existing) = entry.get().as_value() {
                *value.decor_mut() = existing.decor().clone();
            }
            entry.insert(Item::Value(value));
        }
        toml_edit::Entry::Vacant(entry) => {
            entry.insert(Item::Value(value));
        }
    }
}

/// Remove the dotted `key`, if it is there.
fn remove_key(doc: &mut DocumentMut, key: &str) {
    let segments: Vec<&str> = key.split('.').collect();
    let Some((leaf, parents)) = segments.split_last() else {
        return;
    };
    let mut table = doc.as_table_mut();
    for segment in parents {
        match table.get_mut(segment).and_then(Item::as_table_mut) {
            Some(next) => table = next,
            None => return,
        }
    }
    table.remove(leaf);
}

/// Add `lock` to the top-level `locked` list and take `unlock` out of it.
/// The list is dropped when it ends up empty.
fn update_locks(doc: &mut DocumentMut, lock: &[String], unlock: &[String]) -> Result<(), String> {
    let mut keys: Vec<String> = match doc.get(LOCKED) {
        None => Vec::new(),
        Some(item) => item
            .as_array()
            .ok_or_else(|| format!("`{LOCKED}` in the file is not a list"))?
            .iter()
            .filter_map(|entry| entry.as_str().map(str::to_string))
            .collect(),
    };
    for key in lock {
        if !keys.contains(key) {
            keys.push(key.clone());
        }
    }
    keys.retain(|key| !unlock.contains(key));

    if keys.is_empty() {
        doc.remove(LOCKED);
        return Ok(());
    }
    let array: Array = keys.iter().map(String::as_str).collect();
    replace_value(doc.as_table_mut(), LOCKED, Value::Array(array));
    Ok(())
}

/// Replace `target` with `contents` in one rename, so a reader never sees half
/// a file. The directory is created 0755 if missing; the file is 0644.
fn write_atomically(target: &Path, contents: &str) -> Result<(), String> {
    let dir = target
        .parent()
        .ok_or_else(|| format!("{} has no directory", target.display()))?;
    DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(dir)
        .map_err(|err| format!("cannot create {}: {err}", dir.display()))?;

    let name = target
        .file_name()
        .ok_or_else(|| format!("{} has no file name", target.display()))?;
    let temp = dir.join(format!(
        ".{}.{}.tmp",
        name.to_string_lossy(),
        std::process::id()
    ));
    let written = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o644)
            .open(&temp)?;
        // The mode given to open is filtered by the umask; set it outright.
        file.set_permissions(Permissions::from_mode(0o644))?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&temp, target)
    })();
    if let Err(err) = written {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("cannot write {}: {err}", target.display()));
    }
    // The rename is durable once the directory is.
    if let Ok(dir) = std::fs::File::open(dir) {
        let _ = dir.sync_all();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a test's drop-in goes, under its temporary directory.
    fn dropin_in(dir: &Path) -> std::path::PathBuf {
        dir.join("systemd")
            .join("sleep.conf.d")
            .join("50-otto.conf")
    }

    fn run_on(existing: Option<&str>, request: &str) -> (Result<(), Failure>, String) {
        let dir = tempfile::tempdir().expect("temp dir");
        let target = dir.path().join("otto").join("config.toml");
        if let Some(existing) = existing {
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::write(&target, existing).unwrap();
        }
        let result = run(request, &target, &dropin_in(dir.path()));
        let written = std::fs::read_to_string(&target).unwrap_or_default();
        (result, written)
    }

    #[test]
    fn creates_the_file_and_its_directory() {
        let dir = tempfile::tempdir().expect("temp dir");
        let target = dir.path().join("otto").join("config.toml");
        run(
            "[set]\n\"dock.size\" = 1.5\n",
            &target,
            &dropin_in(dir.path()),
        )
        .expect("written");
        assert!(!dropin_in(dir.path()).exists(), "only the delay writes it");

        let doc: DocumentMut = std::fs::read_to_string(&target).unwrap().parse().unwrap();
        assert_eq!(doc["dock"]["size"].as_float(), Some(1.5));
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&target), 0o644);
        assert_eq!(mode(target.parent().unwrap()), 0o755);
        // No temporary file left behind.
        assert_eq!(
            std::fs::read_dir(target.parent().unwrap()).unwrap().count(),
            1
        );
    }

    #[test]
    fn keeps_comments_and_other_keys() {
        let existing = "# Site policy\n[dock]\n# how big\nsize = 1.0 # default\nautohide = true\n";
        let (result, written) = run_on(Some(existing), "[set]\n\"dock.size\" = 2.0\n");
        result.expect("written");
        assert_eq!(
            written,
            "# Site policy\n[dock]\n# how big\nsize = 2.0 # default\nautohide = true\n"
        );
    }

    #[test]
    fn removes_keys_and_manages_locks() {
        let existing = "locked = [\"lock.on_suspend\"]\n[dock]\nsize = 1.0\nautohide = true\n";
        let request = "remove = [\"dock.autohide\"]\nlock = [\"dock.size\"]\n\
                       unlock = [\"lock.on_suspend\"]\n";
        let (result, written) = run_on(Some(existing), request);
        result.expect("written");
        let doc: DocumentMut = written.parse().unwrap();
        assert!(doc["dock"].get("autohide").is_none());
        let locked: Vec<&str> = doc[LOCKED]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert_eq!(locked, ["dock.size"]);
        // Locks stay above the first table, where TOML reads them as top level.
        assert!(written.starts_with("locked = "));

        let (result, written) = run_on(Some(&written), "unlock = [\"dock.size\"]\n");
        result.expect("written");
        assert!(!written.contains(LOCKED));
    }

    #[test]
    fn writes_lists() {
        let (result, written) = run_on(
            None,
            "[set]\n\"login.greeter_args\" = [\"--fullscreen\", \"-v\"]\n",
        );
        result.expect("written");
        let doc: DocumentMut = written.parse().unwrap();
        assert_eq!(doc["login"]["greeter_args"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn refuses_what_it_should_not_write() {
        for request in [
            "[set]\n\"../etc/passwd\" = 1\n",
            "[set]\n\"dock.\" = 1\n",
            "[set]\nlocked = [\"dock.size\"]\n",
            "remove = [\"locked\"]\n",
            "[set]\n\"dock.size\" = { a = 1 }\n",
            "[set]\n\"dock.size\" = [[1]]\n",
            "path = \"/etc/shadow\"\n",
            "lock = \"dock.size\"\n",
            "not toml at all [",
        ] {
            let (result, written) = run_on(Some("[dock]\nsize = 1.0\n"), request);
            assert!(
                matches!(result, Err(Failure::Data(_))),
                "accepted {request:?}"
            );
            assert_eq!(
                written, "[dock]\nsize = 1.0\n",
                "touched the file for {request:?}"
            );
        }
    }

    #[test]
    fn leaves_a_file_it_cannot_parse_alone() {
        let (result, written) = run_on(Some("[dock\nsize = "), "[set]\n\"dock.size\" = 2.0\n");
        assert!(matches!(result, Err(Failure::Data(_))));
        assert_eq!(written, "[dock\nsize = ");
    }

    #[test]
    fn a_key_under_a_value_is_an_error() {
        let (result, written) = run_on(Some("dock = 3\n"), "[set]\n\"dock.size\" = 2.0\n");
        assert!(matches!(result, Err(Failure::Data(_))));
        assert_eq!(written, "dock = 3\n");
    }

    #[test]
    fn the_hibernate_delay_writes_and_removes_the_sleep_dropin() {
        let dir = tempfile::tempdir().expect("temp dir");
        let target = dir.path().join("otto").join("config.toml");
        let dropin = dropin_in(dir.path());

        run(
            "[set]\n\"power_management.hibernate_delay\" = 3600\n",
            &target,
            &dropin,
        )
        .expect("written");
        let written = std::fs::read_to_string(&dropin).expect("drop-in written");
        assert!(written.contains("[Sleep]\nHibernateDelaySec=3600s\n"));
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&dropin), 0o644);
        assert_eq!(mode(dropin.parent().unwrap()), 0o755);
        let doc: DocumentMut = std::fs::read_to_string(&target).unwrap().parse().unwrap();
        assert_eq!(
            doc["power_management"]["hibernate_delay"].as_integer(),
            Some(3600)
        );

        run(
            "remove = [\"power_management.hibernate_delay\"]\n",
            &target,
            &dropin,
        )
        .expect("written");
        assert!(!dropin.exists());
        // Removing it again is not an error.
        run(
            "remove = [\"power_management.hibernate_delay\"]\n",
            &target,
            &dropin,
        )
        .expect("written");
    }

    #[test]
    fn a_bad_hibernate_delay_writes_nothing() {
        for request in [
            "[set]\n\"power_management.hibernate_delay\" = 0\n",
            "[set]\n\"power_management.hibernate_delay\" = -5\n",
            "[set]\n\"power_management.hibernate_delay\" = 1.5\n",
            "[set]\n\"power_management.hibernate_delay\" = \"2h\"\n",
        ] {
            let dir = tempfile::tempdir().expect("temp dir");
            let target = dir.path().join("otto").join("config.toml");
            let result = run(request, &target, &dropin_in(dir.path()));
            assert!(
                matches!(result, Err(Failure::Data(_))),
                "accepted {request:?}"
            );
            assert!(!target.exists() && !dropin_in(dir.path()).exists());
        }
    }
}
