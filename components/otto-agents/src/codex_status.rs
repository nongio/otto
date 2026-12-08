//! Otto's Codex hook that reports what Codex is doing to the terminal it runs
//! in, as an OSC 7501 program status, and labels a herdr terminal with
//! Codex's session id. herdr-core reads the status off the terminal, so a
//! herdr terminal shows Codex working, waiting or done wherever it was
//! started.
//!
//! The hook is a script in Codex's home folder (`$CODEX_HOME`, else
//! `~/.codex`), wired into its `hooks.json` for the events that change the
//! status. Codex runs a hook only once it is trusted: a hash of its
//! declaration under `[hooks.state]` in `config.toml`. Installing writes that
//! hash for Otto's own entries, computed the way Codex computes it, so the
//! person is not asked about them. Their own entries, and herdr's, are left as
//! they are.
//!
//! `otto-agents plugins install` installs it, and the herdr backend does when
//! the service starts with a Codex agent.

// Rust guideline compliant 2026-02-21

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The script, as written.
pub const SOURCE: &str = include_str!("../assets/codex-program-status.sh");

/// How `plugins status` and `plugins install` name it, before its state.
pub const LABEL: &str = "codex status report:";

/// How long Codex gives the hook, in seconds: it only writes to the terminal
/// and sets a label, and a hook that hangs holds up Codex.
const TIMEOUT: u64 = 5;

/// The hook events the script is wired to, with the status each reports.
/// The first is Codex's name in `hooks.json`, the second its key in a hook's
/// trust entry.
const EVENTS: [(&str, &str, &str); 6] = [
    ("SessionStart", "session_start", "idle"),
    ("UserPromptSubmit", "user_prompt_submit", "working"),
    ("PreToolUse", "pre_tool_use", "working"),
    ("PostToolUse", "post_tool_use", "working"),
    ("PermissionRequest", "permission_request", "blocked"),
    ("Stop", "stop", "done"),
];

/// Where the hook stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// This version is there, wired in and trusted.
    Current,
    /// An older copy of ours is there, or it is not wired in or trusted.
    Stale,
    /// Not there.
    Absent,
    /// A script of that name is there without our marker: the person's own.
    Taken,
    /// Codex is not set up: neither its home folder nor its program.
    NoHarness,
}

/// What [`install`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Done {
    Created,
    Updated,
    Unchanged,
}

/// Codex's home folder: `$CODEX_HOME`, else `~/.codex`.
pub fn codex_home() -> Option<PathBuf> {
    std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| crate::xdg::home().map(|home| home.join(".codex")))
}

/// The script's path under `codex` (Codex's home folder).
pub fn path(codex: &Path) -> PathBuf {
    codex.join("otto-program-status.sh")
}

/// The command a hook entry runs for `status`.
fn command(codex: &Path, status: &str) -> String {
    format!(
        "sh {} {status}",
        crate::herdr::shell_quote(&path(codex).to_string_lossy())
    )
}

/// Where the hook stands under `codex`.
pub fn status(codex: &Path) -> State {
    if !set_up(codex) {
        return State::NoHarness;
    }
    match std::fs::read_to_string(path(codex)) {
        Ok(text) if !crate::vendors::ours(&text) => State::Taken,
        Ok(text) if text == SOURCE && wired(codex) => State::Current,
        Ok(_) => State::Stale,
        Err(_) => State::Absent,
    }
}

/// Writes the script under `codex`, wires it into `hooks.json` and trusts
/// Otto's entries in `config.toml`, when Codex is set up and the script is
/// missing, an older copy of ours, or not wired in. `None` when it is left
/// alone: Codex is not set up, or the script is the person's.
///
/// # Errors
///
/// When a file cannot be read or written, or `hooks.json` or `config.toml`
/// does not parse: a file Otto cannot read is not rewritten.
pub fn install(codex: &Path) -> std::io::Result<Option<Done>> {
    let done = match status(codex) {
        State::NoHarness | State::Taken => return Ok(None),
        State::Current => return Ok(Some(Done::Unchanged)),
        State::Stale => Done::Updated,
        State::Absent => Done::Created,
    };
    let script = path(codex);
    std::fs::create_dir_all(codex)?;
    if std::fs::read_to_string(&script).ok().as_deref() != Some(SOURCE) {
        std::fs::write(&script, SOURCE)?;
    }
    let hooks_file = codex.join("hooks.json");
    let text = match std::fs::read_to_string(&hooks_file) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(err),
    };
    let (hooks, entries) = wire(&text, codex).map_err(std::io::Error::other)?;
    if hooks != text {
        std::fs::write(&hooks_file, hooks)?;
    }
    let config_file = codex.join("config.toml");
    let config = match std::fs::read_to_string(&config_file) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(err),
    };
    let trusted = trust(&config, &hooks_file, &entries).map_err(std::io::Error::other)?;
    if trusted != config {
        std::fs::write(&config_file, trusted)?;
    }
    Ok(Some(done))
}

