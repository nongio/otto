//! Codex as the herdr backend runs it: its command line, where its
//! transcript (a "rollout") is, and the rollout read in Claude's shape.
//!
//! Codex keeps each session, a "thread", as
//! `$CODEX_HOME/sessions/YYYY/MM/DD/rollout-<time>-<thread id>.jsonl`, made at
//! the session's first prompt. It cannot be told which id to use, so a
//! running Codex's thread is found by the rollout it holds open: one of the
//! files in `/proc/<pid>/fd` of a Codex process in the terminal.

// Rust guideline compliant 2026-02-21

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The label a herdr terminal running Codex carries its thread id under.
pub const THREAD_LABEL: &str = "otto.codex_thread";

/// What Codex's input box starts with once it takes a prompt.
pub const READY: &str = "\u{203a} ";

/// The most processes [`rollout_held_by`] looks through under a terminal: a
/// Codex started through npm is a Node script with the native program as its
/// child, which runs tools of its own.
const MOST_PROCESSES: usize = 64;

/// Where Codex keeps its sessions: `sessions` in its home folder.
pub fn sessions_dir() -> Option<PathBuf> {
    Some(crate::codex_status::codex_home()?.join("sessions"))
}

/// The thread id a rollout's file name ends with.
pub fn thread_of(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let stem = name.strip_prefix("rollout-")?.strip_suffix(".jsonl")?;
    let id = stem.get(stem.len().checked_sub(36)?..)?;
    uuid::Uuid::parse_str(id).ok()?;
    Some(id.to_owned())
}

/// The rollout of `thread` under `sessions`, newest days first.
pub async fn rollout_in(sessions: &Path, thread: &str) -> Option<PathBuf> {
    let suffix = format!("-{thread}.jsonl");
    // Year, month and day folders, each level newest first.
    let mut folders = vec![sessions.to_path_buf()];
    for _ in 0..3 {
        let mut next = Vec::new();
        for folder in &folders {
            let mut found = children(folder).await;
            found.sort_unstable_by(|a, b| b.cmp(a));
            next.extend(found);
        }
        folders = next;
    }
    for folder in folders {
        for file in children(&folder).await {
            let named = file
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("rollout-") && name.ends_with(&suffix));
            if named {
                return Some(file);
            }
        }
    }
    None
}

/// The rollout of `thread`, wherever Codex keeps it.
pub async fn rollout(thread: &str) -> Option<PathBuf> {
    rollout_in(&sessions_dir()?, thread).await
}

/// The entries of a folder; none when it cannot be read.
async fn children(folder: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(mut entries) = tokio::fs::read_dir(folder).await else {
        return out;
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        out.push(entry.path());
    }
    out
}

/// The rollout a process under `roots` holds open, looking through their
/// children too: the session a running Codex is in.
pub fn rollout_held_by(roots: &[u32]) -> Option<PathBuf> {
    let sessions = sessions_dir()?;
    let mut seen = HashSet::new();
    let mut queue: Vec<u32> = roots.to_vec();
    while let Some(pid) = queue.pop() {
        if seen.len() >= MOST_PROCESSES || !seen.insert(pid) {
            continue;
        }
        let proc_dir = PathBuf::from(format!("/proc/{pid}"));
        if let Ok(fds) = std::fs::read_dir(proc_dir.join("fd")) {
            for fd in fds.flatten() {
                let Ok(target) = std::fs::read_link(fd.path()) else {
                    continue;
                };
                if target.starts_with(&sessions) && thread_of(&target).is_some() {
                    return Some(target);
                }
            }
        }
        queue.extend(child_pids(&proc_dir));
    }
    None
}

/// A process's children, from each of its threads' `children` list.
fn child_pids(proc_dir: &Path) -> Vec<u32> {
    let Ok(tasks) = std::fs::read_dir(proc_dir.join("task")) else {
        return Vec::new();
    };
    tasks
        .flatten()
        .filter_map(|task| std::fs::read_to_string(task.path().join("children")).ok())
        .flat_map(|children| {
            children
                .split_whitespace()
                .filter_map(|pid| pid.parse().ok())
                .collect::<Vec<u32>>()
        })
        .collect()
}

