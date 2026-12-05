//! The dictation pane.
//!
//! Dictation runs inside otto-kit apps (the launcher's Ctrl+D) and the
//! otto-dictate input method, on otto-stt's speech models, not in the
//! compositor, so it serves no setting on the bus. Its settings are its own
//! file, `dictation.toml` in Otto's config folder: `model`, read by otto-stt
//! as each dictation starts, and `language`, read by otto-kit (see
//! `specs/dictation.md`). This pane writes it with `toml_edit`, one key at a
//! time, so comments and keys it does not show stay as they were. A change
//! applies to the next dictation; nothing reloads.
//!
//! The models are otto-stt's (`org.otto.Dictation1`): it lists Handy's
//! catalogue, downloads and removes them. While the pane is on screen a
//! thread follows its download signals.
//!
//! *Start dictation at login* is otto-dictate's XDG autostart entry, see
//! [`set_autostart`].

// Rust guideline compliant 2026-02-21

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use otto_kit::dbus::dictation::{DictationProxyBlocking, WireModel, SERVICE};
use otto_kit::desktop_file;
use toml_edit::DocumentMut;

use crate::discovery::Choice;
use crate::model::{untitled, Control, Group, Pane, Row};
use crate::settings_client::Value;

/// The Model pop-up. Like every identifier here it is the pane's own: the
/// settings store has never heard of it.
const MODEL_ID: &str = "dictation.model";
/// The Language pop-up.
const LANGUAGE_ID: &str = "dictation.language";
/// The Start dictation at login switch.
const AUTOSTART_ID: &str = "dictation.autostart";
/// What a model's row id starts with; the model's id follows.
const MODEL_ROW: &str = "dictation.models.";

/// The model otto-stt uses when `dictation.toml` names none.
const DEFAULT_MODEL: &str = "parakeet-unified-en-0.6b";

/// The languages the pop-up offers after Automatic: those Otto has a
/// catalogue for, by their ISO 639-1 code and their own name. A language
/// set by hand or taken from `LANG` that is not here still works, and shows
/// as its code.
const LANGUAGES: [(&str, &str); 11] = [
    ("en", "English"),
    ("de", "Deutsch"),
    ("es", "Español"),
    ("fr", "Français"),
    ("it", "Italiano"),
    ("ja", "日本語"),
    ("pl", "Polski"),
    ("pt", "Português"),
    ("ru", "Русский"),
    ("uk", "Українська"),
    ("zh", "中文"),
];

/// What `language` says to let the model detect the language.
const AUTO: &str = "auto";

// ---------------------------------------------------------------------------
// dictation.toml
// ---------------------------------------------------------------------------

/// What the pane shows of `dictation.toml`, each key `None` when unset.
#[derive(Debug, Clone, Default, PartialEq)]
struct DictationFile {
    /// A catalogue id; whether otto-stt offers it is otto-stt's to say.
    model: Option<String>,
    language: Option<String>,
}

/// Read what the pane shows of `text`. A file that does not parse shows as
/// unset, as otto-stt and otto-kit read it.
fn read_file(text: &str) -> DictationFile {
    let Ok(doc) = text.parse::<DocumentMut>() else {
        return DictationFile::default();
    };
    let string = |key: &str| {
        doc.get(key)
            .and_then(|item| item.as_str())
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    };
    DictationFile {
        model: string("model"),
        language: string("language").map(|language| language.to_ascii_lowercase()),
    }
}

/// `$XDG_CONFIG_HOME/otto/dictation.toml`, the file otto-stt and otto-kit
/// read.
fn config_path() -> Option<PathBuf> {
    otto_kit::xdg::otto_config_file("dictation.toml")
}

/// The file as last read, with its modification time then, so it is only
/// read again once something has written it.
type Cache = Option<(Option<SystemTime>, DictationFile)>;

fn cached() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// `dictation.toml`, read again whenever it has changed.
fn dictation_file() -> DictationFile {
    let path = config_path();
    let modified = path
        .as_deref()
        .and_then(|path| std::fs::metadata(path).ok())
        .and_then(|meta| meta.modified().ok());
    let mut cache = cached().lock().unwrap();
    if let Some((seen, file)) = cache.as_ref() {
        if *seen == modified {
            return file.clone();
        }
    }
    let file = path
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| read_file(&text))
        .unwrap_or_default();
    *cache = Some((modified, file.clone()));
    file
}

