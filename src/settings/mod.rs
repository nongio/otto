//! The settings service: schema, validation, apply, persistence, announcement.
//!
//! Every change to a configured value — from the settings app, from a dock
//! context menu, from a handle drag — goes through [`set`], so that all of them
//! validate, apply, persist and announce identically. The order is fixed by
//! `specs/settings-app.md`: validate → apply → persist → announce, and a failure
//! to apply persists nothing.
//!
//! A setting the schema marks `Restart` is applied *as far as it can be*, which
//! is not at all: it is persisted and reported, but the running configuration
//! keeps the value the session started with. Writing it into the running
//! configuration would not make it live — nothing reconciles against it — it
//! would only let the code paths that happen to re-read it half-apply the
//! change (a new `screen_scale` would reach every window's next commit while
//! the outputs, the bar and the maximized geometry kept the old one). The
//! values written this session that the running system does not carry live in
//! [`pending`], and `Get`/`GetAll` answer from it so a client sees what the
//! next start will use.

pub mod apply;
pub mod schema;
pub mod value;

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use schema::{Apply, Invalid, Scope, SettingSpec};
use value::{SettingType, SettingValue};

use crate::config::Config;
use crate::state::{Backend, Otto};

/// What a successful `Set`/`Reset` reports back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Live now, and persisted.
    Applied,
    /// Persisted; takes effect on restart.
    PendingRestart,
}

impl Status {
    pub fn wire_name(self) -> &'static str {
        match self {
            Status::Applied => "applied",
            Status::PendingRestart => "pending-restart",
        }
    }
}

/// Why a `Set`/`Reset` failed. Each variant maps to one D-Bus error name.
#[derive(Debug)]
pub enum SetError {
    Unknown(String),
    InvalidType(String),
    OutOfRange(String),
    Unsupported(String),
    ApplyFailed(String),
    /// The system configuration locks the setting.
    Locked(String),
    /// The setting is only saved system-wide ([`Scope::System`]).
    SystemOnly(String),
}

impl std::fmt::Display for SetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SetError::Unknown(message)
            | SetError::InvalidType(message)
            | SetError::OutOfRange(message)
            | SetError::Unsupported(message)
            | SetError::ApplyFailed(message)
            | SetError::Locked(message)
            | SetError::SystemOnly(message) => f.write_str(message),
        }
    }
}

/// Walk a dotted path into a TOML document.
fn toml_at<'a>(doc: &'a toml::Value, path: &str) -> Option<&'a toml::Value> {
    let mut value = doc;
    for segment in path.split('.') {
        value = value.get(segment)?;
    }
    Some(value)
}

/// Write a dotted path into a TOML document, creating tables as needed.
fn toml_set(doc: &mut toml::Value, path: &str, new: toml::Value) -> Result<(), String> {
    let segments: Vec<&str> = path.split('.').collect();
    let (leaf, parents) = segments
        .split_last()
        .ok_or_else(|| "empty setting path".to_string())?;

    let mut value = doc;
    for segment in parents {
        let table = value
            .as_table_mut()
            .ok_or_else(|| format!("`{segment}` is not a table"))?;
        value = table
            .entry(segment.to_string())
            .or_insert_with(|| toml::Value::Table(Default::default()));
    }
    value
        .as_table_mut()
        .ok_or_else(|| format!("`{path}` is not a table"))?
        .insert(leaf.to_string(), new);
    Ok(())
}

/// The effective value of `spec` in `config`.
fn value_in(config_toml: &toml::Value, spec: &SettingSpec) -> SettingValue {
    toml_at(config_toml, spec.id)
        .and_then(|value| SettingValue::from_toml(value, spec.ty))
        // An `Option` field that is unset serialises to nothing at all; the
        // client is told the empty value rather than being left without one,
        // because `GetAll` must answer for every identifier `Describe` lists.
        .unwrap_or_else(|| SettingValue::empty(spec.ty))
}

/// `Config` as TOML, which is how settings are addressed generically.
fn config_toml(config: &Config) -> toml::Value {
    toml::Value::try_from(config).expect("config is always valid toml")
}