/// Whether a command line runs Codex: `codex` itself, or the npm package's
/// script under Node or Bun.
pub fn runs_codex(argv: &[&str]) -> bool {
    let named = |word: &&str| {
        Path::new(word)
            .file_name()
            .is_some_and(|name| name == "codex")
    };
    match argv {
        [program, ..] if named(program) => true,
        [runner, script, ..] => {
            let runner = Path::new(runner)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            matches!(runner, "node" | "bun") && named(script)
        }
        _ => false,
    }
}

/// The session's title in a terminal title Codex set: `<name> | <folder>`,
/// the name only once the session has one. `None` for one that names no
/// session.
pub fn title(terminal_title: &str, cwd: &Path) -> Option<String> {
    let folder = cwd.file_name()?.to_str()?;
    let title = terminal_title.trim();
    let title = title.trim_start_matches(|c: char| !c.is_alphanumeric());
    let name = title
        .strip_suffix(folder)
        .and_then(|rest| rest.trim_end().strip_suffix('|'))
        .map_or(title, str::trim);
    (!name.is_empty() && name != folder && !name.eq_ignore_ascii_case("codex"))
        .then(|| name.to_owned())
}

/// What a session's Codex is started with.
#[derive(Debug, Default)]
pub struct Start<'a> {
    /// The thread to resume, if it has one yet.
    pub thread: Option<&'a str>,
    pub model: Option<&'a str>,
    /// Otto's permission mode: `auto` lets Codex work in its folder without
    /// asking; anything else leaves Codex's own settings.
    pub mode: Option<&'a str>,
    /// Instructions added to Codex's own: the plugin agent's prompt, the
    /// client's.
    pub instructions: Vec<&'a str>,
    /// The client's MCP servers.
    pub mcp_servers: &'a [crate::agent::McpStdio],
}

/// Codex's command line for `start`. Settings go in as `-c key=value`
/// overrides, which Codex reads as TOML.
pub fn argv(start: &Start<'_>) -> Vec<String> {
    let mut argv = vec!["codex".to_owned()];
    if let Some(thread) = start.thread {
        argv.extend(["resume".to_owned(), thread.to_owned()]);
    }
    if let Some(model) = start.model.filter(|model| !model.is_empty()) {
        argv.extend(["-m".to_owned(), model.to_owned()]);
    }
    if start.mode == Some("auto") {
        argv.extend(
            [
                "--sandbox",
                "workspace-write",
                "--ask-for-approval",
                "never",
            ]
            .map(str::to_owned),
        );
    }
    let mut config = |key: String, value: String| {
        argv.extend(["-c".to_owned(), format!("{key}={value}")]);
    };
    if !start.instructions.is_empty() {
        config(
            "developer_instructions".to_owned(),
            toml_string(&start.instructions.join("\n\n")),
        );
    }
    for server in start.mcp_servers {
        // A dotted key: a name with anything else in it cannot be spelled.
        let plain = !server.name.is_empty()
            && server
                .name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !plain {
            tracing::warn!(name = %server.name, "an MCP server Codex cannot name is left out");
            continue;
        }
        let key = format!("mcp_servers.{}", server.name);
        config(
            format!("{key}.command"),
            toml_string(&server.command.to_string_lossy()),
        );
        let args: Vec<String> = server.args.iter().map(|arg| toml_string(arg)).collect();
        config(format!("{key}.args"), format!("[{}]", args.join(", ")));
        if !server.env.is_empty() {
            let env: Vec<String> = server
                .env
                .iter()
                .map(|(name, value)| format!("{} = {}", toml_string(name), toml_string(value)))
                .collect();
            config(format!("{key}.env"), format!("{{ {} }}", env.join(", ")));
        }
    }
    argv
}

/// `text` as a TOML string.
fn toml_string(text: &str) -> String {
    toml::Value::String(text.to_owned()).to_string()
}