/// `text` with `key` set to `value`, everything else kept as it was. An
/// existing key has its value replaced in place, so the comment above it
/// stays with it.
///
/// # Errors
///
/// Fails when `text` is not TOML, so a file that does not parse is never
/// replaced by one that has lost everything in it.
fn with_key(text: &str, key: &str, value: toml_edit::Value) -> Result<String, String> {
    let mut doc = text.parse::<DocumentMut>().map_err(|err| err.to_string())?;
    match doc.get_mut(key).and_then(|item| item.as_value_mut()) {
        Some(old) => {
            // Keep the spacing and any comment trailing the old value.
            let decor = old.decor().clone();
            *old = value;
            *old.decor_mut() = decor;
        }
        None => {
            doc.insert(key, toml_edit::Item::Value(value));
        }
    }
    Ok(doc.to_string())
}

/// Set `key` in `dictation.toml` and remember what it now says.
fn write(key: &str, value: toml_edit::Value) {
    let Some(path) = config_path() else {
        eprintln!("dictation: no home folder to keep dictation.toml in");
        return;
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => {
            eprintln!("dictation: cannot read {}: {err}", path.display());
            return;
        }
    };
    let next = match with_key(&text, key, value) {
        Ok(next) => next,
        Err(err) => {
            eprintln!(
                "dictation: {} does not parse, leaving it alone: {err}",
                path.display()
            );
            return;
        }
    };
    if let Err(err) = otto_kit::fs::write_atomically(&path, next.as_bytes()) {
        eprintln!("dictation: cannot write {}: {err}", path.display());
        return;
    }
    *cached().lock().unwrap() = None;
    wake();
}

/// Set when what the pane shows moved off the main thread, until `main.rs`
/// repaints for it.
static DIRTY: AtomicBool = AtomicBool::new(false);

fn wake() {
    DIRTY.store(true, Ordering::Relaxed);
    otto_kit::AppContext::request_wakeup();
}

/// Whether the pane changed since the last call; `main.rs` polls this to
/// repaint.
pub fn take_dirty() -> bool {
    DIRTY.swap(false, Ordering::Relaxed)
}

// ---------------------------------------------------------------------------
// otto-stt's models
// ---------------------------------------------------------------------------

/// One model on offer, as otto-stt lists it.
#[derive(Debug, Clone, PartialEq)]
struct Model {
    id: String,
    name: String,
    description: String,
    size: u64,
    downloaded: bool,
}

impl From<WireModel> for Model {
    fn from((id, name, description, _languages, size, downloaded): WireModel) -> Self {
        Self {
            id,
            name,
            description,
            size,
            downloaded,
        }
    }
}

/// What otto-stt last said about its models.
#[derive(Debug, Clone, Default)]
struct Models {
    /// `None` until asked; `Some(Err)` when otto-stt couldn't be reached.
    list: Option<Result<Vec<Model>, String>>,
    /// Downloads in progress: bytes done and the total.
    downloading: HashMap<String, (u64, u64)>,
    /// Why the last download of a model failed.
    failed: HashMap<String, String>,
}

fn models() -> &'static Mutex<Models> {
    static MODELS: OnceLock<Mutex<Models>> = OnceLock::new();
    MODELS.get_or_init(Default::default)
}

fn bus() -> Result<zbus::blocking::Connection, String> {
    static BUS: OnceLock<Result<zbus::blocking::Connection, String>> = OnceLock::new();
    BUS.get_or_init(|| zbus::blocking::Connection::session().map_err(|e| e.to_string()))
        .clone()
}

fn proxy() -> Result<DictationProxyBlocking<'static>, String> {
    DictationProxyBlocking::new(&bus()?).map_err(|e| e.to_string())
}

/// Ask otto-stt for its models and the downloads running, starting it if
/// it isn't running.
fn refresh_models() {
    let answer = proxy().and_then(|proxy| {
        let list = proxy.list_models().map_err(|e| e.to_string())?;
        let downloading = proxy.downloading().unwrap_or_default();
        Ok((list, downloading))
    });
    let mut models = models().lock().unwrap();
    match answer {
        Ok((list, downloading)) => {
            models.list = Some(Ok(list.into_iter().map(Model::from).collect()));
            models
                .downloading
                .retain(|id, _| downloading.contains(id));
            for id in downloading {
                models.downloading.entry(id).or_insert((0, 0));
            }
        }
        Err(error) => {
            eprintln!("dictation: can't list otto-stt's models: {error}");
            models.list = Some(Err(error));
        }
    }
    drop(models);
    wake();
}