/// The `Restart` settings written this session, keyed by identifier: what the
/// next start will use where the running configuration still has the value
/// this session started with. A key is dropped again when the two agree.
fn pending() -> &'static Mutex<BTreeMap<&'static str, SettingValue>> {
    static PENDING: OnceLock<Mutex<BTreeMap<&'static str, SettingValue>>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Record that `spec` will be `value` at the next start, where `running` is
/// what the session is using now.
fn note_pending(spec: &SettingSpec, value: &SettingValue, running: &SettingValue) {
    let mut pending = pending().lock().unwrap_or_else(|p| p.into_inner());
    if value == running {
        pending.remove(spec.id);
    } else {
        pending.insert(spec.id, value.clone());
    }
}

/// The value a client is told for `spec`: what the next start will use for a
/// setting that is waiting on one, the running value otherwise.
fn reported_in(config_toml: &toml::Value, spec: &SettingSpec) -> SettingValue {
    // Machine-wide and systemd's: what is in force is what its files say,
    // whoever wrote them. The configuration's value stands in until they
    // have been read, or when they set none.
    if spec.id == "power_management.hibernate_delay" {
        if let Some(secs) = crate::power::hibernate_delay() {
            return SettingValue::Int(i64::from(secs));
        }
    }
    if spec.apply == Apply::Restart {
        let pending = pending().lock().unwrap_or_else(|p| p.into_inner());
        if let Some(value) = pending.get(spec.id) {
            return value.clone();
        }
    }
    value_in(config_toml, spec)
}

/// Every setting as a client sees it, in schema order.
fn reported_values(config: &Config) -> Vec<(&'static str, SettingValue)> {
    let doc = config_toml(config);
    schema::SETTINGS
        .iter()
        .map(|spec| (spec.id, reported_in(&doc, spec)))
        .collect()
}

/// The current effective value of every setting, in schema order.
///
/// For a `Restart` setting changed this session, "effective" means the value
/// the next start will use — the one that was persisted — not the one the
/// running session is still on.
pub fn all_values() -> Vec<(&'static str, SettingValue)> {
    reported_values(&Config::current())
}

/// The current effective value of one setting — see [`all_values`].
pub fn value_of(id: &str) -> Option<SettingValue> {
    let spec = schema::lookup(id)?;
    Some(reported_in(&config_toml(&Config::current()), spec))
}

/// The value the running session is using for `id`, regardless of what has
/// been persisted since.
fn running_value(id: &str) -> Option<SettingValue> {
    let spec = schema::lookup(id)?;
    Some(value_in(&config_toml(&Config::current()), spec))
}

/// The built-in default of one setting — what the compositor would use with no
/// configuration file at all.
pub fn default_of(spec: &SettingSpec) -> SettingValue {
    static DEFAULTS: OnceLock<toml::Value> = OnceLock::new();
    let doc = DEFAULTS.get_or_init(|| config_toml(&Config::default()));
    value_in(doc, spec)
}

/// Whether `locks`, the system configuration's `locked` list, covers `id`:
/// the key itself, or a table it lives in.
pub fn is_locked_by(locks: &[String], id: &str) -> bool {
    locks.iter().any(|lock| {
        id == lock
            || id
                .strip_prefix(lock.as_str())
                .is_some_and(|rest| rest.starts_with('.'))
    })
}

/// Whether the system configuration locks `id`. Reads `/etc/otto/config.toml`.
pub fn is_locked(id: &str) -> bool {
    is_locked_by(&crate::config::system_locks(), id)
}

/// Refuse a per-user change to a setting that is not the user's to change.
fn check_user_scope(spec: &SettingSpec) -> Result<(), SetError> {
    if spec.scope == Scope::System {
        return Err(SetError::SystemOnly(format!(
            "`{}` is saved system-wide only; use SetSystem",
            spec.id
        )));
    }
    if is_locked(spec.id) {
        return Err(SetError::Locked(format!(
            "`{}` is locked by the system configuration",
            spec.id
        )));
    }
    Ok(())
}

/// The identifiers currently set in the writable configuration file — what the
/// app needs to offer a per-setting revert.
pub fn overridden() -> Vec<&'static str> {
    let path = crate::config::writable_config_path();
    let Ok(doc) = crate::config::file::load_document(&path) else {
        return Vec::new();
    };
    schema::SETTINGS
        .iter()
        .filter(|spec| crate::config::file::get_key(&doc, spec.id).is_some())
        .map(|spec| spec.id)
        .collect()
}

/// Produce a copy of `config` with `id` set to `value`.
///
/// Goes through TOML rather than a field-by-field match: the identifier scheme
/// *is* the config structure, so one generic path cannot drift out of sync with
/// the schema the way forty hand-written arms would.
fn config_with(config: &Config, id: &str, value: &SettingValue) -> Result<Config, String> {
    let mut doc = config_toml(config);
    toml_set(&mut doc, id, value.to_toml())?;
    doc.try_into()
        .map_err(|err| format!("`{id}` is not a value the compositor accepts: {err}"))
}

