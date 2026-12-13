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
//! *Start dictation at login* switches otto-dictate in the session's
//! `[[exec_once]]` list, through the Startup group.
//!
//! The one compositor setting here is the Caps Lock switch,
//! `input.caps_lock_dictation`: the compositor takes the key, so it is
//! served on the bus like any other key setting.

// Rust guideline compliant 2026-02-21

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use otto_kit::dbus::dictation::{DictationProxyBlocking, WireModel, SERVICE};
use toml_edit::DocumentMut;

use crate::discovery::Choice;
use crate::model::{untitled, Control, Group, Pane, Row};
use crate::settings_client::Value;

/// The Model pop-up. Like every identifier here it is the pane's own: the
/// settings store has never heard of it.
const MODEL_ID: &str = "dictation.model";
/// The Language pop-up.
const LANGUAGE_ID: &str = "dictation.language";
/// The switch for the sounds the microphone makes opening and closing.
const SOUNDS_ID: &str = "dictation.sounds";
/// The Start dictation at login switch.
const AUTOSTART_ID: &str = "dictation.autostart";
/// Caps Lock as the dictation key: a compositor setting.
const CAPS_LOCK_ID: &str = "input.caps_lock_dictation";
/// The keyboard options, which may already give Caps Lock another job.
const XKB_OPTIONS_ID: &str = "input.xkb_options";
/// Options that leave Caps Lock as Caps Lock on its own: `caps:` ones that
/// change how it locks, and the layout switches that need a modifier held.
const KEEPS_CAPS_LOCK: [&str; 8] = [
    "caps:capslock",
    "caps:internal",
    "caps:internal_nocancel",
    "caps:shift",
    "caps:shift_nocancel",
    "grp:alt_caps_toggle",
    "grp:shift_caps_toggle",
    "grp:ctrl_caps_toggle",
];
/// What a model's row id starts with; the model's id follows.
const MODEL_ROW: &str = "dictation.models.";
/// The row that shows or hides the models past the short list.
const MORE_ROW: &str = "dictation.more-models";
/// How many models the short list suggests, besides the downloaded ones.
const SUGGESTED: usize = 3;
/// The largest download the short list suggests, as otto-stt's recommended
/// model is.
const SUGGESTED_MAX_SIZE: u64 = 1_000_000_000;

/// The model otto-stt uses when `dictation.toml` names none, while it
/// hasn't said which.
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
    /// `sounds`: whether starting and stopping play a sound; off when unset.
    sounds: bool,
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
        sounds: doc
            .get("sounds")
            .and_then(|item| item.as_bool())
            .unwrap_or(false),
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
    /// ISO 639-1 codes of the languages it hears.
    languages: Vec<String>,
    size: u64,
    downloaded: bool,
}