/// Follow otto-stt's download signals for as long as the app runs. Started
/// once, when the pane is first shown; it blocks on the bus between signals.
fn follow_downloads() -> Result<(), String> {
    let connection = bus()?;
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(SERVICE)
        .and_then(|rule| rule.interface("org.otto.Dictation1"))
        .map_err(|e| e.to_string())?
        .build();
    let signals = zbus::blocking::MessageIterator::for_match_rule(rule, &connection, None)
        .map_err(|e| e.to_string())?;
    for message in signals {
        let Ok(message) = message else { continue };
        let header = message.header();
        match header.member().map(|m| m.as_str()) {
            Some("DownloadProgress") => {
                if let Ok((id, done, total)) = message.body().deserialize::<(String, u64, u64)>() {
                    let mut models = models().lock().unwrap();
                    models.failed.remove(&id);
                    models.downloading.insert(id, (done, total));
                    drop(models);
                    wake();
                }
            }
            Some("DownloadFinished") => {
                if let Ok((id, downloaded, error)) =
                    message.body().deserialize::<(String, bool, String)>()
                {
                    finished(&id, downloaded, error);
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// A download ended. The first model downloaded becomes the one dictation
/// uses when the one picked isn't on disk.
fn finished(id: &str, downloaded: bool, error: String) {
    let mut models = models().lock().unwrap();
    models.downloading.remove(id);
    if !error.is_empty() {
        models.failed.insert(id.to_owned(), error);
    }
    let mut take_it = false;
    if let Some(Ok(list)) = models.list.as_mut() {
        if let Some(model) = list.iter_mut().find(|m| m.id == id) {
            model.downloaded |= downloaded;
        }
        let chosen = chosen_model(&dictation_file());
        take_it = downloaded && !list.iter().any(|m| m.id == chosen && m.downloaded);
    }
    drop(models);
    if take_it {
        write("model", id.into());
    }
    wake();
}

/// Run `call` on otto-stt on a thread of its own, then list the models
/// again.
fn ask(call: impl FnOnce(&DictationProxyBlocking<'static>) -> zbus::Result<()> + Send + 'static) {
    let spawned = std::thread::Builder::new()
        .name("dictation-models".into())
        .spawn(move || {
            match proxy() {
                Ok(proxy) => {
                    if let Err(error) = call(&proxy) {
                        eprintln!("dictation: otto-stt refused: {error}");
                    }
                }
                Err(error) => eprintln!("dictation: can't reach otto-stt: {error}"),
            }
            refresh_models();
        });
    if let Err(err) = spawned {
        eprintln!("dictation: could not ask otto-stt: {err}");
    }
}

/// Tell the pane whether it is on screen. Showing it lists the models
/// again, and the first time starts following the downloads.
pub fn set_shown(shown: bool) {
    static SHOWN: AtomicBool = AtomicBool::new(false);
    static FOLLOWING: AtomicBool = AtomicBool::new(false);
    if !shown {
        SHOWN.store(false, Ordering::Relaxed);
        return;
    }
    if SHOWN.swap(true, Ordering::Relaxed) {
        return;
    }
    let follow = !FOLLOWING.swap(true, Ordering::Relaxed);
    let spawned = std::thread::Builder::new()
        .name("dictation-models".into())
        .spawn(move || {
            refresh_models();
            if follow {
                if let Err(error) = follow_downloads() {
                    eprintln!("dictation: can't follow downloads: {error}");
                }
                FOLLOWING.store(false, Ordering::Relaxed);
            }
        });
    if let Err(err) = spawned {
        eprintln!("dictation: could not list the models: {err}");
    }
}

// ---------------------------------------------------------------------------
// The autostart entry
// ---------------------------------------------------------------------------

/// The entry's file name, the same in every autostart folder.
const AUTOSTART_FILE: &str = "otto-dictate.desktop";

/// The user's entry, `$XDG_CONFIG_HOME/autostart/otto-dictate.desktop`.
fn user_entry() -> Option<PathBuf> {
    Some(
        otto_kit::xdg::config_home()?
            .join("autostart")
            .join(AUTOSTART_FILE),
    )
}

/// The system's entry a package may install, from the first of
/// `$XDG_CONFIG_DIRS` that has one.
fn system_entry() -> Option<String> {
    otto_kit::xdg::config_dirs()
        .into_iter()
        .find_map(|dir| std::fs::read_to_string(dir.join("autostart").join(AUTOSTART_FILE)).ok())
}

/// Whether `entry` starts with the session: not `Hidden`, which the
/// autostart spec reads as deleted, and not switched off the GNOME way.
fn entry_starts(entry: &str) -> bool {
    desktop_file::value(entry, "Hidden") != Some("true")
        && desktop_file::value(entry, "X-GNOME-Autostart-enabled") != Some("false")
}

/// Whether otto-dictate starts at login: the user's entry decides where
/// there is one, since it overrides the system's of the same name, and the
/// system's where there is not.
fn autostart(user: Option<&str>, system: Option<&str>) -> bool {
    user.or(system).is_some_and(entry_starts)
}

/// An entry for a user without one, running otto-dictate from where
/// `install.sh` puts it, or from `PATH` when it is not there.
fn new_entry(home: Option<&Path>) -> String {
    let exec = home
        .map(|home| home.join(".local/bin/otto-dictate"))
        .filter(|path| path.is_file())
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "otto-dictate".into());
    [
        ("Type", "Application"),
        ("Name", "Dictation"),
        ("Comment", "Speech to text in any text field"),
        ("Exec", &exec),
        ("NoDisplay", "true"),
    ]
    .into_iter()
    .fold(String::new(), |entry, (key, value)| {
        desktop_file::with_value(&entry, key, value)
    })
}

/// The user's entry after turning autostart `on`, given what it says now
/// (`user`) and what the system's says (`system`). `None` when there is
/// nothing to write: off, with no entry anywhere to switch off.
///
/// Off writes `Hidden=true` into the user's entry rather than deleting it.
/// The autostart spec reads a `Hidden` entry as deleted, and a user's entry
/// overrides the system's of the same name, so this is the one way that also
/// switches off an entry a package installed in `/etc/xdg/autostart`, which
/// deleting the user's file would bring back. It also keeps the user's own
/// `Exec` line for when the switch goes back on. `X-GNOME-Autostart-enabled`
/// is kept in step for session managers that read it instead of `Hidden`.
fn autostart_entry(
    on: bool,
    user: Option<&str>,
    system: Option<&str>,
    home: Option<&Path>,
) -> Option<String> {
    let base = match (user, system) {
        (Some(user), _) => user.to_string(),
        (None, Some(system)) => system.to_string(),
        (None, None) if on => new_entry(home),
        (None, None) => return None,
    };
    let entry = desktop_file::with_value(&base, "Hidden", if on { "false" } else { "true" });
    Some(desktop_file::with_value(
        &entry,
        "X-GNOME-Autostart-enabled",
        if on { "true" } else { "false" },
    ))
}

/// Start otto-dictate at login, or stop doing so. Only its own entry is
/// touched.
fn set_autostart(on: bool) {
    let Some(path) = user_entry() else {
        eprintln!("dictation: no config folder to keep the autostart entry in");
        return;
    };
    let user = std::fs::read_to_string(&path).ok();
    let system = system_entry();
    let home = otto_kit::xdg::home();
    let Some(entry) = autostart_entry(on, user.as_deref(), system.as_deref(), home.as_deref())
    else {
        return;
    };
    if let Err(err) = otto_kit::fs::write_atomically(&path, entry.as_bytes()) {
        eprintln!("dictation: cannot write {}: {err}", path.display());
    }
}

/// Whether otto-dictate starts at login, read from the entries now.
fn autostart_now() -> bool {
    let user = user_entry().and_then(|path| std::fs::read_to_string(path).ok());
    autostart(user.as_deref(), system_entry().as_deref())
}

// ---------------------------------------------------------------------------
// The pane
// ---------------------------------------------------------------------------

/// The model dictation uses: the file's, else otto-stt's default.
fn chosen_model(file: &DictationFile) -> String {
    file.model.clone().unwrap_or_else(|| DEFAULT_MODEL.into())
}

fn language_label(language: &str) -> String {
    if language == AUTO {
        return otto_kit::t!("settings-dictation-language-auto").to_string();
    }
    LANGUAGES
        .iter()
        .find(|(code, _)| *code == language)
        .map(|(_, name)| name.to_string())
        .unwrap_or_else(|| language.to_string())
}

/// The language a dictation would use now: the file's, else the one the
/// locale names, as otto-kit works it out.
fn current_language(file: &DictationFile) -> String {
    file.language
        .clone()
        .or_else(otto_kit::i18n::env_language)
        .unwrap_or_else(|| AUTO.into())
}

/// The models otto-stt listed, or none when it hasn't or couldn't.
fn listed() -> Vec<Model> {
    match &models().lock().unwrap().list {
        Some(Ok(list)) => list.clone(),
        _ => Vec::new(),
    }
}

/// A model's name, or its id while the list isn't in.
fn model_label(id: &str) -> String {
    listed()
        .into_iter()
        .find(|model| model.id == id)
        .map_or_else(|| id.to_string(), |model| model.name)
}

/// The choices for one of the pane's pop-ups, or `None` for any other. The
/// Model pop-up offers the downloaded models.
pub fn menu_choices(id: &str) -> Option<Vec<Choice>> {
    match id {
        MODEL_ID => Some(
            listed()
                .into_iter()
                .filter(|model| model.downloaded)
                .map(|model| Choice {
                    label: model.name,
                    value: model.id,
                })
                .collect(),
        ),
        LANGUAGE_ID => Some(
            std::iter::once(AUTO)
                .chain(LANGUAGES.iter().map(|(code, _)| *code))
                .map(|code| Choice {
                    label: language_label(code),
                    value: code.to_string(),
                })
                .collect(),
        ),
        _ => None,
    }
}

/// What one of the pane's pop-ups shows for `value`, or `None` for any other.
pub fn display(id: &str, value: &str) -> Option<String> {
    match id {
        MODEL_ID => Some(model_label(value)),
        LANGUAGE_ID => Some(language_label(value)),
        _ => None,
    }
}

/// Take a choice from one of the pane's pop-ups. Returns whether `id` was
/// the pane's, taken or not.
pub fn choose(id: &str, value: &str) -> bool {
    match id {
        MODEL_ID => {
            if listed().iter().any(|model| model.id == value && model.downloaded) {
                write("model", value.into());
            }
            true
        }
        LANGUAGE_ID => {
            if value == AUTO || LANGUAGES.iter().any(|(code, _)| *code == value) {
                write("language", value.into());
            }
            true
        }
        _ => false,
    }
}

/// Take a value from the pane's switch. Returns whether `id` was the pane's.
pub fn apply(id: &str, value: &Value) -> bool {
    match (id, value) {
        (AUTOSTART_ID, Value::Bool(on)) => {
            set_autostart(*on);
            true
        }
        (AUTOSTART_ID, _) => true,
        _ => false,
    }
}

fn download_label() -> &'static str {
    otto_kit::t!("settings-dictation-download")
}
fn cancel_label() -> &'static str {
    otto_kit::t!("settings-dictation-cancel")
}
fn use_label() -> &'static str {
    otto_kit::t!("settings-dictation-use")
}
fn remove_label() -> &'static str {
    otto_kit::t!("settings-dictation-remove")
}

/// A row's buttons, made once.
fn buttons(labels: fn() -> Vec<&'static str>, cell: &'static OnceLock<Vec<&'static str>>) -> &'static [&'static str] {
    cell.get_or_init(labels)
}

fn download_buttons() -> &'static [&'static str] {
    static CELL: OnceLock<Vec<&'static str>> = OnceLock::new();
    buttons(|| vec![download_label()], &CELL)
}
fn cancel_buttons() -> &'static [&'static str] {
    static CELL: OnceLock<Vec<&'static str>> = OnceLock::new();
    buttons(|| vec![cancel_label()], &CELL)
}
fn downloaded_buttons() -> &'static [&'static str] {
    static CELL: OnceLock<Vec<&'static str>> = OnceLock::new();
    buttons(|| vec![use_label(), remove_label()], &CELL)
}