/// Set one setting: validate, apply, persist, announce.
pub fn set<B: Backend + 'static>(
    state: &mut Otto<B>,
    id: &str,
    value: SettingValue,
) -> Result<Status, SetError> {
    let spec =
        schema::lookup(id).ok_or_else(|| SetError::Unknown(format!("no such setting `{id}`")))?;

    match spec.validate(&value) {
        Ok(()) => {}
        Err(Invalid::Type(message)) => return Err(SetError::InvalidType(message)),
        Err(Invalid::Range(message)) => return Err(SetError::OutOfRange(message)),
        Err(Invalid::Unavailable(message)) => return Err(SetError::Unsupported(message)),
    }

    if spec.apply == Apply::Unsupported {
        return Err(SetError::Unsupported(format!(
            "`{id}` cannot be changed on this system"
        )));
    }

    if let Err(refusal) = check_user_scope(spec) {
        // A live interaction (a dock drag) changes the running configuration
        // before it comes here to persist; put back what the layers say.
        if let Err(err) = reload(state) {
            tracing::warn!(id, %err, "cannot restore a refused setting");
        }
        return Err(refusal);
    }

    // Nothing to do only when the running system *and* the file already agree.
    // The file has to be checked separately: a live interaction such as a dock
    // resize changes the running configuration first and comes here to persist
    // it, so an effective-value comparison alone would drop the write.
    let stored = crate::config::stored_key(id);
    if value_of(id).is_some_and(|running| value.kept_as(&running))
        && stored
            .as_ref()
            .and_then(|stored| SettingValue::from_toml(stored, spec.ty))
            .is_some_and(|stored| value.kept_as(&stored))
    {
        return Ok(status_for(spec));
    }

    // A restart setting is not applied: the running configuration keeps what
    // the session started with (see the module doc), and the value only has
    // to be one the configuration can hold before it is persisted.
    if spec.apply == Apply::Restart {
        let next = config_with(&Config::current(), id, &value)
            .map_err(|reason| SetError::ApplyFailed(reason.to_string()))?;
        if !value.kept_as(&value_in(&config_toml(&next), spec)) {
            return Err(SetError::ApplyFailed(format!(
                "`{id}` could not be stored in the configuration"
            )));
        }
        crate::config::persist_key(id, &value.to_toml())
            .map_err(|reason| SetError::ApplyFailed(format!("could not persist: {reason}")))?;
        if let Some(running) = running_value(id) {
            note_pending(spec, &value, &running);
        }
        announce(&[(id.to_string(), value)]);
        return Ok(Status::PendingRestart);
    }

    // Apply. The previous snapshot is kept so a failure can leave the running
    // system exactly as it was — nothing is persisted unless the apply worked.
    let previous = Config::current();
    Config::update(|config| {
        if let Ok(next) = config_with(config, id, &value) {
            *config = next;
        }
    });
    if !value_of(id).is_some_and(|running| value.kept_as(&running)) {
        Config::update(|config| *config = (*previous).clone());
        return Err(SetError::ApplyFailed(format!(
            "`{id}` could not be stored in the running configuration"
        )));
    }

    if spec.apply == Apply::Live {
        if let Err(reason) = apply::apply_live(state, id) {
            Config::update(|config| *config = (*previous).clone());
            let _ = apply::apply_live(state, id);
            return Err(SetError::ApplyFailed(reason));
        }
    }

    // Persist. Only this key is written; every other key, section and comment
    // in the file is left alone.
    if let Err(reason) = crate::config::persist_key(id, &value.to_toml()) {
        Config::update(|config| *config = (*previous).clone());
        if spec.apply == Apply::Live {
            let _ = apply::apply_live(state, id);
        }
        return Err(SetError::ApplyFailed(format!(
            "could not persist: {reason}"
        )));
    }

    announce(&[(id.to_string(), value)]);
    Ok(status_for(spec))
}

/// Remove a setting from the writable configuration file, so it falls back to
/// whatever the lower layers provide.
pub fn reset<B: Backend + 'static>(state: &mut Otto<B>, id: &str) -> Result<Status, SetError> {
    let spec =
        schema::lookup(id).ok_or_else(|| SetError::Unknown(format!("no such setting `{id}`")))?;

    if spec.apply == Apply::Unsupported {
        return Err(SetError::Unsupported(format!(
            "`{id}` cannot be changed on this system"
        )));
    }
    check_user_scope(spec)?;

    crate::config::forget_key(id)
        .map_err(|reason| SetError::ApplyFailed(format!("could not persist: {reason}")))?;

    // The value now comes from the lower layers, which only a full reload can
    // tell us.
    reload(state)?;
    Ok(status_for(spec))
}

/// Re-read every configuration layer, then apply and announce whatever moved.
///
/// After a `Reset` or a system-wide save the effective values come from layers
/// this process did not write, and the reload may turn up other keys that
/// changed on disk since, so everything that moved is applied and announced.
pub fn reload<B: Backend + 'static>(state: &mut Otto<B>) -> Result<(), SetError> {
    let (previous, next) = Config::reload()
        .map_err(|reason| SetError::ApplyFailed(format!("could not reload config: {reason}")))?;
    reconcile(state, &previous, &next);
    Ok(())
}