/// Whether Codex is set up: its home folder is there, or its program is on
/// `PATH` (a Codex that has not run yet).
fn set_up(codex: &Path) -> bool {
    codex.is_dir() || crate::cli::which("codex").is_some()
}

/// Whether every entry of ours is in `hooks.json` and trusted.
fn wired(codex: &Path) -> bool {
    let hooks_file = codex.join("hooks.json");
    let Ok(text) = std::fs::read_to_string(&hooks_file) else {
        return false;
    };
    let Ok((hooks, entries)) = wire(&text, codex) else {
        return false;
    };
    let config = std::fs::read_to_string(codex.join("config.toml")).unwrap_or_default();
    hooks == text && trust(&config, &hooks_file, &entries).is_ok_and(|trusted| trusted == config)
}

/// One hook entry of ours in `hooks.json`: its event's trust key, the indices
/// of its group and handler, and its command.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    event: &'static str,
    group: usize,
    handler: usize,
    command: String,
}

/// `hooks.json`'s text with an entry of ours for each event that has none,
/// appended after the entries already there, and where each of ours is.
/// Entries of the person's or herdr's are kept, in their places, so their
/// trust keys still name them.
fn wire(text: &str, codex: &Path) -> Result<(String, Vec<Entry>), String> {
    let mut file: Value = if text.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(text).map_err(|err| format!("hooks.json: {err}"))?
    };
    let root = file
        .as_object_mut()
        .ok_or("hooks.json is not a JSON object")?;
    let hooks = root
        .entry("hooks")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or("`hooks` in hooks.json is not an object")?;
    let mut entries = Vec::new();
    for (name, event, status) in EVENTS {
        let command = command(codex, status);
        let groups = hooks
            .entry(name)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or_else(|| format!("`{name}` in hooks.json is not a list"))?;
        let found = groups.iter().enumerate().find_map(|(group, item)| {
            let handlers = item.get("hooks")?.as_array()?;
            let handler = handlers.iter().position(|handler| {
                handler.get("command").and_then(Value::as_str) == Some(command.as_str())
            })?;
            Some((group, handler))
        });
        let (group, handler) = match found {
            Some(found) => found,
            None => {
                groups.push(json!({ "hooks": [{
                    "type": "command",
                    "command": command,
                    "timeout": TIMEOUT,
                }] }));
                (groups.len() - 1, 0)
            }
        };
        entries.push(Entry {
            event,
            group,
            handler,
            command,
        });
    }
    let mut out = serde_json::to_string_pretty(&file).map_err(|err| err.to_string())?;
    out.push('\n');
    // Unchanged entries keep the file as the person wrote it.
    if !text.trim().is_empty() && serde_json::from_str::<Value>(text).ok().as_ref() == Some(&file) {
        return Ok((text.to_owned(), entries));
    }
    Ok((out, entries))
}