/// A press on a model row's button.
pub fn press(row: &str, button: &str) {
    let Some(id) = row.strip_prefix(MODEL_ROW).map(str::to_owned) else {
        return;
    };
    if button == download_label() {
        models().lock().unwrap().failed.remove(&id);
        ask(move |proxy| proxy.download(&id));
    } else if button == cancel_label() {
        ask(move |proxy| proxy.cancel_download(&id));
    } else if button == use_label() {
        write("model", id.into());
    } else if button == remove_label() {
        ask(move |proxy| proxy.remove(&id));
    }
}

/// `text` as a `&'static str`, kept once however often it is asked for: rows
/// want `'static` labels and identifiers, and these come from otto-stt's
/// catalogue, which is a few dozen models.
fn intern(text: String) -> &'static str {
    static INTERNED: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let mut interned = INTERNED.get_or_init(Default::default).lock().unwrap();
    interned
        .entry(text)
        .or_insert_with_key(|text| text.clone().leak())
}

/// A row this pane routes to itself, bound to one of its identifiers without
/// asking the settings store about it.
fn row(label: &'static str, control: Control, id: &'static str) -> Row {
    let mut row = Row::new(label, control);
    row.id = Some(id);
    row
}

/// One model's row: what it is, and what can be done with it now.
fn model_row(model: &Model, chosen: &str, state: &Models) -> Row {
    let size = otto_kit::format::file_size(model.size);
    let (control, detail) = if let Some(&(done, total)) = state.downloading.get(&model.id) {
        let total = if total == 0 { model.size } else { total };
        (
            Control::Button(cancel_buttons()),
            otto_kit::t_owned!(
                "settings-dictation-downloading",
                done = otto_kit::format::file_size(done),
                total = otto_kit::format::file_size(total)
            ),
        )
    } else if model.downloaded {
        let control = if model.id == chosen {
            Control::Value(otto_kit::t!("settings-dictation-in-use").to_string())
        } else {
            Control::Button(downloaded_buttons())
        };
        (control, format!("{} · {size}", model.description))
    } else if let Some(error) = state.failed.get(&model.id) {
        (
            Control::Button(download_buttons()),
            otto_kit::t_owned!("settings-dictation-download-failed", error = error.as_str()),
        )
    } else {
        (
            Control::Button(download_buttons()),
            format!("{} · {size}", model.description),
        )
    };
    row(
        intern(model.name.clone()),
        control,
        intern(format!("{MODEL_ROW}{}", model.id)),
    )
    .detail(detail)
}