/// A validated system-wide save: the request `otto-system-config` reads, and
/// whether any of it waits on a restart.
#[derive(Debug)]
pub struct SystemRequest {
    /// The request, as the TOML document the helper reads on stdin.
    pub text: String,
    /// What a successful save reports.
    pub status: Status,
}

/// Check a system-wide save against the schema and write it out as the
/// helper's request.
///
/// Every key must be a setting, every value must validate as `Set` would, and
/// `lock`/`unlock` must name settings too. Nothing is written here.
pub fn system_request(
    values: &[(String, SettingValue)],
    lock: &[String],
    unlock: &[String],
) -> Result<SystemRequest, SetError> {
    use toml_edit::{Array, DocumentMut, Item, Table};

    let known = |id: &str| {
        schema::lookup(id).ok_or_else(|| SetError::Unknown(format!("no such setting `{id}`")))
    };

    let mut set = Table::new();
    let mut status = Status::Applied;
    for (id, value) in values {
        let spec = known(id)?;
        match spec.validate(value) {
            Ok(()) => {}
            Err(Invalid::Type(message)) => return Err(SetError::InvalidType(message)),
            Err(Invalid::Range(message)) => return Err(SetError::OutOfRange(message)),
            Err(Invalid::Unavailable(message)) => return Err(SetError::Unsupported(message)),
        }
        if spec.apply == Apply::Unsupported {
            return Err(SetError::Unsupported(format!(
                "`{id}` cannot be changed on this system"
            )));
        }
        if spec.apply == Apply::Restart {
            status = Status::PendingRestart;
        }
        let edit = crate::config::file::to_edit_value(&value.to_toml())
            .ok_or_else(|| SetError::InvalidType(format!("`{id}` cannot be stored")))?;
        set.insert(id, Item::Value(edit));
    }

    let list = |ids: &[String]| -> Result<Item, SetError> {
        let mut array = Array::new();
        for id in ids {
            known(id)?;
            array.push(id.as_str());
        }
        Ok(toml_edit::value(array))
    };

    let mut doc = DocumentMut::new();
    if !lock.is_empty() {
        doc.insert("lock", list(lock)?);
    }
    if !unlock.is_empty() {
        doc.insert("unlock", list(unlock)?);
    }
    if !set.is_empty() {
        doc.insert("set", Item::Table(set));
    }
    Ok(SystemRequest {
        text: doc.to_string(),
        status,
    })
}

/// Apply and announce every setting whose effective value differs between two
/// configuration snapshots, `next` being the one a reload just installed.
///
/// Live settings are applied. Restart settings are put back to what `previous`
/// — the running session — had, and the reloaded value is what the next start
/// will use, so it is recorded as pending and announced instead.
pub fn reconcile<B: Backend + 'static>(state: &mut Otto<B>, previous: &Config, next: &Config) {
    let before = reported_values(previous);
    let previous_toml = config_toml(previous);
    let next_toml = config_toml(next);

    for spec in schema::SETTINGS {
        if spec.apply != Apply::Restart {
            continue;
        }
        note_pending(
            spec,
            &value_in(&next_toml, spec),
            &value_in(&previous_toml, spec),
        );
    }
    let pinned = Config::update(|config| {
        if let Some(restored) = with_restart_settings_of(config, &previous_toml) {
            *config = restored;
        }
    });

    for spec in schema::SETTINGS {
        if spec.apply == Apply::Live && value_in(&previous_toml, spec) != value_in(&next_toml, spec)
        {
            if let Err(reason) = apply::apply_live(state, spec.id) {
                tracing::warn!("Could not apply `{}` live: {reason}", spec.id);
            }
        }
    }

    let after = reported_values(&pinned);
    let changes: Vec<(String, SettingValue)> = before
        .iter()
        .zip(after)
        .filter(|((_, old), (_, new))| old != new)
        .map(|(_, (id, new))| (id.to_string(), new))
        .collect();
    announce(&changes);
}

/// A copy of `config` whose `Restart` settings carry the values in `source`.
///
/// `None` if the result is not a configuration the compositor accepts, which
/// cannot happen for values that came out of a `Config` in the first place.
fn with_restart_settings_of(config: &Config, source: &toml::Value) -> Option<Config> {
    let mut doc = config_toml(config);
    for spec in schema::SETTINGS {
        if spec.apply != Apply::Restart {
            continue;
        }
        match toml_at(source, spec.id) {
            Some(value) => toml_set(&mut doc, spec.id, value.clone()).ok()?,
            // An unset `Option` field: take the key out so it stays unset.
            None => toml_unset(&mut doc, spec.id),
        }
    }
    doc.try_into().ok()
}