/// The hash Codex trusts an entry of ours by: SHA-256 of its normalized
/// declaration, as JSON with sorted keys and no spaces. The declaration is
/// the event's key and the matcher group holding only this handler, with its
/// defaults spelled out (`async`) and unset options left out.
fn trusted_hash(entry: &Entry) -> String {
    // `serde_json` keeps insertion order here, so the keys go in sorted.
    let handler = format!(
        "{{\"async\":false,\"command\":{},\"timeout\":{TIMEOUT},\"type\":\"command\"}}",
        Value::String(entry.command.clone())
    );
    let identity = format!(
        "{{\"event_name\":\"{}\",\"hooks\":[{handler}]}}",
        entry.event
    );
    let digest = sha256(identity.as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("sha256:{hex}")
}

/// `config.toml`'s text with each of `entries` trusted: a
/// `[hooks.state."<hooks.json>:<event>:<group>:<handler>"]` table holding
/// its [`trusted_hash`]. A table already there gets the hash in place; one
/// that disables the hook (`enabled = false`) is left alone.
fn trust(config: &str, hooks_file: &Path, entries: &[Entry]) -> Result<String, String> {
    let parsed: toml::Table = config
        .parse()
        .map_err(|err| format!("config.toml: {err}"))?;
    let states = parsed
        .get("hooks")
        .and_then(|hooks| hooks.get("state"))
        .and_then(toml::Value::as_table);
    let mut out = config.to_owned();
    for entry in entries {
        let key = format!(
            "{}:{}:{}:{}",
            hooks_file.display(),
            entry.event,
            entry.group,
            entry.handler
        );
        let hash = trusted_hash(entry);
        let state = states.and_then(|states| states.get(&key));
        if state.and_then(|state| state.get("enabled")) == Some(&toml::Value::Boolean(false)) {
            continue;
        }
        let line = format!("trusted_hash = {}", toml::Value::String(hash.clone()));
        let header = format!("[hooks.state.{}]", toml::Value::String(key.clone()));
        match state {
            Some(state)
                if state.get("trusted_hash").and_then(toml::Value::as_str) == Some(&hash) => {}
            Some(_) => {
                out = replace_hash(&out, &header, &line).ok_or_else(|| {
                    format!("config.toml: cannot find {header} to trust Otto's Codex hook")
                })?
            }
            None => {
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                out.push_str(&format!("\n{header}\n{line}\n"));
            }
        }
    }
    Ok(out)
}

/// `config` with the `trusted_hash` line of the table under `header` made
/// `line`, or added to the table when it has none. `None` when the table is
/// not written with that header line.
fn replace_hash(config: &str, header: &str, line: &str) -> Option<String> {
    let mut lines: Vec<String> = config.lines().map(str::to_owned).collect();
    let start = lines.iter().position(|each| each.trim() == header)?;
    let end = lines[start + 1..]
        .iter()
        .position(|each| each.trim_start().starts_with('['))
        .map_or(lines.len(), |offset| start + 1 + offset);
    let existing = lines[start + 1..end].iter().position(|each| {
        each.trim_start()
            .strip_prefix("trusted_hash")
            .is_some_and(|rest| rest.trim_start().starts_with('='))
    });
    match existing {
        Some(offset) => lines[start + 1 + offset] = line.to_owned(),
        None => lines.insert(start + 1, line.to_owned()),
    }
    let mut out = lines.join("\n");
    if config.ends_with('\n') {
        out.push('\n');
    }
    Some(out)
}

/// SHA-256 (FIPS 180-4) of `data`. Hashing a few hundred bytes now and then
/// does not call for a crate.
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bits.to_be_bytes());
    for block in message.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (index, word) in block.chunks_exact(4).enumerate() {
            w[index] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choice = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(choice)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(majority);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (word, add) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *word = word.wrapping_add(add);
        }
    }
    let mut out = [0u8; 32];
    for (bytes, word) in out.chunks_exact_mut(4).zip(state) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    #[test]
    fn sha256_matches_the_standard() {
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let long = "a".repeat(1000);
        assert_eq!(
            hex(&sha256(long.as_bytes())),
            "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
        );
    }

    #[test]
    fn the_hash_is_the_one_codex_trusts() {
        // Codex 0.156 trusted these declarations, under another home folder,
        // with hashes made the same way.
        let entry = |event, command: &str| Entry {
            event,
            group: 0,
            handler: 0,
            command: command.to_owned(),
        };
        assert_eq!(
            trusted_hash(&entry(
                "session_start",
                "sh '/home/me/.codex/otto-program-status.sh' idle"
            )),
            "sha256:94c82dcf8e0da22a3f7ba64d58bdcc5422a3f4a888abdec9a323e1e6c6f25b69"
        );
        assert_eq!(
            trusted_hash(&entry(
                "stop",
                "sh '/home/me/.codex/otto-program-status.sh' done"
            )),
            "sha256:d6a9d667804a75e73381df2a51ce7551d25b4cc6e173370fe57d50f4eead3657"
        );
    }

    #[test]
    fn installed_once_beside_the_persons_hooks() {
        let codex = tempfile::tempdir().unwrap();
        let home = codex.path();
        let theirs = json!({ "hooks": { "SessionStart": [
            { "hooks": [{ "type": "command", "command": "bash herdr.sh session", "timeout": 10 }] }
        ] } });
        std::fs::write(home.join("hooks.json"), theirs.to_string()).unwrap();
        std::fs::write(
            home.join("config.toml"),
            "model = \"gpt\"\n\n[hooks.state.\"x:session_start:0:0\"]\ntrusted_hash = \"sha256:theirs\"\n",
        )
        .unwrap();
        assert_eq!(status(home), State::Absent);
        assert_eq!(install(home).unwrap(), Some(Done::Created));
        assert_eq!(status(home), State::Current);
        let hooks = std::fs::read_to_string(home.join("hooks.json")).unwrap();
        let config = std::fs::read_to_string(home.join("config.toml")).unwrap();
        assert_eq!(install(home).unwrap(), Some(Done::Unchanged));
        assert_eq!(
            std::fs::read_to_string(home.join("hooks.json")).unwrap(),
            hooks
        );
        assert_eq!(
            std::fs::read_to_string(home.join("config.toml")).unwrap(),
            config
        );

        let hooks: Value = serde_json::from_str(&hooks).unwrap();
        let start = hooks["hooks"]["SessionStart"].as_array().unwrap();
        assert_eq!(start.len(), 2, "theirs, then ours");
        assert_eq!(start[0]["hooks"][0]["command"], "bash herdr.sh session");
        assert!(
            start[1]["hooks"][0]["command"]
                .as_str()
                .unwrap()
                .ends_with("otto-program-status.sh' idle")
        );
        assert_eq!(hooks["hooks"]["Stop"].as_array().unwrap().len(), 1);

        let parsed: toml::Table = config.parse().unwrap();
        let states = parsed["hooks"]["state"].as_table().unwrap();
        assert_eq!(
            states["x:session_start:0:0"]["trusted_hash"].as_str(),
            Some("sha256:theirs")
        );
        let ours = format!("{}:session_start:1:0", home.join("hooks.json").display());
        assert!(
            states[&ours]["trusted_hash"]
                .as_str()
                .unwrap()
                .starts_with("sha256:")
        );
        assert_eq!(parsed["model"].as_str(), Some("gpt"));
    }

    #[test]
    fn a_stale_trust_is_put_right_and_a_disabled_hook_stays_off() {
        let codex = tempfile::tempdir().unwrap();
        let home = codex.path();
        install(home).unwrap();
        let hooks_file = home.join("hooks.json");
        let stop = format!("[hooks.state.\"{}:stop:0:0\"]", hooks_file.display());
        let start = format!(
            "[hooks.state.\"{}:session_start:0:0\"]",
            hooks_file.display()
        );
        let config = std::fs::read_to_string(home.join("config.toml")).unwrap();
        let edited = replace_hash(&config, &stop, "trusted_hash = \"sha256:old\"").unwrap();
        let edited = replace_hash(&edited, &start, "enabled = false").unwrap();
        std::fs::write(home.join("config.toml"), &edited).unwrap();
        assert_eq!(status(home), State::Stale);
        assert_eq!(install(home).unwrap(), Some(Done::Updated));
        let config = std::fs::read_to_string(home.join("config.toml")).unwrap();
        assert!(!config.contains("sha256:old"));
        assert!(config.contains("enabled = false"));
    }

    #[test]
    fn the_persons_script_is_left_alone() {
        let codex = tempfile::tempdir().unwrap();
        let home = codex.path();
        std::fs::write(path(home), "#!/bin/sh\n# mine\n").unwrap();
        assert_eq!(status(home), State::Taken);
        assert_eq!(install(home).unwrap(), None);
        assert!(!home.join("hooks.json").exists());
    }
}