pub fn build() -> Pane {
    let file = dictation_file();
    let chosen = chosen_model(&file);
    let state = models().lock().unwrap().clone();

    let mut model = row(
        otto_kit::t!("settings-dictation-model"),
        Control::Select(chosen.clone()),
        MODEL_ID,
    );
    let model_rows = match &state.list {
        None => vec![Row::new(
            otto_kit::t!("settings-dictation-models-checking"),
            Control::Value(String::new()),
        )],
        Some(Err(_)) => {
            model.inactive = true;
            vec![Row::new(
                otto_kit::t!("settings-dictation-models-unavailable"),
                Control::Value(String::new()),
            )]
        }
        Some(Ok(list)) => {
            match list.iter().find(|m| m.id == chosen) {
                Some(m) if m.downloaded => model = model.detail(m.description.clone()),
                _ => model = model.detail(otto_kit::t!("settings-dictation-model-missing")),
            }
            list.iter().map(|m| model_row(m, &chosen, &state)).collect()
        }
    };

    Pane {
        name: otto_kit::t!("settings-pane-dictation"),
        icon: "microphone",
        intro: Some(otto_kit::t!("settings-dictation-intro")),
        groups: vec![
            untitled(vec![
                model,
                row(
                    otto_kit::t!("settings-dictation-language"),
                    Control::Select(current_language(&file)),
                    LANGUAGE_ID,
                )
                .detail(otto_kit::t!("settings-dictation-language-detail")),
            ]),
            Group {
                title: Some(otto_kit::t!("settings-dictation-models").into()),
                rows: model_rows,
            },
            untitled(vec![row(
                otto_kit::t!("settings-dictation-autostart"),
                Control::Toggle(autostart_now()),
                AUTOSTART_ID,
            )
            .detail(otto_kit::t!("settings-dictation-autostart-detail"))]),
        ],
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "# Speech to text.\n# The model, picked in Settings.\nmodel = \"whisper-small\" # by Settings\nlanguage = \"it\"\nurl = \"http://box:8080/inference\"\n";

    #[test]
    fn reads_the_keys_it_shows() {
        let file = read_file(FILE);
        assert_eq!(file.model.as_deref(), Some("whisper-small"));
        assert_eq!(file.language.as_deref(), Some("it"));
        assert_eq!(chosen_model(&file), "whisper-small");
        // Unset, or a file that does not parse, is otto-stt's default.
        assert_eq!(read_file("model = "), DictationFile::default());
        assert_eq!(chosen_model(&DictationFile::default()), DEFAULT_MODEL);
    }

    #[test]
    fn writing_a_key_keeps_comments_and_the_rest() {
        let text = with_key(FILE, "model", "canary-180m-flash".into()).unwrap();
        assert!(
            text.contains("# The model, picked in Settings.\nmodel = \"canary-180m-flash\" # by Settings\n"),
            "{text}"
        );
        assert!(text.contains("url = \"http://box:8080/inference\""));
        let file = read_file(&text);
        assert_eq!(file.model.as_deref(), Some("canary-180m-flash"));
        assert_eq!(file.language.as_deref(), Some("it"));
        // Into a file that is not there yet, and never over one that is broken.
        assert_eq!(
            with_key("", "language", "auto".into()).unwrap(),
            "language = \"auto\"\n"
        );
        assert!(with_key("model = ", "language", "auto".into()).is_err());
    }

    const INSTALLED: &str = "[Desktop Entry]\nType=Application\nName=Dictation\nExec=/home/u/.local/bin/otto-dictate\nNoDisplay=true\nX-GNOME-Autostart-enabled=true\n";

    #[test]
    fn autostart_follows_the_users_entry_over_the_systems() {
        assert!(!autostart(None, None));
        assert!(autostart(Some(INSTALLED), None));
        assert!(autostart(None, Some(INSTALLED)));
        let hidden = desktop_file::with_value(INSTALLED, "Hidden", "true");
        assert!(!autostart(Some(&hidden), Some(INSTALLED)));
        assert!(!autostart(None, Some(&hidden)));
        let gnome_off = desktop_file::with_value(INSTALLED, "X-GNOME-Autostart-enabled", "false");
        assert!(!autostart(Some(&gnome_off), None));
        // A key of the same name in another group is not the entry's.
        assert!(autostart(
            Some("[Desktop Entry]\nExec=x\n[Desktop Action a]\nHidden=true\n"),
            None
        ));
    }

    #[test]
    fn switching_autostart_off_hides_the_entry_and_on_brings_it_back() {
        let off = autostart_entry(false, Some(INSTALLED), None, None).unwrap();
        assert!(!autostart(Some(&off), None));
        assert!(
            off.contains("Exec=/home/u/.local/bin/otto-dictate\n"),
            "{off}"
        );
        assert!(off.contains("X-GNOME-Autostart-enabled=false\n"));
        let on = autostart_entry(true, Some(&off), None, None).unwrap();
        assert!(autostart(Some(&on), None));
        assert!(on.contains("Hidden=false\n"));
        // A system entry is masked by a hidden copy of it.
        let masked = autostart_entry(false, None, Some(INSTALLED), None).unwrap();
        assert!(!autostart(Some(&masked), Some(INSTALLED)));
        // Nothing to switch off, nothing written; on, an entry is made.
        assert_eq!(autostart_entry(false, None, None, None), None);
        let made = autostart_entry(true, None, None, None).unwrap();
        assert!(autostart(Some(&made), None));
        assert_eq!(desktop_file::value(&made, "Exec"), Some("otto-dictate"));
    }

    #[test]
    fn the_autostart_entry_is_written_to_disk() {
        let dir =
            std::env::temp_dir().join(format!("otto-settings-autostart-{}", std::process::id()));
        let path = dir.join("autostart").join(AUTOSTART_FILE);
        let entry = autostart_entry(true, None, None, Some(&dir)).unwrap();
        otto_kit::fs::write_atomically(&path, entry.as_bytes()).unwrap();
        let read = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(autostart(Some(&read), None));
    }

    #[test]
    fn languages_show_by_their_own_name() {
        assert_eq!(language_label("it"), "Italiano");
        assert_eq!(language_label("nl"), "nl");
        assert_eq!(display(LANGUAGE_ID, "de").as_deref(), Some("Deutsch"));
        // A model shows by its id until otto-stt has listed it.
        assert_eq!(display(MODEL_ID, "whisper-small").as_deref(), Some("whisper-small"));
        assert_eq!(display("theme_scheme", "dark"), None);
        assert!(!choose("theme_scheme", "dark"));
    }
}