/// A rollout as Claude's transcript. Codex writes each finished item as an
/// `item_completed` event: a prompt (`UserMessage`), a reply
/// (`AgentMessage`), a command it ran, a file it changed, an image it looked
/// at or a search; each becomes a Claude entry keyed by the item's id, a
/// tool a `tool_use` and its `tool_result` together. The end of a turn,
/// finished or stopped, is an `end_turn` entry. Lines that are not items
/// go, the model's own context with them (the `<environment_context>` and
/// instructions it is given are `response_item`s). An unfinished last line
/// stays unfinished.
pub fn as_claude(text: &str) -> String {
    let complete = text.rfind('\n').map_or("", |end| &text[..end]);
    let mut out = String::new();
    for line in complete.lines() {
        for entry in entries(line) {
            out.push_str(&entry.to_string());
            out.push('\n');
        }
    }
    out
}

/// The Claude entries one rollout line becomes.
fn entries(line: &str) -> Vec<Value> {
    let Ok(line) = serde_json::from_str::<Value>(line) else {
        return Vec::new();
    };
    if line.get("type").and_then(Value::as_str) != Some("event_msg") {
        return Vec::new();
    }
    let Some(payload) = line.get("payload") else {
        return Vec::new();
    };
    let text = |value: &Value, key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
    match payload.get("type").and_then(Value::as_str) {
        Some("item_completed") => payload.get("item").map(item).unwrap_or_default(),
        Some("task_complete" | "turn_aborted") => {
            let turn = text(payload, "turn_id").unwrap_or_default();
            vec![
                json!({ "type": "assistant", "uuid": format!("{turn}:end"), "message": {
                "content": [{ "type": "end" }],
                "stop_reason": "end_turn",
            } }),
            ]
        }
        _ => Vec::new(),
    }
}