impl From<WireModel> for Model {
    fn from((id, name, description, languages, size, downloaded): WireModel) -> Self {
        Self {
            id,
            name,
            description,
            languages,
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
    /// The model otto-stt runs on when `dictation.toml` names none: the
    /// recommended one for the language, or one already downloaded.
    in_use: Option<String>,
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
        let in_use = proxy.model().ok().filter(|id| !id.is_empty());
        Ok((list, downloading, in_use))
    });
    let mut models = models().lock().unwrap();
    match answer {
        Ok((list, downloading, in_use)) => {
            models.in_use = in_use;
            models.list = Some(Ok(list.into_iter().map(Model::from).collect()));
            models.downloading.retain(|id, _| downloading.contains(id));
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
    let in_use = models.in_use.clone();
    if let Some(Ok(list)) = models.list.as_mut() {
        if let Some(model) = list.iter_mut().find(|m| m.id == id) {
            model.downloaded |= downloaded;
        }
        let chosen = chosen_in(&dictation_file(), in_use.as_deref());
        take_it = downloaded && !list.iter().any(|m| m.id == chosen && m.downloaded);
    }
    drop(models);
    if take_it {
        write("model", id.into());
    }
    // The model otto-stt picks by itself may be this one now.
    refresh_models();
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

/// List otto-stt's models now, on this thread: for a preview, which draws
/// once.
pub fn load_now() {
    refresh_models();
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

/// The program the autostart switch starts at login, one of the Startup
/// group's components.
const DICTATE: &str = "otto-dictate";

/// The model dictation uses: the file's, else the one otto-stt picks.
fn chosen_model(file: &DictationFile) -> String {
    let in_use = models().lock().unwrap().in_use.clone();
    chosen_in(file, in_use.as_deref())
}

/// The model dictation uses, given the one otto-stt picks by itself.
fn chosen_in(file: &DictationFile, in_use: Option<&str>) -> String {
    file.model
        .clone()
        .unwrap_or_else(|| in_use.unwrap_or(DEFAULT_MODEL).to_owned())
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
            if listed()
                .iter()
                .any(|model| model.id == value && model.downloaded)
            {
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
            crate::panes::startup::set_component(DICTATE, *on);
            true
        }
        (AUTOSTART_ID, _) => true,
        (SOUNDS_ID, Value::Bool(on)) => {
            write("sounds", (*on).into());
            true
        }
        (SOUNDS_ID, _) => true,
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
fn show_label() -> &'static str {
    otto_kit::t!("settings-dictation-show")
}
fn hide_label() -> &'static str {
    otto_kit::t!("settings-dictation-hide")
}

/// A row's buttons, made once.
fn buttons(
    labels: fn() -> Vec<&'static str>,
    cell: &'static OnceLock<Vec<&'static str>>,
) -> &'static [&'static str] {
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
fn show_buttons() -> &'static [&'static str] {
    static CELL: OnceLock<Vec<&'static str>> = OnceLock::new();
    buttons(|| vec![show_label()], &CELL)
}
fn hide_buttons() -> &'static [&'static str] {
    static CELL: OnceLock<Vec<&'static str>> = OnceLock::new();
    buttons(|| vec![hide_label()], &CELL)
}

/// Whether the Models group lists every model, not just the short list.
static ALL_MODELS: AtomicBool = AtomicBool::new(false);

/// A press on a model row's button.
pub fn press(row: &str, button: &str) {
    if row == MORE_ROW {
        ALL_MODELS.store(button == show_label(), Ordering::Relaxed);
        wake();
        return;
    }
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

/// Whether the XKB `option` gives the Caps Lock key another job, so the
/// compositor leaves it alone: `caps:escape`, `ctrl:nocaps`,
/// `grp:caps_toggle` and the like. `shift:both_capslock` and `grp_led:caps`
/// only use Caps Lock's name.
fn remaps_caps_lock(option: &str) -> bool {
    let option = option.trim();
    option.contains("caps")
        && !option.starts_with("shift:")
        && !option.starts_with("grp_led:")
        && !KEEPS_CAPS_LOCK.contains(&option)
}

/// The Caps Lock switch, saying so when the keyboard options already remap
/// the key.
fn caps_lock_row() -> Row {
    let remapped = match crate::settings_client::value(XKB_OPTIONS_ID) {
        Some(Value::List(options)) => options.iter().any(|o| remaps_caps_lock(o)),
        _ => false,
    };
    let detail = if remapped {
        otto_kit::t!("settings-dictation-caps-lock-remapped")
    } else {
        otto_kit::t!("settings-dictation-caps-lock-detail")
    };
    Row::new(
        otto_kit::t!("settings-dictation-caps-lock"),
        Control::Toggle(false),
    )
    .id(CAPS_LOCK_ID)
    .detail(detail)
    .warning(remapped)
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

/// The Model row while the model in use isn't downloaded: a button that
/// downloads it, then the download's progress.
fn missing_model_row(model: &Model, state: &Models) -> Row {
    let id = intern(format!("{MODEL_ROW}{}", model.id));
    let label = otto_kit::t!("settings-dictation-model");
    if let Some(&(done, total)) = state.downloading.get(&model.id) {
        let total = if total == 0 { model.size } else { total };
        return row(label, Control::Button(cancel_buttons()), id).detail(otto_kit::t_owned!(
            "settings-dictation-downloading",
            done = otto_kit::format::file_size(done),
            total = otto_kit::format::file_size(total)
        ));
    }
    let detail = match state.failed.get(&model.id) {
        Some(error) => {
            otto_kit::t_owned!("settings-dictation-download-failed", error = error.as_str())
        }
        None => otto_kit::t_owned!(
            "settings-dictation-model-missing",
            name = model.name.as_str(),
            size = otto_kit::format::file_size(model.size)
        ),
    };
    row(label, Control::Button(download_buttons()), id).detail(detail)
}

/// The models the Models group lists before Show: the ones downloaded or
/// in use, and the first few in Handy's order that hear `language` and are
/// at most 1 GB.
fn short_list<'a>(list: &'a [Model], chosen: &str, language: &str) -> Vec<&'a str> {
    let kept = list.iter().filter(|m| m.downloaded || m.id == chosen);
    let suggested = list
        .iter()
        .filter(|m| m.size <= SUGGESTED_MAX_SIZE)
        .filter(|m| language == AUTO || m.languages.iter().any(|l| l == language))
        .take(SUGGESTED);
    let mut ids: Vec<&str> = Vec::new();
    for model in kept.chain(suggested) {
        if !ids.contains(&model.id.as_str()) {
            ids.push(&model.id);
        }
    }
    ids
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
                // Not on disk: the row downloads it, so dictation is one
                // press away.
                Some(m) => model = missing_model_row(m, &state),
                None => {}
            }
            let language = current_language(&file);
            let all = ALL_MODELS.load(Ordering::Relaxed);
            let shown = short_list(list, &chosen, &language);
            let mut rows: Vec<Row> = list
                .iter()
                .filter(|m| all || shown.contains(&m.id.as_str()))
                .map(|m| model_row(m, &chosen, &state))
                .collect();
            let hidden = list.len() - shown.len();
            if hidden > 0 {
                let (label, control) = if all {
                    (
                        otto_kit::t!("settings-dictation-fewer-models"),
                        Control::Button(hide_buttons()),
                    )
                } else {
                    (
                        intern(otto_kit::t_owned!(
                            "settings-dictation-more-models",
                            count = hidden
                        )),
                        Control::Button(show_buttons()),
                    )
                };
                rows.push(
                    row(label, control, MORE_ROW)
                        .detail(otto_kit::t!("settings-dictation-more-models-detail")),
                );
            }
            rows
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
                row(
                    otto_kit::t!("settings-dictation-sounds"),
                    Control::Toggle(file.sounds),
                    SOUNDS_ID,
                )
                .detail(otto_kit::t!("settings-dictation-sounds-detail")),
                caps_lock_row(),
            ]),
            Group {
                title: Some(otto_kit::t!("settings-dictation-models").into()),
                rows: model_rows,
            },
            untitled(vec![row(
                otto_kit::t!("settings-dictation-autostart"),
                Control::Toggle(crate::panes::startup::component_starts(DICTATE)),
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
        assert!(!file.sounds, "off when unset");
        assert!(read_file("sounds = true").sounds);
        // Unset, or a file that does not parse, is otto-stt's default.
        assert_eq!(read_file("model = "), DictationFile::default());
        assert_eq!(chosen_model(&DictationFile::default()), DEFAULT_MODEL);
    }

    #[test]
    fn writing_a_key_keeps_comments_and_the_rest() {
        let text = with_key(FILE, "model", "canary-180m-flash".into()).unwrap();
        assert!(
            text.contains(
                "# The model, picked in Settings.\nmodel = \"canary-180m-flash\" # by Settings\n"
            ),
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

    #[test]
    fn the_short_list_keeps_downloaded_models_and_suggests_three_for_the_language() {
        let model = |id: &str, languages: &[&str], downloaded| Model {
            id: id.into(),
            name: id.into(),
            description: String::new(),
            languages: languages.iter().map(|l| l.to_string()).collect(),
            size: 1,
            downloaded,
        };
        let list = [
            model("en-1", &["en"], false),
            model("multi-1", &["en", "it"], false),
            model("multi-2", &["it", "de"], false),
            model("multi-3", &["it"], false),
            Model {
                size: SUGGESTED_MAX_SIZE + 1,
                ..model("big", &["it"], false)
            },
            model("multi-4", &["it"], false),
            model("de-1", &["de"], true),
        ];
        assert_eq!(
            short_list(&list, "en-1", "it"),
            ["en-1", "de-1", "multi-1", "multi-2", "multi-3"]
        );
        assert_eq!(
            short_list(&list, "de-1", AUTO),
            ["de-1", "en-1", "multi-1", "multi-2"]
        );
    }

    #[test]
    fn options_that_give_caps_lock_another_job_are_seen() {
        for option in [
            "caps:escape",
            "caps:ctrl_modifier",
            "caps:swapescape",
            "ctrl:nocaps",
            "ctrl:swapcaps",
            "grp:caps_toggle",
        ] {
            assert!(remaps_caps_lock(option), "{option}");
        }
        for option in [
            "altwin:ctrl_win",
            "shift:both_capslock",
            "grp_led:caps",
            "caps:internal",
        ] {
            assert!(!remaps_caps_lock(option), "{option}");
        }
    }

    #[test]
    fn languages_show_by_their_own_name() {
        assert_eq!(language_label("it"), "Italiano");
        assert_eq!(language_label("nl"), "nl");
        assert_eq!(display(LANGUAGE_ID, "de").as_deref(), Some("Deutsch"));
        // A model shows by its id until otto-stt has listed it.
        assert_eq!(
            display(MODEL_ID, "whisper-small").as_deref(),
            Some("whisper-small")
        );
        assert_eq!(display("theme_scheme", "dark"), None);
        assert!(!choose("theme_scheme", "dark"));
    }
}