/// Remove a dotted path from a TOML document, if present.
fn toml_unset(doc: &mut toml::Value, path: &str) {
    let (parent, leaf) = path.rsplit_once('.').unwrap_or(("", path));
    let mut value = doc;
    for segment in parent.split('.').filter(|s| !s.is_empty()) {
        let Some(next) = value.get_mut(segment) else {
            return;
        };
        value = next;
    }
    if let Some(table) = value.as_table_mut() {
        table.remove(leaf);
    }
}

fn status_for(spec: &SettingSpec) -> Status {
    match spec.apply {
        Apply::Live => Status::Applied,
        _ => Status::PendingRestart,
    }
}

/// Where announcements go. Set by the D-Bus service when it registers; unset in
/// tests and in a headless run without a session bus, where announcing is a
/// no-op rather than an error.
type Announcer = Box<dyn Fn(Vec<(String, SettingValue)>) + Send + Sync>;
static ANNOUNCER: OnceLock<Mutex<Option<Announcer>>> = OnceLock::new();

fn announcer() -> &'static Mutex<Option<Announcer>> {
    ANNOUNCER.get_or_init(|| Mutex::new(None))
}

/// Install the sink the `Changed` signal is emitted through.
pub fn set_announcer(announcer_fn: Announcer) {
    *announcer()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(announcer_fn);
}

/// Announce changed effective values to every observer.
///
/// Called for changes from any source, including in-compositor interactions, so
/// a settings app showing a value updates when the dock is dragged.
pub fn announce(changes: &[(String, SettingValue)]) {
    if changes.is_empty() {
        return;
    }
    let guard = announcer()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(announcer) = guard.as_ref() {
        announcer(changes.to_vec());
    }
}

static BACKEND: OnceLock<&'static str> = OnceLock::new();

/// Record which backend this session runs on, so the schema can say which
/// settings have an effect here. Set once, when the compositor starts.
pub fn set_backend(name: &'static str) {
    let _ = BACKEND.set(name);
}

/// Whether `spec` has any effect under the running backend. A session that
/// has not recorded one (a unit test) counts as every backend.
fn applies_here(spec: &SettingSpec) -> bool {
    spec.backends.is_empty()
        || BACKEND
            .get()
            .is_none_or(|backend| spec.backends.contains(backend))
}

/// Where a setting stands against the system configuration, as `Describe`
/// reports it.
#[derive(Debug, Default)]
struct SystemStanding {
    /// The value `/etc/otto/config.toml` sets, if it sets one.
    value: Option<SettingValue>,
    /// The system configuration locks the setting.
    locked: bool,
    /// The user's file sets a value other than the system one.
    overrides: bool,
}

/// `spec` against the system document and the user's writable file.
fn system_standing(
    spec: &SettingSpec,
    system: Option<&toml::Value>,
    locks: &[String],
    user: Option<&toml::Value>,
) -> SystemStanding {
    let value = system
        .and_then(|doc| toml_at(doc, spec.id))
        .and_then(|value| SettingValue::from_toml(value, spec.ty));
    let user_value = user
        .and_then(|doc| toml_at(doc, spec.id))
        .and_then(|value| SettingValue::from_toml(value, spec.ty));
    let overrides = match (&value, &user_value) {
        (Some(system), Some(user)) => !user.kept_as(system),
        _ => false,
    };
    SystemStanding {
        locked: is_locked_by(locks, spec.id),
        overrides,
        value,
    }
}

/// The writable configuration file as TOML, if it is there and parses.
fn user_document() -> Option<toml::Value> {
    let raw = std::fs::read_to_string(crate::config::writable_config_path()).ok()?;
    toml::from_str(&raw).ok()
}