/// The Claude entries one finished Codex item becomes.
fn item(item: &Value) -> Vec<Value> {
    let Some(id) = item.get("id").and_then(Value::as_str) else {
        return Vec::new();
    };
    let text = |key: &str| item.get(key).and_then(Value::as_str);
    let texts = || -> Vec<&str> {
        item.get("content")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|block| {
                block
                    .get("type")
                    .and_then(Value::as_str)
                    .is_some_and(|kind| kind.eq_ignore_ascii_case("text"))
            })
            .filter_map(|block| block.get("text").and_then(Value::as_str))
            .collect()
    };
    let (name, input, failed) = match text("type") {
        Some("UserMessage") => {
            let said = texts();
            if said.is_empty() {
                return Vec::new();
            }
            return vec![json!({ "type": "user", "uuid": id, "message": {
                "content": [{ "type": "text", "text": said.join("\n") }],
            } })];
        }
        Some("AgentMessage") => {
            let said = texts();
            if said.is_empty() {
                return Vec::new();
            }
            return vec![json!({ "type": "assistant", "uuid": id, "message": {
                "content": [{ "type": "text", "text": said.join("\n") }],
                "stop_reason": "tool_use",
            } })];
        }
        Some("CommandExecution") => {
            // `["/bin/zsh", "-lc", "<the command>"]`: the command is the last.
            let command = item
                .get("command")
                .and_then(Value::as_array)
                .and_then(|argv| argv.last())
                .and_then(Value::as_str)
                .unwrap_or_default();
            let failed = text("status") != Some("completed")
                || item
                    .get("exit_code")
                    .and_then(Value::as_i64)
                    .is_some_and(|code| code != 0);
            ("Bash", json!({ "command": command }), failed)
        }
        Some("FileChange") => {
            let path = item
                .get("changes")
                .and_then(Value::as_object)
                .and_then(|changes| changes.keys().next().cloned());
            (
                "Edit",
                json!({ "file_path": path }),
                text("status") != Some("completed"),
            )
        }
        Some("ImageView") => {
            let path = text("path").map(|path| path.strip_prefix("file://").unwrap_or(path));
            ("View", json!({ "path": path }), false)
        }
        Some("Extension") => (
            text("kind").unwrap_or("tool"),
            json!({ "query": text("query") }),
            false,
        ),
        Some("McpToolCall") => (
            text("tool").unwrap_or("mcp"),
            item.get("arguments").cloned().unwrap_or(Value::Null),
            text("status").is_some_and(|status| status != "completed"),
        ),
        _ => return Vec::new(),
    };
    vec![
        json!({ "type": "assistant", "uuid": id, "message": {
            "content": [{ "type": "tool_use", "id": id, "name": name, "input": input }],
            "stop_reason": "tool_use",
        } }),
        json!({ "type": "user", "uuid": format!("{id}:result"), "message": {
            "content": [{ "type": "tool_result", "tool_use_id": id, "is_error": failed }],
        } }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rollouts_name_ends_with_its_thread() {
        let path = Path::new(
            "/home/me/.codex/sessions/2026/12/06/rollout-2026-12-06T18-11-41-01a24c57-0504-7370-9041-5387554a2643.jsonl",
        );
        assert_eq!(
            thread_of(path).as_deref(),
            Some("01a24c57-0504-7370-9041-5387554a2643")
        );
        assert_eq!(thread_of(Path::new("/tmp/rollout-x.jsonl")), None);
        assert_eq!(thread_of(Path::new("/tmp/history.jsonl")), None);
    }

    #[tokio::test]
    async fn a_rollout_is_found_by_its_thread() {
        let sessions = tempfile::tempdir().unwrap();
        let day = sessions.path().join("2026/12/06");
        std::fs::create_dir_all(&day).unwrap();
        let thread = "01a24c57-0504-7370-9041-5387554a2643";
        let file = day.join(format!("rollout-2026-12-06T18-11-41-{thread}.jsonl"));
        std::fs::write(&file, "").unwrap();
        assert_eq!(rollout_in(sessions.path(), thread).await, Some(file));
        assert_eq!(
            rollout_in(sessions.path(), "01a24c57-0000-7370-9041-5387554a2643").await,
            None
        );
    }

    #[test]
    fn codex_is_told_by_its_command_line() {
        assert!(runs_codex(&["codex", "resume", "x"]));
        assert!(runs_codex(&["/usr/bin/codex"]));
        assert!(runs_codex(&["node", "/home/me/.nvm/bin/codex", "resume"]));
        assert!(!runs_codex(&["node", "server.js"]));
        assert!(!runs_codex(&["/bin/zsh"]));
        assert!(!runs_codex(&[]));
    }

    #[test]
    fn codexs_terminal_title_names_its_session() {
        let cwd = Path::new("/home/me/dev/bettona");
        assert_eq!(
            title("Research the tomb | bettona", cwd).as_deref(),
            Some("Research the tomb")
        );
        assert_eq!(title("bettona", cwd), None);
        assert_eq!(title("", cwd), None);
    }

    #[test]
    fn a_session_is_started_and_resumed_with_its_settings() {
        let servers = [crate::agent::McpStdio {
            name: "preview".to_owned(),
            command: PathBuf::from("/usr/bin/otto-preview"),
            args: vec!["--mcp".to_owned()],
            env: vec![("DOC".to_owned(), "/tmp/a \"b\".pdf".to_owned())],
        }];
        let start = Start {
            thread: None,
            model: Some("gpt-6"),
            mode: Some("auto"),
            instructions: vec!["You edit documents.", "Say \"hi\"."],
            mcp_servers: &servers,
        };
        let argv = argv(&start);
        assert_eq!(argv[..3], ["codex", "-m", "gpt-6"]);
        assert!(
            argv.windows(2)
                .any(|pair| pair == ["--ask-for-approval", "never"])
        );
        let overrides: Vec<&str> = argv
            .windows(2)
            .filter(|pair| pair[0] == "-c")
            .map(|pair| pair[1].as_str())
            .collect();
        // Each override reads back as TOML.
        let mut table = toml::Table::new();
        for each in &overrides {
            let parsed: toml::Table = each.parse().expect(each);
            table.extend(parsed);
        }
        assert_eq!(
            table["developer_instructions"].as_str(),
            Some("You edit documents.\n\nSay \"hi\".")
        );
        let names: Vec<&str> = overrides
            .iter()
            .filter_map(|each| each.split_once('=').map(|(key, _)| key))
            .collect();
        assert!(names.contains(&"mcp_servers.preview.command"));
        let env: toml::Table = overrides
            .iter()
            .find_map(|each| each.strip_prefix("mcp_servers.preview.env="))
            .map(|value| format!("env = {value}").parse().unwrap())
            .unwrap();
        assert_eq!(env["env"]["DOC"].as_str(), Some("/tmp/a \"b\".pdf"));

        let resumed = super::argv(&Start {
            thread: Some("t1"),
            ..Start::default()
        });
        assert_eq!(resumed, ["codex", "resume", "t1"]);
    }

    /// A rollout as Codex 0.156 writes one, shortened: the context it gives
    /// the model, a prompt, a command, a reply and the end of the turn.
    fn rollout() -> String {
        [
            r#"{"timestamp":"t","ordinal":0,"type":"session_meta","payload":{"id":"th1","cwd":"/tmp"}}"#,
            r#"{"timestamp":"t","ordinal":1,"type":"event_msg","payload":{"type":"task_started","turn_id":"u1"}}"#,
            r#"{"timestamp":"t","ordinal":2,"type":"response_item","payload":{"type":"message","role":"developer","content":[{"type":"input_text","text":"<permissions instructions>"}]}}"#,
            r#"{"timestamp":"t","ordinal":3,"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"<environment_context>\n  <cwd>/tmp</cwd>\n</environment_context>"}]}}"#,
            r#"{"timestamp":"t","ordinal":4,"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"Run echo hi"}]}}"#,
            r#"{"timestamp":"t","ordinal":5,"type":"event_msg","payload":{"type":"item_completed","turn_id":"u1","item":{"type":"UserMessage","id":"m1","content":[{"type":"text","text":"Run echo hi","text_elements":[]}]}}}"#,
            r#"{"timestamp":"t","ordinal":6,"type":"event_msg","payload":{"type":"item_completed","turn_id":"u1","item":{"type":"Reasoning","id":"r1","summary_text":[]}}}"#,
            r#"{"timestamp":"t","ordinal":7,"type":"response_item","payload":{"type":"custom_tool_call","call_id":"c1","name":"exec","input":"tools.exec_command({cmd:'echo hi'})"}}"#,
            r#"{"timestamp":"t","ordinal":8,"type":"event_msg","payload":{"type":"item_completed","turn_id":"u1","item":{"type":"CommandExecution","id":"x1","command":["/bin/zsh","-lc","echo hi"],"status":"completed","exit_code":0}}}"#,
            r#"{"timestamp":"t","ordinal":9,"type":"event_msg","payload":{"type":"item_completed","turn_id":"u1","item":{"type":"AgentMessage","id":"m2","content":[{"type":"Text","text":"It printed hi."}],"phase":"final_answer"}}}"#,
            r#"{"timestamp":"t","ordinal":10,"type":"response_item","payload":{"type":"message","role":"assistant","content":[{"type":"output_text","text":"It printed hi."}],"phase":"final_answer"}}"#,
            r#"{"timestamp":"t","ordinal":11,"type":"event_msg","payload":{"type":"task_complete","turn_id":"u1","last_agent_message":"It printed hi."}}"#,
            "",
        ]
        .join("\n")
    }

    #[test]
    fn a_codex_turn_reads_as_claude() {
        let claude = as_claude(&rollout());
        let lines: Vec<&str> = claude.lines().collect();
        assert_eq!(lines.len(), 5, "{claude}");
        let entry = |line: &str| serde_json::from_str::<Value>(line).unwrap();
        // The prompt, once: not the context the model is given.
        assert_eq!(entry(lines[0])["type"], "user");
        assert_eq!(
            entry(lines[0])["message"]["content"][0]["text"],
            "Run echo hi"
        );
        assert_eq!(entry(lines[1])["message"]["content"][0]["type"], "tool_use");
        assert_eq!(
            entry(lines[1])["message"]["content"][0]["input"]["command"],
            "echo hi"
        );
        assert_eq!(entry(lines[2])["message"]["content"][0]["is_error"], false);
        assert_eq!(
            entry(lines[3])["message"]["content"][0]["text"],
            "It printed hi."
        );
        assert_eq!(entry(lines[4])["message"]["stop_reason"], "end_turn");
    }

    #[test]
    fn a_failed_command_and_a_half_written_line() {
        let failed = r#"{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"CommandExecution","id":"x2","command":["/bin/sh","-lc","false"],"status":"completed","exit_code":1}}}"#;
        let claude = as_claude(&format!("{failed}\n{failed}"));
        let lines: Vec<&str> = claude.lines().collect();
        assert_eq!(lines.len(), 2, "the unfinished line waits");
        assert!(lines[1].contains(r#""is_error":true"#));
    }
}