/// The schema as the bus serves it: one dictionary per setting.
///
/// Reads the system and the user's configuration files, for each setting's
/// standing against the system-wide value.
pub fn describe() -> Vec<std::collections::HashMap<String, zbus::zvariant::OwnedValue>> {
    let system = crate::config::system_document();
    let locks = system
        .as_ref()
        .map(crate::config::locks_in)
        .unwrap_or_default();
    let user = user_document();
    schema::SETTINGS
        .iter()
        .map(|spec| {
            let standing = system_standing(spec, system.as_ref(), &locks, user.as_ref());
            let mut entry: std::collections::HashMap<String, zbus::zvariant::OwnedValue> =
                std::collections::HashMap::new();
            let put = |entry: &mut std::collections::HashMap<String, _>,
                       key: &str,
                       value: SettingValue| {
                entry.insert(key.to_string(), value.to_variant());
            };
            put(&mut entry, "id", SettingValue::Str(spec.id.to_string()));
            put(
                &mut entry,
                "type",
                SettingValue::Str(spec.ty.wire_name().to_string()),
            );
            put(
                &mut entry,
                "section",
                SettingValue::Str(spec.section().to_string()),
            );
            put(
                &mut entry,
                "label",
                SettingValue::Str(schema_text(spec.id, "label", spec.label)),
            );
            put(
                &mut entry,
                "description",
                SettingValue::Str(schema_text(spec.id, "description", spec.description)),
            );
            put(
                &mut entry,
                "apply",
                SettingValue::Str(spec.apply.wire_name().to_string()),
            );
            // What a `Reset` falls back to: the system value, when there is one.
            let default = standing.value.clone().unwrap_or_else(|| default_of(spec));
            entry.insert("default".to_string(), default.to_variant());
            put(
                &mut entry,
                "scope",
                SettingValue::Str(spec.scope.wire_name().to_string()),
            );
            if let Some(value) = &standing.value {
                entry.insert("system_value".to_string(), value.to_variant());
            }
            put(&mut entry, "locked", SettingValue::Bool(standing.locked));
            put(
                &mut entry,
                "overrides_system",
                SettingValue::Bool(standing.overrides),
            );
            if let Some(min) = spec.min {
                entry.insert("min".to_string(), numeric(spec.ty, min).to_variant());
            }
            if let Some(max) = spec.max {
                entry.insert("max".to_string(), numeric(spec.ty, max).to_variant());
            }
            if let Some(step) = spec.step {
                entry.insert("step".to_string(), numeric(spec.ty, step).to_variant());
            }
            let choices = spec.choices_now();
            if !choices.is_empty() {
                // Labels for the choices past the static list, such as the
                // widgets a customised theme adds, come from their names.
                let labels = spec
                    .choice_labels
                    .iter()
                    .map(|c| choice_label(c))
                    .chain(
                        choices[spec.choices.len()..]
                            .iter()
                            .map(|name| crate::desktop_widget::widget_label(name)),
                    )
                    .collect();
                put(&mut entry, "choices", SettingValue::StrList(choices));
                if !spec.choice_labels.is_empty() {
                    put(&mut entry, "choice_labels", SettingValue::StrList(labels));
                }
            }
            let unavailable = spec.unavailable_now();
            if !unavailable.is_empty() {
                put(
                    &mut entry,
                    "unavailable_choices",
                    SettingValue::StrList(unavailable.iter().map(|c| c.to_string()).collect()),
                );
            }
            // Only for a setting tied to some backends, so a client reads a
            // missing key as "applies".
            if !spec.backends.is_empty() {
                put(
                    &mut entry,
                    "applies_here",
                    SettingValue::Bool(applies_here(spec)),
                );
            }
            entry
        })
        .collect()
}

/// A schema string, translated if the catalogue has it.
///
/// The schema is a compile-time `static`, so its labels and descriptions
/// cannot be catalogue lookups themselves. They are keyed off the setting's
/// own identifier instead — `dock.autohide` becomes `schema-dock-autohide-label`
/// — which means adding a setting needs no catalogue entry to keep working:
/// the English written beside it in the schema is the fallback.
fn schema_text(id: &str, part: &str, english: &str) -> String {
    let slug: String = id
        .chars()
        .map(|c| if c == '.' || c == '_' { '-' } else { c })
        .collect();
    otto_kit::i18n::lookup_or(&format!("schema-{slug}-{part}"), english)
}

/// Resolve a choice label for display.
///
/// The schema is a compile-time `static`, so its labels cannot themselves be
/// looked up — they hold catalogue keys instead, and are resolved here, on the
/// way out to the client.
///
/// Labels that are not keys pass through untouched. That is the path for a
/// choice named by something outside the catalogue — a cursor or icon theme
/// found on disk, a sound theme, a keyboard layout — where the value the user
/// picks is its own name and translating it would name nothing.
fn choice_label(label: &str) -> String {
    if label.starts_with("settings-choice-") {
        return otto_kit::t_owned!(label);
    }
    label.to_string()
}

/// A bound, typed the way the setting itself is typed, so a client can compare
/// it against the value without converting.
fn numeric(ty: SettingType, number: f64) -> SettingValue {
    match ty {
        SettingType::Int => SettingValue::Int(number as i64),
        _ => SettingValue::Double(number),
    }
}

#[cfg(test)]
mod l10n_tests {
    use super::*;
    use std::collections::HashSet;

    /// Every `schema-*` key in the catalogue names a setting that exists.
    ///
    /// The keys are derived from setting identifiers rather than written by
    /// hand, so a typo or a renamed setting leaves an entry nothing will ever
    /// look up. Nothing breaks when that happens — the row quietly falls back
    /// to English — which is precisely why it needs a test: the failure is
    /// invisible in the running desktop until someone reads the pane in their
    /// own language and finds half of it untranslated.
    #[test]
    fn every_schema_key_names_a_real_setting() {
        let live: HashSet<String> = schema::SETTINGS
            .iter()
            .flat_map(|spec| {
                let slug: String = spec
                    .id
                    .chars()
                    .map(|c| if c == '.' || c == '_' { '-' } else { c })
                    .collect();
                [
                    format!("schema-{slug}-label"),
                    format!("schema-{slug}-description"),
                ]
            })
            .collect();

        let mut stale: Vec<String> = otto_kit::i18n::source_keys()
            .into_iter()
            .filter(|k| k.starts_with("schema-") && !live.contains(k))
            .collect();
        stale.sort();
        assert!(
            stale.is_empty(),
            "catalogue keys naming no setting (a rename or a typo):\n{}",
            stale.join("\n")
        );
    }

    /// Every setting has both of its strings in the catalogue.
    ///
    /// Not a correctness requirement — a missing entry falls back to the
    /// English beside it in the schema — but a new setting that never reaches
    /// the translators is a slow leak of English back into the interface.
    #[test]
    fn every_setting_has_catalogue_entries() {
        let source = otto_kit::i18n::source_keys();
        let mut missing = Vec::new();
        for spec in schema::SETTINGS {
            let slug: String = spec
                .id
                .chars()
                .map(|c| if c == '.' || c == '_' { '-' } else { c })
                .collect();
            for part in ["label", "description"] {
                let key = format!("schema-{slug}-{part}");
                if !source.contains(&key) {
                    missing.push(key);
                }
            }
        }
        assert!(
            missing.is_empty(),
            "settings with no catalogue entry — add them to en-GB.ftl:\n{}",
            missing.join("\n")
        );
    }

    /// A setting the catalogue has never heard of still renders its English.
    #[test]
    fn an_unknown_setting_keeps_its_english() {
        assert_eq!(
            schema_text("not.a.real.setting", "label", "Fallback text"),
            "Fallback text"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_read_out_of_the_config_by_dotted_path() {
        let mut config = Config::default();
        config.dock.size = 1.75;
        config.input.pointer_accel_speed = -0.5;
        let doc = config_toml(&config);

        assert_eq!(
            value_in(&doc, schema::lookup("dock.size").expect("exists")),
            SettingValue::Double(1.75)
        );
        assert_eq!(
            value_in(
                &doc,
                schema::lookup("input.pointer_accel_speed").expect("exists")
            ),
            SettingValue::Double(-0.5)
        );
        assert_eq!(
            value_in(&doc, schema::lookup("dock.position").expect("exists")),
            SettingValue::Str("bottom".to_string())
        );
    }

    #[test]
    fn an_unset_option_reads_as_the_empty_value() {
        let doc = config_toml(&Config::default());
        assert_eq!(
            value_in(&doc, schema::lookup("icon_theme").expect("exists")),
            SettingValue::Str(String::new())
        );
    }

    #[test]
    fn setting_a_value_round_trips_through_the_config() {
        let config = Config::default();
        let next = config_with(&config, "dock.autohide", &SettingValue::Bool(true))
            .expect("dock.autohide is settable");
        assert!(next.dock.autohide);
        assert_eq!(next.dock.size, config.dock.size);

        let next = config_with(&next, "dock.position", &SettingValue::Str("left".into()))
            .expect("dock.position is settable");
        assert_eq!(next.dock.position, crate::config::DockPosition::Left);
        // The unrelated change above is still there.
        assert!(next.dock.autohide);
    }

    #[test]
    fn a_value_the_config_cannot_hold_is_refused() {
        let config = Config::default();
        assert!(config_with(
            &config,
            "dock.position",
            &SettingValue::Str("sideways".into())
        )
        .is_err());
    }

    #[test]
    fn a_restart_setting_is_reported_as_pending_but_left_out_of_the_running_config() {
        let spec = schema::lookup("font_family").expect("exists");
        assert_eq!(spec.apply, Apply::Restart);
        let running = config_toml(&Config::default());
        let was = value_in(&running, spec);
        let wanted = SettingValue::Str("Pending Sans".into());

        note_pending(spec, &wanted, &was);
        assert_eq!(reported_in(&running, spec), wanted);
        // The running configuration is what it was; only the report changed.
        assert_eq!(value_in(&running, spec), was);

        // Writing the running value back clears the pending entry.
        note_pending(spec, &was, &was);
        assert_eq!(reported_in(&running, spec), was);
        assert!(!pending().lock().unwrap().contains_key(spec.id));
    }

    #[test]
    fn restart_settings_are_restored_from_the_previous_snapshot() {
        let previous = Config::default();
        let mut next = Config::default();
        next.screen_scale = 2.0;
        next.dock.autohide = true;
        next.icon_theme = Some("Papirus".into());

        let restored =
            with_restart_settings_of(&next, &config_toml(&previous)).expect("valid config");
        // Restart settings go back to the running values.
        assert_eq!(restored.screen_scale, previous.screen_scale);
        // Live settings are left as reloaded.
        assert!(restored.dock.autohide);
        assert_eq!(restored.icon_theme, next.icon_theme);
    }

    #[test]
    fn defaults_come_from_the_built_in_config() {
        assert_eq!(
            default_of(schema::lookup("dock.size").expect("exists")),
            SettingValue::Double(1.0)
        );
        assert_eq!(
            default_of(schema::lookup("dock.magnification").expect("exists")),
            SettingValue::Bool(true)
        );
    }

    #[test]
    fn describe_answers_for_every_setting_get_all_lists() {
        let described: Vec<String> = describe()
            .into_iter()
            .filter_map(|entry| {
                entry
                    .get("id")
                    .and_then(|id| <&str>::try_from(&**id).ok())
                    .map(str::to_string)
            })
            .collect();
        assert_eq!(described.len(), schema::SETTINGS.len());
        for spec in schema::SETTINGS {
            assert!(described.iter().any(|id| id == spec.id));
        }
    }

    #[test]
    fn a_lock_covers_the_key_and_what_is_under_a_locked_table() {
        let locks = vec!["dock.size".to_string(), "lock".to_string()];
        assert!(is_locked_by(&locks, "dock.size"));
        assert!(is_locked_by(&locks, "lock.on_suspend"));
        assert!(!is_locked_by(&locks, "dock.size_extra"));
        assert!(!is_locked_by(&locks, "locales"));
        assert!(!is_locked_by(&[], "dock.size"));
    }

    #[test]
    fn standing_against_the_system_value() {
        let spec = schema::lookup("dock.size").expect("exists");
        let doc = |text: &str| toml::from_str::<toml::Value>(text).expect("parses");
        let system = doc("locked = [\"dock.size\"]\n[dock]\nsize = 1.5\n");
        let locks = crate::config::locks_in(&system);

        let same = system_standing(
            spec,
            Some(&system),
            &locks,
            Some(&doc("[dock]\nsize = 1.5\n")),
        );
        assert_eq!(same.value, Some(SettingValue::Double(1.5)));
        assert!(same.locked);
        assert!(!same.overrides);

        let other = system_standing(spec, Some(&system), &[], Some(&doc("[dock]\nsize = 2.0\n")));
        assert!(other.overrides);
        assert!(!other.locked);

        let none = system_standing(spec, None, &[], Some(&doc("[dock]\nsize = 2.0\n")));
        assert_eq!(none.value, None);
        assert!(!none.overrides);
    }

    #[test]
    fn a_system_request_is_validated_and_written_for_the_helper() {
        let request = system_request(
            &[
                ("dock.size".to_string(), SettingValue::Double(1.5)),
                (
                    "login.greeter_args".to_string(),
                    SettingValue::StrList(vec!["--fullscreen".into()]),
                ),
            ],
            &["dock.size".to_string()],
            &["lock.on_suspend".to_string()],
        )
        .expect("valid");
        assert_eq!(request.status, Status::PendingRestart);
        let doc: toml::Value = toml::from_str(&request.text).expect("the request is TOML");
        assert_eq!(doc["set"]["dock.size"].as_float(), Some(1.5));
        assert_eq!(
            doc["set"]["login.greeter_args"][0].as_str(),
            Some("--fullscreen")
        );
        assert_eq!(doc["lock"][0].as_str(), Some("dock.size"));
        assert_eq!(doc["unlock"][0].as_str(), Some("lock.on_suspend"));

        assert!(matches!(
            system_request(&[("dock.siz".into(), SettingValue::Double(1.0))], &[], &[]),
            Err(SetError::Unknown(_))
        ));
        assert!(matches!(
            system_request(&[("dock.size".into(), SettingValue::Double(9.0))], &[], &[]),
            Err(SetError::OutOfRange(_))
        ));
        assert!(matches!(
            system_request(&[], &["not.a.setting".into()], &[]),
            Err(SetError::Unknown(_))
        ));
    }

    /// The renderer tells a client what this build and this session can do
    /// with it, and nothing else carries those keys.
    #[test]
    fn describe_says_where_the_renderer_applies() {
        let entries = describe();
        let entry_for = |id: &str| {
            entries
                .iter()
                .find(|entry| {
                    entry
                        .get("id")
                        .and_then(|value| <&str>::try_from(&**value).ok())
                        == Some(id)
                })
                .expect("described")
        };

        let renderer = entry_for("rendering.renderer");
        assert!(renderer.contains_key("applies_here"));
        assert_eq!(
            renderer.contains_key("unavailable_choices"),
            !cfg!(feature = "vulkan")
        );

        let dock = entry_for("dock.size");
        assert!(!dock.contains_key("applies_here"));
        assert!(!dock.contains_key("unavailable_choices"));
    }
}
