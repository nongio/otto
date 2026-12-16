use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, RwLock};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub mod default_apps;
pub mod file;
pub mod shortcuts;
pub mod wallpaper;

pub use wallpaper::{save_output_wallpaper, WallpaperOverride};

use shortcuts::{build_bindings, ShortcutBinding, ShortcutMap};
use toml::map::Entry;
use tracing::warn;

use crate::theme::ThemeScheme;

/// One `[[exec_once]]` entry: a command the session starts once, at login.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecOnceConfig {
    pub cmd: String,
    #[serde(default)]
    pub args: Vec<String>,
    /// `false` keeps the entry, and its place in the list, without starting
    /// it: how the Settings app switches one off.
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
}

fn enabled_by_default() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub screen_scale: f64,
    #[serde(default)]
    pub displays: DisplaysConfig,
    pub cursor_theme: String,
    pub icon_theme: Option<String>,
    pub cursor_size: u32,
    #[serde(default)]
    pub input: InputConfig,
    #[serde(default)]
    pub dock: DockConfig,
    #[serde(default)]
    pub appswitcher: AppSwitcherConfig,
    #[serde(default)]
    pub window_shadow: WindowShadowConfig,
    #[serde(default)]
    pub layer_shell: LayerShellConfig,
    #[serde(default)]
    pub power_management: PowerManagementConfig,
    #[serde(default)]
    pub accessibility: AccessibilityConfig,
    #[serde(default)]
    pub audio: AudioConfig,
    pub font_family: String,
    pub keyboard_repeat_delay: i32,
    pub keyboard_repeat_rate: i32,
    pub theme_scheme: ThemeScheme,
    pub gtk_theme: Option<String>,
    pub background_image: String,
    /// The colour of the gradient shown when there is no wallpaper, and of
    /// what shows around a fitted or centred one.
    pub background_color: String,
    /// How the wallpaper fills the screen: `fill`, `fit`, `stretch`, `center`,
    /// `tile` or `span`. Anything else is read as `fill`. See
    /// [`Config::wallpaper_layout`].
    pub background_mode: String,
    /// Which part of a cropped wallpaper shows, and where a smaller one sits,
    /// as fractions across and down: CSS's `object-position`. `0.5`
    /// centres.
    pub background_position_x: f64,
    pub background_position_y: f64,
    /// Extra magnification in `fill` and `span` modes, from 1.0, panned by
    /// the position.
    pub background_zoom: f64,
    /// Per-output wallpaper overrides, keyed by output name:
    /// `[background_outputs."DP-1"]`. See [`wallpaper::WallpaperOverride`].
    #[serde(default)]
    pub background_outputs: BTreeMap<String, WallpaperOverride>,
    pub locales: Vec<String>,
    pub use_10bit_color: bool,
    /// The accent colour Otto's own interface paints with: a palette name,
    /// which follows the light and dark schemes, or a `#RGB`/`#RRGGBB`
    /// literal, which does not. Anything else falls back to blue — see
    /// `theme::accent_from`.
    #[serde(default = "default_accent_color")]
    pub accent_color: String,
    /// Rounded corners on the desktop's own chrome: the dock's background, the
    /// top bar, window decorations, and the panels the desktop draws itself —
    /// the selectors, the app switcher, and the volume and brightness OSD.
    /// `false` squares them all off.
    ///
    /// Read at startup and published to the components in the environment (see
    /// `otto_kit::corners`), so changing it takes a restart.
    #[serde(default = "default_rounded_corners")]
    pub rounded_corners: bool,
    /// Frosting: the translucent, blurred material behind the desktop's own
    /// chrome — the dock, the top bar, the launcher, the app switcher, the
    /// exposé labels, the OSD and the selectors. `false` draws the same
    /// surfaces nearly opaque instead, and the compositor stops blurring the
    /// desktop for them.
    ///
    /// Applies live; published to the components like `rounded_corners`.
    #[serde(default = "default_frosting")]
    pub frosting: bool,
    /// Which end of a window's titlebar the close, minimize and zoom controls
    /// sit at: `"left"` or `"right"`. On the right the three swap order, so
    /// close stays the outermost one.
    ///
    /// Published to the components the same way `rounded_corners` is (see
    /// `otto_kit::controls_side`), so changing it takes a restart.
    #[serde(default = "default_window_controls_side")]
    pub window_controls_side: String,
    /// Whether a window's titlebar shows the third traffic light, the zoom
    /// (maximize) dot. Off by default: Otto zooms a window on a double click
    /// of its titlebar, so the dot is redundant unless you want it.
    ///
    /// Published to the components the same way `window_controls_side` is (see
    /// `otto_kit::maximize_button`), so changing it takes a restart.
    #[serde(default)]
    pub show_maximize_button: bool,
    #[serde(default = "shortcuts::default_shortcut_map")]
    pub keyboard_shortcuts: ShortcutMap,
    #[serde(default)]
    pub virtual_outputs: Vec<VirtualOutputConfig>,
    #[serde(default = "default_occlusion_culling")]
    pub occlusion_culling: bool,
    #[serde(default)]
    pub login: LoginConfig,
    #[serde(default)]
    pub lock: LockConfig,
    #[serde(default)]
    pub desk: DeskConfig,
    #[serde(default)]
    pub canvas: CanvasConfig,
    #[serde(default)]
    pub desktop: DesktopConfig,
    #[serde(default)]
    pub topbar: TopbarConfig,
    #[serde(default)]
    pub notifications: NotificationsConfig,
    #[serde(default)]
    pub search: SearchConfig,
    #[serde(default)]
    pub workspaces: WorkspacesConfig,
    #[serde(default)]
    pub tiling: TilingConfig,
    #[serde(default)]
    pub rendering: RenderingConfig,
    #[serde(default)]
    pub exec_once: Vec<ExecOnceConfig>,
    #[serde(default)]
    pub xdg_autostart: bool,
    /// Run Otto's polkit authentication agent (`otto-authorize
    /// --polkit-agent`) for the session — see `src/polkit_agent.rs`. Off only
    /// for someone who runs another agent of their own.
    #[serde(default = "default_polkit_agent")]
    pub polkit_agent: bool,
    #[serde(default)]
    pub systemd_notify: bool,
    #[serde(skip)]
    #[serde(default)]
    shortcut_bindings: Vec<ShortcutBinding>,
}

/// The live configuration.
///
/// `RwLock<Arc<Config>>` rather than a plain `Config` so a reader never holds
/// the lock while it works: [`Config::with`] clones the `Arc` and releases the
/// lock immediately, which keeps the render path free of any chance of blocking
/// behind a writer, and lets a closure passed to `with` read the config again
/// without deadlocking.
static CONFIG: OnceLock<RwLock<Arc<Config>>> = OnceLock::new();

/// Serialises read-modify-write updates so two concurrent [`Config::update`]
/// calls cannot lose one another's change. Held *around* the update rather than
/// inside the `RwLock`, so the caller's closure may read the config freely.
static CONFIG_WRITE: Mutex<()> = Mutex::new(());

fn config_cell() -> &'static RwLock<Arc<Config>> {
    CONFIG.get_or_init(|| RwLock::new(Arc::new(Config::init())))
}

impl Default for Config {
    fn default() -> Self {
        let mut config = Self {
            // 1.0, not the author's HiDPI 2.0: this is what a fresh install
            // with no /etc/otto/config.toml runs at, and a 2.0 default makes
            // the cursor and every panel twice the size it should be.
            screen_scale: 1.0,
            displays: DisplaysConfig::default(),
            cursor_theme: "Otto-MacTahoe".to_string(),
            icon_theme: None,
            cursor_size: 24,
            input: InputConfig::default(),
            dock: DockConfig::default(),
            appswitcher: AppSwitcherConfig::default(),
            window_shadow: WindowShadowConfig::default(),
            layer_shell: LayerShellConfig::default(),
            power_management: PowerManagementConfig::default(),
            accessibility: AccessibilityConfig::default(),
            audio: AudioConfig::default(),
            font_family: "Inter".to_string(),
            keyboard_repeat_delay: 300,
            keyboard_repeat_rate: 30,
            theme_scheme: ThemeScheme::Light,
            gtk_theme: None,
            background_image: "".to_string(),
            background_color: "#1a1a2e".to_string(),
            background_mode: otto_kit::wallpaper::Mode::default().token().to_string(),
            background_position_x: 0.5,
            background_position_y: 0.5,
            background_zoom: 1.0,
            background_outputs: BTreeMap::new(),
            locales: Vec::new(),
            use_10bit_color: false,
            accent_color: default_accent_color(),
            rounded_corners: default_rounded_corners(),
            frosting: default_frosting(),
            window_controls_side: default_window_controls_side(),
            show_maximize_button: false,
            keyboard_shortcuts: shortcuts::default_shortcut_map(),
            shortcut_bindings: Vec::new(),
            virtual_outputs: Vec::new(),
            occlusion_culling: true,
            login: LoginConfig::default(),
            lock: LockConfig::default(),
            desk: DeskConfig::default(),
            canvas: CanvasConfig::default(),
            desktop: DesktopConfig::default(),
            topbar: TopbarConfig::default(),
            notifications: NotificationsConfig::default(),
            search: SearchConfig::default(),
            workspaces: WorkspacesConfig::default(),
            tiling: TilingConfig::default(),
            rendering: RenderingConfig::default(),
            exec_once: Vec::new(),
            xdg_autostart: false,
            polkit_agent: true,
            systemd_notify: false,
        };
        config.rebuild_shortcut_bindings();
        config
    }
}
pub const WINIT_DISPLAY_ID: &str = "winit";

impl Config {
    /// Run `f` against the current configuration snapshot.
    ///
    /// The snapshot is immutable, so a value read here cannot change underneath
    /// `f`; a concurrent [`Config::update`] is seen by the *next* call.
    pub fn with<R>(f: impl FnOnce(&Config) -> R) -> R {
        let snapshot = Self::current();
        f(&snapshot)
    }

    /// The current configuration snapshot, kept alive for as long as the caller
    /// holds it.
    pub fn current() -> Arc<Config> {
        config_cell()
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Replace the live configuration with a mutated copy of the current one.
    ///
    /// Copy-on-write: readers holding an older snapshot keep seeing it, which is
    /// what makes changing configuration on the fly safe from the render path.
    pub fn update(f: impl FnOnce(&mut Config)) -> Arc<Config> {
        let _guard = CONFIG_WRITE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut next = (*Self::current()).clone();
        f(&mut next);
        next.rebuild_shortcut_bindings();
        Self::store(next)
    }

    /// Install `config` as the live configuration, returning the new snapshot.
    fn store(config: Config) -> Arc<Config> {
        let next = Arc::new(config);
        *config_cell()
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = next.clone();
        next
    }

    /// Re-read every configuration layer from disk and install the result.
    ///
    /// Returns the previous snapshot alongside the new one so the caller can
    /// work out which settings actually changed.
    /// A layer that fails to parse aborts the reload: a half-edited file must
    /// leave the running configuration alone rather than silently revert keys to
    /// the layer below.
    pub fn reload() -> Result<(Arc<Config>, Arc<Config>), String> {
        let _guard = CONFIG_WRITE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let (config, errors) = Self::load_layered_reporting(None);
        if let Some(error) = errors.into_iter().next() {
            return Err(error);
        }
        let previous = Self::current();
        let next = Self::store(config);
        Ok((previous, next))
    }

    /// Every layer merged as [`Config::reload`] would, but with the dotted key
    /// `without` left out of the writable file — what a `Reset` of it would
    /// leave in force — and nothing installed or written.
    ///
    /// A layer that fails to parse is an error, as it is for a reload.
    pub fn load_without(without: &str) -> Result<Config, String> {
        let (config, errors) = Self::load_layered_reporting(Some(without));
        match errors.into_iter().next() {
            Some(error) => Err(error),
            None => Ok(config),
        }
    }

    /// Install `next` as the live configuration, but only while the live one
    /// is still `expected`: a snapshot prepared earlier (and shown to the
    /// user) must not undo whatever changed since. Returns the previous
    /// snapshot and the new one, or `None` if the configuration moved on.
    pub fn install_if_current(
        expected: &Arc<Config>,
        next: Config,
    ) -> Option<(Arc<Config>, Arc<Config>)> {
        let _guard = CONFIG_WRITE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let previous = Self::current();
        if !Arc::ptr_eq(&previous, expected) {
            return None;
        }
        let mut next = next;
        next.rebuild_shortcut_bindings();
        let next = Self::store(next);
        Some((previous, next))
    }

    fn init() -> Self {
        let (config, errors) = Self::load_layered_reporting(None);
        for error in &errors {
            warn!("{error}");
        }

        // Environment variables for Wayland session
        std::env::set_var("XDG_SESSION_TYPE", "wayland");
        std::env::set_var("XDG_CURRENT_DESKTOP", "otto");

        tracing::info!("Config initialized: {:#?}", config.theme_scheme);
        config
    }

    /// Merge every configuration layer, lowest priority first, reporting the
    /// layers that could not be parsed instead of quietly dropping them.
    ///
    /// `without` is a dotted key read as absent from the writable file; see
    /// [`Config::load_without`].
    fn load_layered_reporting(without: Option<&str>) -> (Self, Vec<String>) {
        let mut errors: Vec<String> = Vec::new();
        let mut merged =
            toml::Value::try_from(Self::default()).expect("default config is always valid toml");

        // Reports on the layer before it is merged; it never edits the file.
        if let Some(user_config) = get_user_config_path() {
            report_materialized_dock_keys_in_file(&user_config);
        }

        let layers = config_layers();
        let found_any_config = !layers.is_empty();
        let writable = without.map(|_| writable_config_path());
        let system = get_system_config_path();
        let mut locks: Vec<String> = Vec::new();

        for layer in layers {
            let content = match std::fs::read_to_string(&layer) {
                Ok(content) => content,
                // The layer existed when it was listed; a read error now is
                // worth reporting rather than skipping in silence.
                Err(err) => {
                    errors.push(format!("Failed to read {}: {err}", layer.display()));
                    continue;
                }
            };
            match toml::from_str::<toml::Value>(&content) {
                Ok(mut value) => {
                    if let (Some(key), Some(writable)) = (without, writable.as_ref()) {
                        if &layer == writable {
                            remove_dotted(&mut value, key);
                        }
                    }
                    let is_system = system.as_ref() == Some(&layer);
                    if merge_layer(&mut merged, value, is_system, &mut locks) {
                        warn!(
                            layer = %layer.display(),
                            "`locked` is only read from {SYSTEM_CONFIG_FILE}; ignoring it here"
                        );
                    }
                    tracing::info!("Loaded config layer from {}", layer.display());
                }
                Err(err) => errors.push(format!("Failed to parse {}: {err}", layer.display())),
            }
        }

        if !found_any_config {
            warn!(
                "No configuration file found, using default config. \
                 Copy /etc/otto/config.example.toml to \
                 ~/.config/otto/config.toml (or /etc/otto/config.toml) to \
                 customise the dock, displays and input."
            );
        }

        report_where_settings_are_written();

        let mut config: Config = merged.try_into().unwrap_or_else(|err| {
            errors.push(format!("Invalid config overrides: {err}"));
            Self::default()
        });

        errors.extend(config.wallpaper_problems());
        config.read_legacy_lid_lock();
        config.rebuild_shortcut_bindings();
        (config, errors)
    }

    /// `power_management.on_lid_close = "lock"`, which Otto no longer offers,
    /// read as what it always amounted to: `"auto"`, with
    /// `lock.on_suspend` on — every suspend locks first, the lid's included.
    fn read_legacy_lid_lock(&mut self) {
        if self.power_management.on_lid_close == LidCloseAction::Lock {
            warn!(
                "power_management.on_lid_close = \"lock\" is deprecated: it is read as \
                 \"auto\" with lock.on_suspend = true, which is what it did"
            );
            self.power_management.on_lid_close = LidCloseAction::Auto;
            self.lock.on_suspend = true;
        }
    }

    fn rebuild_shortcut_bindings(&mut self) {
        self.shortcut_bindings = build_bindings(&self.keyboard_shortcuts);
    }

    pub fn shortcut_bindings(&self) -> &[ShortcutBinding] {
        &self.shortcut_bindings
    }

    pub fn resolve_display_profile(
        &self,
        name: &str,
        descriptor: &DisplayDescriptor<'_>,
    ) -> Option<DisplayProfile> {
        self.displays.resolve(name, descriptor)
    }
}

/// Take the dotted key `path` out of a TOML document, if it is there.
fn remove_dotted(doc: &mut toml::Value, path: &str) {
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

/// The top-level key of the system configuration that lists locked settings.
///
/// `locked = ["dock.size", "lock.auto_lock_timeout"]` in
/// [`SYSTEM_CONFIG_FILE`] makes those dotted keys the system's: the same key in
/// any layer above it is dropped while merging. Anywhere else it is ignored,
/// since a lock the user could write would lock nothing.
pub const LOCKED_KEY: &str = "locked";

/// Take [`LOCKED_KEY`] out of a parsed layer. Returns whether the layer had
/// one, and the dotted keys it lists (entries that are not strings are
/// skipped).
fn take_locks(layer: &mut toml::Value) -> (bool, Vec<String>) {
    let Some(entry) = layer
        .as_table_mut()
        .and_then(|table| table.remove(LOCKED_KEY))
    else {
        return (false, Vec::new());
    };
    let keys = match entry {
        toml::Value::Array(items) => items
            .into_iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    };
    (true, keys)
}

/// The keys `doc` locks, when `doc` is the system configuration.
pub fn locks_in(doc: &toml::Value) -> Vec<String> {
    let mut doc = doc.clone();
    take_locks(&mut doc).1
}

/// Merge one parsed layer into `merged`, applying system locks.
///
/// The system layer (`is_system`) sets `locks`; every other layer has the
/// locked keys taken out before it is merged, so the system value stands.
/// Returns true when a layer other than the system one carried `locked`,
/// which is then ignored.
fn merge_layer(
    merged: &mut toml::Value,
    mut layer: toml::Value,
    is_system: bool,
    locks: &mut Vec<String>,
) -> bool {
    let (had_locks, keys) = take_locks(&mut layer);
    if is_system {
        *locks = keys;
        merge_value(merged, layer);
        return false;
    }
    for key in locks.iter() {
        remove_dotted(&mut layer, key);
    }
    merge_value(merged, layer);
    had_locks
}

fn merge_value(base: &mut toml::Value, overrides: toml::Value) {
    match (base, overrides) {
        (toml::Value::Table(base_map), toml::Value::Table(override_map)) => {
            for (key, override_value) in override_map {
                match base_map.entry(key) {
                    Entry::Occupied(mut entry) => merge_value(entry.get_mut(), override_value),
                    Entry::Vacant(entry) => {
                        entry.insert(override_value);
                    }
                }
            }
        }
        (base_value, override_value) => {
            *base_value = override_value;
        }
    }
}

/// The local override file, resolved against the compositor's working
/// directory: the dev loop's `cargo run` from a checkout picks up the
/// checkout's file.
const LOCAL_CONFIG_FILE: &str = "otto_config.toml";

/// Resolve a working-directory-relative config file to an absolute path, so
/// that a layer is named the same way wherever it is reported — "the file that
/// overrides your setting" is only useful with a directory attached.
fn in_working_directory(name: &str) -> PathBuf {
    match std::env::current_dir() {
        Ok(dir) => dir.join(name),
        Err(_) => PathBuf::from(name),
    }
}

/// The system-wide configuration: the lowest layer, written only by an
/// administrator (through `otto-system-config`), and the only one that can
/// lock a setting.
pub const SYSTEM_CONFIG_FILE: &str = "/etc/otto/config.toml";

fn get_system_config_path() -> Option<PathBuf> {
    let path = PathBuf::from(SYSTEM_CONFIG_FILE);
    if path.exists() {
        Some(path)
    } else {
        None
    }
}

/// The system configuration as TOML, if there is one that parses.
///
/// Reads the file, so call it off the compositor thread or rarely.
pub fn system_document() -> Option<toml::Value> {
    let raw = std::fs::read_to_string(SYSTEM_CONFIG_FILE).ok()?;
    match toml::from_str(&raw) {
        Ok(doc) => Some(doc),
        Err(err) => {
            warn!(%err, "cannot parse {SYSTEM_CONFIG_FILE}");
            None
        }
    }
}

/// The dotted keys the system configuration locks.
pub fn system_locks() -> Vec<String> {
    system_document()
        .map(|doc| locks_in(&doc))
        .unwrap_or_default()
}

/// An override for the user's configuration directory, set by the headless
/// backend so a test session cannot read or write the real one.
static ISOLATED_CONFIG_ROOT: std::sync::RwLock<Option<PathBuf>> = std::sync::RwLock::new(None);

/// Point the *user* configuration layer — the only layer Otto ever writes —
/// at `root` instead of `$XDG_CONFIG_HOME`.
///
/// The headless backend calls this with a fresh temporary directory, so a
/// setting a test persists (`gaps … current`, a workspace rename, anything
/// through [`writable_config_path`]) lands there and the developer's own
/// `~/.config/otto/config.toml` is left untouched — read as well as written.
/// The read-only layers below it (`/etc/otto`, the working directory's
/// `otto_config.toml`) still apply, so a headless session is configured the
/// same way it is today.
#[cfg(feature = "headless")]
pub fn use_isolated_config_root(root: PathBuf) {
    if let Ok(mut guard) = ISOLATED_CONFIG_ROOT.write() {
        *guard = Some(root);
    }
}

fn isolated_config_file() -> Option<PathBuf> {
    ISOLATED_CONFIG_ROOT
        .read()
        .ok()?
        .as_ref()
        .map(|root| root.join("otto").join("config.toml"))
}

/// Where the user's own configuration lives, whether or not it is there yet.
fn user_config_file() -> Option<PathBuf> {
    if let Some(path) = isolated_config_file() {
        return Some(path);
    }
    otto_kit::xdg::otto_config_file("config.toml")
}

fn get_user_config_path() -> Option<PathBuf> {
    user_config_file().filter(|path| path.exists())
}

/// The configuration files that are on disk, lowest priority first — the
/// layers [`Config::load_layered_reporting`] merges, in the order it merges
/// them:
///
/// 1. `/etc/otto/config.toml` — system-wide
/// 2. `$XDG_CONFIG_HOME/otto/config.toml` — the user's own
/// 3. `./otto_config.toml` — local override, relative to the *working
///    directory*, so a session started from `$HOME` reads `~/otto_config.toml`
/// 4. `otto_config.<backend>.toml` — backend override, only with `OTTO_BACKEND`
///
/// The last entry wins every key it sets, so it is the only file a write can
/// land in and be seen: [`writable_config_path`] takes the top of this stack.
/// Loading and writing share this list on purpose — a write target that is not
/// the top layer is a setting that applies live and then silently reverts on
/// the next reload.
fn config_layers() -> Vec<PathBuf> {
    let mut layers = Vec::new();

    if let Some(system) = get_system_config_path() {
        layers.push(system);
    }
    if let Some(user) = get_user_config_path() {
        layers.push(user);
    }

    let local = in_working_directory(LOCAL_CONFIG_FILE);
    if local.is_file() {
        layers.push(local);
    }

    if let Ok(backend) = std::env::var("OTTO_BACKEND") {
        if let Some(override_path) = backend_override_candidates(&backend)
            .iter()
            .map(|candidate| in_working_directory(candidate))
            .find(|path| path.is_file())
        {
            layers.push(override_path);
        }
    }

    layers
}

/// The configuration files on disk, lowest priority first, as
/// [`config_layers`] lists them. Reads the file system.
pub(crate) fn config_layer_paths() -> Vec<PathBuf> {
    config_layers()
}

/// Whether any configuration layer sets the dotted key `path`.
///
/// Reads every layer from disk, so call it off the compositor thread.
pub fn set_in_any_layer(path: &str) -> bool {
    config_layers().iter().any(|layer| {
        file::load_document(layer).is_ok_and(|doc| file::get_key(&doc, path).is_some())
    })
}

/// The file a setting is persisted to: the highest-priority layer that is
/// actually loaded, so what is written is what takes effect.
///
/// The system config is never written — it belongs to the package, not to the
/// user, and a session usually cannot write it anyway; a user config that does
/// not exist yet is created rather than dropping a stray `otto_config.toml`
/// into whatever directory the session happens to have started from.
pub fn writable_config_path() -> PathBuf {
    // An isolated session writes to its own file and nowhere else — never to
    // the working directory's `otto_config.toml`, which in a test run is the
    // checkout's own.
    if let Some(path) = isolated_config_file() {
        return path;
    }
    config_layers()
        .into_iter()
        .rev()
        .find(|path| Some(path.as_path()) != get_system_config_path().as_deref())
        .or_else(user_config_file)
        .unwrap_or_else(|| in_working_directory(LOCAL_CONFIG_FILE))
}

/// The local override candidates for `backend`, most specific first.
fn backend_override_candidates(backend: &str) -> Vec<String> {
    match backend {
        "winit" => vec!["otto_config.winit.toml".into()],
        "tty-udev" => vec![
            "otto_config.tty-udev.toml".into(),
            "otto_config.udev.toml".into(),
        ],
        "x11" => vec![
            "otto_config.x11.toml".into(),
            "otto_config.udev.toml".into(),
        ],
        other => vec![format!("otto_config.{other}.toml")],
    }
}

/// Say which file a changed setting will be written to, when that is not the
/// user's own config.
///
/// A setting is persisted into the top configuration layer, because that is the
/// only file whose keys are the effective ones. When a local `otto_config.toml`
/// sits above the user config — a checkout the session was started from, or a
/// leftover in the home directory — that file quietly becomes the one the
/// settings app edits, and `~/.config/otto` stops having any effect. Neither is
/// wrong, but it is worth being able to read off the log rather than work out
/// from a setting that will not stick.
fn report_where_settings_are_written() {
    let writable = writable_config_path();
    let Some(user_config) = get_user_config_path() else {
        return;
    };
    if writable == user_config {
        return;
    }

    warn!(
        "Settings are written to {}: it overrides {}, which is only read. \
         Remove it, or the keys it repeats, to configure Otto from {}.",
        writable.display(),
        user_config.display(),
        user_config.display()
    );
}

/// Persist the dock's bookmark list.
///
/// Bookmarks are the one piece of `[dock]` the dock still writes itself: they
/// are a list the user builds by dragging and by context menu, not a scalar
/// setting, so they have no schema identifier. Every scalar dock setting is
/// written by [`crate::settings::set`], one key at a time.
///
/// Only `dock.bookmarks` is touched; every other key, section and comment in
/// the file is left alone.
pub fn save_dock_bookmarks(bookmarks: &[DockBookmark]) {
    let path = writable_config_path();
    let mut doc = match file::load_document(&path) {
        Ok(doc) => doc,
        Err(err) => {
            warn!("Not saving dock bookmarks: {err}");
            return;
        }
    };

    let serialized = toml::Value::try_from(SerializedBookmarks(bookmarks))
        .ok()
        .and_then(|value| file::to_edit_value(&value));
    let Some(value) = serialized else {
        warn!("Failed to serialize dock bookmarks");
        return;
    };

    if let Err(err) = file::set_key(&mut doc, "dock.bookmarks", value) {
        warn!("Failed to save dock bookmarks: {err}");
        return;
    }
    if let Err(err) = file::store_document(&path, &doc) {
        warn!("Failed to save dock bookmarks: {err}");
    }
}

/// Newtype so the bookmark list can be serialized on its own with the same
/// compact representation `DockConfig` uses.
struct SerializedBookmarks<'a>(&'a [DockBookmark]);

impl Serialize for SerializedBookmarks<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_dock_bookmarks(self.0, serializer)
    }
}

/// Write `value` to the dotted key `path` in the writable config file, touching
/// nothing else. This is the one way a setting is persisted.
pub fn persist_key(path: &str, value: &toml::Value) -> Result<(), String> {
    let file_path = writable_config_path();
    let mut doc = file::load_document(&file_path)?;
    let value = file::to_edit_value(value).ok_or_else(|| format!("cannot store `{path}`"))?;
    file::set_key(&mut doc, path, value)?;
    file::store_document(&file_path, &doc)
}

/// Add or replace one `[[virtual_outputs]]` entry in the writable config file,
/// matched by name. Everything else in the array — and in the file — is left
/// alone, the same promise [`persist_key`] makes for scalars.
///
/// Virtual outputs are a list, not a dotted key, so they cannot go through the
/// settings schema: there is no fixed identifier for "the third virtual
/// output". They get their own writer instead of bending the schema around a
/// collection.
pub fn persist_virtual_output(config: &VirtualOutputConfig) -> Result<(), String> {
    let file_path = writable_config_path();
    let mut doc = file::load_document(&file_path)?;
    file::upsert_virtual_output(&mut doc, config)?;
    file::store_document(&file_path, &doc)
}

/// Drop the `[[virtual_outputs]]` entry called `name`. Removing one that is
/// not there succeeds and changes nothing.
pub fn forget_virtual_output(name: &str) -> Result<(), String> {
    let file_path = writable_config_path();
    let mut doc = file::load_document(&file_path)?;
    if !file::remove_virtual_output(&mut doc, name) {
        return Ok(());
    }
    file::store_document(&file_path, &doc)
}

/// Remove the dotted key `path` from the writable config file, so its value
/// falls back to the lower configuration layers. Removing a key that is not
/// there succeeds and changes nothing.
pub fn forget_key(path: &str) -> Result<(), String> {
    let file_path = writable_config_path();
    let mut doc = file::load_document(&file_path)?;
    if !file::remove_key(&mut doc, path) {
        return Ok(());
    }
    file::store_document(&file_path, &doc)
}

/// The value the writable config file stores for the dotted key `path`, if any.
///
/// This is the *persisted* value, which is not the same as the effective one: a
/// live interaction such as a dock resize changes the running configuration
/// long before the drag settles and the key is written.
pub fn stored_key(path: &str) -> Option<toml::Value> {
    let file_path = writable_config_path();
    let doc = file::load_document(&file_path).ok()?;
    file::to_toml_value(file::get_key(&doc, path)?)
}

/// The `[dock]` table exactly as the affected builds serialized it: those wrote
/// every field of the `DockConfig` of the day and nothing else, because they
/// replaced the whole table rather than editing the keys they owned.
///
/// A table missing one of these — or carrying anything beyond them, `position`
/// included, which those builds did not know about — was written by a human or
/// by a current build, and is none of this migration's business.
const MATERIALIZED_DOCK_TABLE_KEYS: [&str; 9] = [
    "size",
    "genie_scale",
    "genie_span",
    "colorize_icons",
    "colorize_color",
    "colorize_intensity",
    "autohide",
    "magnification",
    "bookmarks",
];

/// The keys of that table that were never the dock's to write: a copy of one of
/// these carries no intent of its own, it just shadows the same key in every
/// lower-priority layer.
const MATERIALIZED_DOCK_KEYS: [&str; 6] = [
    "size",
    "genie_scale",
    "genie_span",
    "colorize_icons",
    "colorize_color",
    "colorize_intensity",
];

/// Point out the leftovers of the builds that rewrote the whole `[dock]` table:
/// those left a copy of every inherited value in the user config, where it
/// shadows `/etc/otto/config.toml` for good, so editing the system config looks
/// like it does nothing.
///
/// This *reports* and never edits, which is a deliberate reversal — an earlier
/// version of this migration deleted the keys and rewrote the file. Two reasons
/// it cannot:
///
/// 1. No fingerprint can prove a human did not write the table. The shape below
///    is exactly what `otto_config.example.toml` invites people to copy, and a
///    hand-written `colorize_intensity = 1.0` is indistinguishable from a
///    materialized one because it *is* the default. Deleting it un-shadows a
///    lower layer and turns icon tinting off with nothing in the file left to
///    explain why — silent, unattributable data loss.
/// 2. Rewriting the file went through `toml::to_string_pretty`, which drops
///    every comment and reorders the keys of a hand-maintained config. Even a
///    correct prune is not worth that, and the rest of the config writer stopped
///    making that trade long ago (see [`file`]).
///
/// A leftover that stays put is at worst a shadowed key the user can see, in a
/// file they own, named by the warning below. A key deleted by mistake is gone.
fn report_materialized_dock_keys_in_file(path: &std::path::Path) {
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };
    let Ok(doc) = toml::from_str::<toml::Value>(&content) else {
        return; // a parse error is reported when the file is loaded
    };

    let shadowing = materialized_dock_keys(&doc);
    if shadowing.is_empty() {
        return;
    }

    warn!(
        "[dock] {} in {} hold the built-in defaults and look like copies an \
         older Otto build left behind. They shadow the same keys in every \
         lower-priority config file. If you did not set them on purpose, \
         delete those lines.",
        shadowing.join(", "),
        path.display()
    );
}

/// The `[dock]` keys of `doc` that an older build materialized, if the table as
/// a whole still looks like one of those builds wrote it.
///
/// Only an intact machine-written table qualifies: every key of
/// [`MATERIALIZED_DOCK_TABLE_KEYS`] present and no key outside it. Within such a
/// table the reported keys are the ones holding a value that carries no intent —
/// the built-in default, or the zero those builds wrote when the key was absent,
/// which no documented setting uses.
fn materialized_dock_keys(doc: &toml::Value) -> Vec<&'static str> {
    let Some(dock) = doc.get("dock").and_then(toml::Value::as_table) else {
        return Vec::new();
    };
    let intact = dock.len() == MATERIALIZED_DOCK_TABLE_KEYS.len()
        && MATERIALIZED_DOCK_TABLE_KEYS
            .iter()
            .all(|key| dock.contains_key(*key));
    if !intact {
        return Vec::new();
    }

    let defaults =
        toml::Value::try_from(DockConfig::default()).expect("dock defaults are always valid toml");

    MATERIALIZED_DOCK_KEYS
        .into_iter()
        .filter(|key| {
            let Some(value) = dock.get(*key) else {
                return false;
            };
            let is_default = defaults
                .get(key)
                .is_some_and(|default| same_toml_scalar(value, default));
            is_default || is_zeroed(value)
        })
        .collect()
}

/// Whether `value` is what the old derived `DockConfig::default()` produced for a
/// missing key: a zero size or intensity and an empty color, none of which are a
/// usable setting.
fn is_zeroed(value: &toml::Value) -> bool {
    match value {
        toml::Value::String(text) => text.is_empty(),
        toml::Value::Boolean(flag) => !flag,
        other => as_number(other) == Some(0.0),
    }
}

/// TOML equality that treats `size = 1` and `size = 1.0` as the same value.
fn same_toml_scalar(a: &toml::Value, b: &toml::Value) -> bool {
    match (as_number(a), as_number(b)) {
        (Some(a), Some(b)) => a == b,
        _ => a == b,
    }
}

fn as_number(value: &toml::Value) -> Option<f64> {
    value
        .as_float()
        .or_else(|| value.as_integer().map(|i| i as f64))
}

/// Which screen edge the dock is docked to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DockPosition {
    /// Horizontal dock along the bottom edge (the default).
    #[default]
    Bottom,
    /// Vertical dock along the left edge.
    #[serde(alias = "left-side")]
    Left,
    /// Vertical dock along the right edge.
    #[serde(alias = "right-side")]
    Right,
}

impl DockPosition {
    /// Whether the dock runs along a screen side, i.e. stacks its icons
    /// vertically. Most of the layout code only needs this distinction.
    pub fn is_vertical(self) -> bool {
        matches!(self, DockPosition::Left | DockPosition::Right)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockConfig {
    #[serde(default = "default_dock_size")]
    pub size: f64,
    /// Screen edge the dock lives on: `"bottom"` (default), `"left"` or `"right"`.
    #[serde(default)]
    pub position: DockPosition,
    /// How much the icon under the pointer grows on hover.
    #[serde(default = "default_genie_scale")]
    pub genie_scale: f64,
    /// How sharply that magnification falls off with distance from the pointer:
    /// it is the `k` of `e^(-k·x²)`, so a *larger* value keeps the bump tighter
    /// around the pointer and a smaller one spreads it over more neighbours.
    #[serde(default = "default_genie_span")]
    pub genie_span: f64,
    #[serde(default)]
    pub colorize_icons: bool,
    #[serde(default = "default_dock_colorize_color")]
    pub colorize_color: String,
    #[serde(default = "default_dock_colorize_intensity")]
    pub colorize_intensity: f64,
    #[serde(default)]
    pub autohide: bool,
    #[serde(default = "default_magnification")]
    pub magnification: bool,
    #[serde(
        default,
        serialize_with = "serialize_dock_bookmarks",
        deserialize_with = "deserialize_dock_bookmarks"
    )]
    pub bookmarks: Vec<DockBookmark>,
    /// The dock's *places*: the second strip, past the divider, for the things
    /// that are locations rather than applications. The Trash is the one that
    /// ships; folders will join it. Written the same way bookmarks are — a
    /// desktop id, or a table with a label — because a place is still a
    /// desktop entry, it just is not an app.
    #[serde(
        default = "default_dock_places",
        serialize_with = "serialize_dock_bookmarks",
        deserialize_with = "deserialize_dock_bookmarks"
    )]
    pub places: Vec<DockBookmark>,
    /// Which place is the wastebasket: the desktop id of the entry whose icon
    /// follows the can. Everything about that place — what a click opens, and
    /// what its menu offers — is that desktop entry's own `Exec` and
    /// `Actions=`, so pointing this at another file manager's entry is how a
    /// desktop that prefers one uses it.
    #[serde(default = "default_trash_desktop_id")]
    pub trash_desktop_id: String,
    /// Which directory decides whether the Trash icon shows a full bin. The
    /// freedesktop location by default, which is where Otto itself puts what
    /// it throws away; change it alongside `trash_desktop_id` for a file
    /// manager that keeps its trash somewhere else. `~`, `$HOME` and
    /// `$XDG_DATA_HOME` are expanded.
    #[serde(default = "default_trash_path")]
    pub trash_path: String,
}

/// Otto's own Trash entry. Named rather than left empty so the setting reads
/// as something to point elsewhere rather than something to fill in.
fn default_trash_desktop_id() -> String {
    "otto-trash.desktop".to_string()
}

/// The freedesktop trash. Written with the variable in it, so the default says
/// where it actually looks rather than hardcoding one user's home.
fn default_trash_path() -> String {
    "$XDG_DATA_HOME/Trash/files".to_string()
}

/// The Trash, and nothing else. A place the user removed stays removed — the
/// default only seeds a config that has never said anything about places.
fn default_dock_places() -> Vec<DockBookmark> {
    vec![DockBookmark {
        desktop_id: "otto-trash.desktop".to_string(),
        label: None,
        exec_args: Vec::new(),
    }]
}

/// Must stay in sync with the `#[serde(default = ...)]` functions above:
/// `Config::init` seeds the merge from `Config::default()` serialized to TOML,
/// so a derived (all-zero) `Default` would shadow those functions and silently
/// give a `size` of 0 (clamped to 0.5) whenever the key is absent.
impl Default for DockConfig {
    fn default() -> Self {
        Self {
            size: default_dock_size(),
            position: DockPosition::default(),
            genie_scale: default_genie_scale(),
            genie_span: default_genie_span(),
            colorize_icons: false,
            colorize_color: default_dock_colorize_color(),
            colorize_intensity: default_dock_colorize_intensity(),
            autohide: false,
            magnification: default_magnification(),
            bookmarks: Vec::new(),
            places: default_dock_places(),
            trash_desktop_id: default_trash_desktop_id(),
            trash_path: default_trash_path(),
        }
    }
}

/// App switcher (cmd-tab panel) configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSwitcherConfig {
    /// Show the switcher on the output the pointer is on (default: true).
    /// When false it always appears on the primary output.
    #[serde(default = "default_appswitcher_follow_cursor")]
    pub follow_cursor: bool,
    /// Whether the switcher joins in the dock's icon tint (default: true).
    ///
    /// Only whether it participates — the colour and strength stay in
    /// `[dock] colorize_color` / `colorize_intensity`, because one desktop has
    /// one icon tint and a second colour here would only let the two drift
    /// apart. With `[dock] colorize_icons = false` there is no tint anywhere,
    /// so this setting has nothing to opt out of.
    #[serde(default = "default_appswitcher_colorize_icons")]
    pub colorize_icons: bool,
}

impl Default for AppSwitcherConfig {
    fn default() -> Self {
        Self {
            follow_cursor: default_appswitcher_follow_cursor(),
            colorize_icons: default_appswitcher_colorize_icons(),
        }
    }
}

fn default_appswitcher_follow_cursor() -> bool {
    true
}

fn default_appswitcher_colorize_icons() -> bool {
    true
}

/// The drop shadow Otto draws around every window.
///
/// The shadow is two soft passes under the window: an ambient one centred on
/// it, which keeps the top edge and corners in shadow, and a drop one pushed
/// down to read as a light from above. Distances are in points and scale with
/// the output; a blur is the Gaussian sigma, so the shadow fades out about
/// three times that far from the window edge.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowShadowConfig {
    /// Softness of the drop shadow, as a Gaussian sigma in points.
    pub blur: f32,
    /// How far below the window the drop shadow falls, in points.
    pub offset_y: f32,
    /// Darkness of the drop shadow under the focused window, 0.0 to 1.0.
    pub opacity: f32,
    /// Darkness of the drop shadow under the other windows, 0.0 to 1.0.
    pub inactive_opacity: f32,
    /// Softness of the ambient shadow, as a Gaussian sigma in points.
    pub ambient_blur: f32,
    /// Darkness of the ambient shadow around the focused window, 0.0 to 1.0.
    pub ambient_opacity: f32,
    /// Darkness of the ambient shadow around the other windows, 0.0 to 1.0.
    pub inactive_ambient_opacity: f32,
    /// Draw a crisp one-point outline just outside each window, so its edge
    /// stays readable where the shadow does not show.
    pub outline: bool,
    /// Darkness of the outline around the focused window, 0.0 to 1.0.
    pub outline_opacity: f32,
    /// Darkness of the outline around the other windows, 0.0 to 1.0.
    pub inactive_outline_opacity: f32,
}

impl Default for WindowShadowConfig {
    fn default() -> Self {
        Self {
            blur: 30.0,
            offset_y: 22.0,
            opacity: 0.5,
            inactive_opacity: 0.12,
            ambient_blur: 14.0,
            ambient_opacity: 0.18,
            inactive_ambient_opacity: 0.07,
            outline: true,
            outline_opacity: 0.1,
            inactive_outline_opacity: 0.05,
        }
    }
}

/// Settings that only apply when Otto runs as a greeter host (`otto --login`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LoginConfig {
    /// The greeter client to launch. It is the only client Otto starts in
    /// login mode, and its first toplevel is forced fullscreen on the primary
    /// output.
    pub greeter_command: String,
    /// Arguments passed to `greeter_command`.
    pub greeter_args: Vec<String>,
}

impl Default for LoginConfig {
    fn default() -> Self {
        Self {
            greeter_command: DEFAULT_GREETER.to_string(),
            greeter_args: Vec::new(),
        }
    }
}

/// Workspace settings: one record per workspace, and how long the scroll
/// between two workspaces takes.
#[derive(Debug, Clone, Serialize)]
pub struct WorkspacesConfig {
    /// What the user set on each workspace, keyed by
    /// `"<output name>:<position>"` — see [`workspace_name_key`]. Workspaces
    /// are per output, and positions shift when one is removed, so this is a
    /// best-effort restore, not an identity.
    ///
    /// Written as `[workspaces.entries."eDP-1:0"]`. A workspace with nothing
    /// set is simply absent.
    pub entries: BTreeMap<String, WorkspaceEntry>,
    /// Duration in seconds of the spring that scrolls from one workspace to the
    /// next — the animation a shortcut, an app switcher commit or the workspace
    /// selector plays. A swipe keeps its own, shorter spring, since it starts
    /// from wherever the fingers left the workspaces.
    #[serde(default = "default_workspace_switch_duration")]
    pub switch_duration: f32,
    /// Bounce of that same spring: `0.0` settles without overshoot, higher
    /// values overshoot the target and spring back. Clamped to `0.0..1.0`.
    #[serde(default = "default_workspace_switch_bounce")]
    pub switch_bounce: f32,
}

fn default_workspace_switch_duration() -> f32 {
    0.6
}

fn default_workspace_switch_bounce() -> f32 {
    0.1
}

impl Default for WorkspacesConfig {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
            switch_duration: default_workspace_switch_duration(),
            switch_bounce: default_workspace_switch_bounce(),
        }
    }
}

/// Everything the user has set on one workspace: the name typed in the
/// selector, whether it tiles, and its gap override.
///
/// One record rather than a table per field, so a workspace reads as a
/// workspace in the file and a new per-workspace setting is a field here
/// instead of another parallel map.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkspaceEntry {
    /// The name the user typed in the workspace selector. Absent means the
    /// workspace shows its default `Workspace N`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Whether the workspace tiles. Restored on login — the mode, not the
    /// tree — so a workspace the user tiles stays tiled across a restart.
    #[serde(skip_serializing_if = "is_false")]
    pub tiling: bool,
    /// Gap override, in logical pixels. Absent means the `[tiling]` default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inner_gap: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outer_gap: Option<i32>,
    /// The workspace's own wallpaper settings, over its output's:
    /// `[workspaces.entries."eDP-1:0".background]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<WallpaperOverride>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl WorkspaceEntry {
    /// Nothing set: the record can be dropped rather than written as an
    /// empty table.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// One workspace's gap override, as `[workspaces.gaps]` held it before the
/// per-workspace record existed. Read only, and folded into
/// [`WorkspaceEntry`] on the way in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct WorkspaceGapsConfig {
    pub inner: i32,
    pub outer: i32,
}

/// `[workspaces]` as it may be written in a file: either the record per
/// workspace, or the two parallel `names` / `gaps` maps that came before it.
///
/// Deserialising through this rather than into [`WorkspacesConfig`] directly
/// is what makes the legacy keys readable without keeping them anywhere else
/// in the compositor: by the time anything holds a `WorkspacesConfig` there
/// is one shape, and writing emits only that.
#[derive(Deserialize)]
#[serde(default)]
struct WorkspacesConfigFile {
    names: BTreeMap<String, String>,
    gaps: BTreeMap<String, WorkspaceGapsConfig>,
    entries: BTreeMap<String, WorkspaceEntry>,
    switch_duration: f32,
    switch_bounce: f32,
}

impl Default for WorkspacesConfigFile {
    fn default() -> Self {
        Self {
            names: BTreeMap::new(),
            gaps: BTreeMap::new(),
            entries: BTreeMap::new(),
            switch_duration: default_workspace_switch_duration(),
            switch_bounce: default_workspace_switch_bounce(),
        }
    }
}

impl<'de> Deserialize<'de> for WorkspacesConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let file = WorkspacesConfigFile::deserialize(deserializer)?;
        let mut entries = file.entries;

        // The legacy maps fill in only what the record does not already say:
        // a file that carries both was written by a newer Otto and edited by
        // an older one, and the record is the one that is current.
        for (key, name) in file.names {
            entries.entry(key).or_default().name.get_or_insert(name);
        }
        for (key, gaps) in file.gaps {
            let entry = entries.entry(key).or_default();
            entry.inner_gap.get_or_insert(gaps.inner);
            entry.outer_gap.get_or_insert(gaps.outer);
        }
        entries.retain(|_, entry| !entry.is_empty());

        Ok(WorkspacesConfig {
            entries,
            switch_duration: file.switch_duration,
            switch_bounce: file.switch_bounce,
        })
    }
}

impl WorkspacesConfig {
    /// The spring the workspace scroll animates with, with the configured
    /// values pulled into the range the spring solver accepts.
    pub fn switch_spring(&self) -> layers::prelude::Spring {
        layers::prelude::Spring::with_duration_and_bounce(
            self.switch_duration.clamp(0.0, 10.0),
            self.switch_bounce.clamp(0.0, 1.0),
        )
    }
}

/// Rendering settings of the tty (udev) backend.
///
/// Read once at startup; the windowed backends always render with GL.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RenderingConfig {
    /// The GPU api the compositor draws with. `--renderer` on the command
    /// line overrides it.
    pub renderer: RendererKind,
}

/// A GPU api the tty backend can draw with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RendererKind {
    /// Skia on OpenGL ES through EGL.
    Gl,
    /// Skia on Vulkan. Needs a build with the `vulkan` feature.
    Vulkan,
}

/// Vulkan in a build that includes it, OpenGL otherwise. A GPU Vulkan cannot
/// start on still falls back to OpenGL at startup.
impl Default for RendererKind {
    fn default() -> Self {
        if cfg!(feature = "vulkan") {
            Self::Vulkan
        } else {
            Self::Gl
        }
    }
}

impl RendererKind {
    /// Parses the name `--renderer` and the config use: `gl` or `vulkan`.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "gl" => Some(Self::Gl),
            "vulkan" => Some(Self::Vulkan),
            _ => None,
        }
    }
}

/// Tiling settings: the gaps a tiled workspace leaves around and between its
/// cells, how a layout change animates, and how much one resize step moves.
///
/// Follows the `[workspaces]` convention: a duration in seconds and a bounce,
/// both clamped, and a duration of `0` means no animation at all — the tree
/// lands in one frame. Nothing else is needed to turn tiling animations off.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TilingConfig {
    /// Logical pixels between two neighbouring tiles.
    #[serde(default = "default_tiling_inner_gap")]
    pub inner_gap: i32,
    /// Logical pixels between the tiles and the edge of the usable area.
    #[serde(default = "default_tiling_outer_gap")]
    pub outer_gap: i32,
    /// A workspace with a single tile drops the gaps entirely, so one window
    /// does not look inset for no reason.
    #[serde(default = "default_tiling_smart_gaps")]
    pub smart_gaps: bool,
    /// Duration in seconds of the spring a layout change animates on: an
    /// insertion, a removal, a move, an equalise, a re-fit, entering or
    /// leaving tiling mode. `0` snaps.
    #[serde(default = "default_tiling_layout_duration")]
    pub layout_duration: f32,
    /// Bounce of that same spring: `0.0` settles without overshoot. Clamped
    /// to `0.0..1.0`.
    #[serde(default = "default_tiling_layout_bounce")]
    pub layout_bounce: f32,
    /// Duration in seconds of the spring that plays when a workspace enters
    /// or leaves tiling mode and every window flies to its cell. Its own
    /// value because it is a bigger, rarer motion than a single insertion:
    /// the whole workspace rearranges at once. `0` snaps.
    #[serde(default = "default_tiling_mode_duration")]
    pub mode_duration: f32,
    /// Bounce of that spring. Clamped to `0.0..1.0`.
    #[serde(default = "default_tiling_mode_bounce")]
    pub mode_bounce: f32,
    /// How much of a container's extent one keyboard resize step moves, as a
    /// fraction. Clamped to `0.01..0.5`.
    #[serde(default = "default_tiling_resize_step")]
    pub resize_step: f32,
    /// How much chrome a tile keeps: `"normal"` — the same titlebar it wears
    /// while it floats — `"minimal"`, a bar one text line high with the title
    /// and a close control, or `"none"`, where the focused tile is marked
    /// with a hairline border instead. A floating window in a tiling
    /// workspace keeps its full decoration under all three.
    #[serde(default = "default_tiling_decoration")]
    pub decoration: String,
}

fn default_tiling_inner_gap() -> i32 {
    8
}

fn default_tiling_outer_gap() -> i32 {
    8
}

fn default_tiling_smart_gaps() -> bool {
    true
}

fn default_tiling_layout_duration() -> f32 {
    0.3
}

fn default_tiling_layout_bounce() -> f32 {
    0.0
}

fn default_tiling_mode_duration() -> f32 {
    0.4
}

fn default_tiling_mode_bounce() -> f32 {
    0.1
}

fn default_tiling_resize_step() -> f32 {
    0.05
}

fn default_tiling_decoration() -> String {
    otto_kit::tile_decoration::TileDecoration::default()
        .as_str()
        .to_string()
}

impl Default for TilingConfig {
    fn default() -> Self {
        Self {
            inner_gap: default_tiling_inner_gap(),
            outer_gap: default_tiling_outer_gap(),
            smart_gaps: default_tiling_smart_gaps(),
            layout_duration: default_tiling_layout_duration(),
            layout_bounce: default_tiling_layout_bounce(),
            mode_duration: default_tiling_mode_duration(),
            mode_bounce: default_tiling_mode_bounce(),
            resize_step: default_tiling_resize_step(),
            decoration: default_tiling_decoration(),
        }
    }
}

impl TilingConfig {
    /// The transition a layout change animates with, or `None` when the
    /// configured duration is zero — which is a first-class case, not a very
    /// short animation: the window is placed at its cell without a transition
    /// and the client is configured once.
    pub fn layout_transition(&self) -> Option<layers::prelude::Transition> {
        let duration = self.layout_duration.clamp(0.0, 10.0);
        if duration <= f32::EPSILON {
            return None;
        }
        Some(layers::prelude::Transition::spring(
            duration,
            self.layout_bounce.clamp(0.0, 1.0),
        ))
    }

    /// The spring a workspace entering or leaving tiling mode animates on:
    /// every window moving to its cell, or back to where it floated. Same
    /// `0` = snap rule as [`TilingConfig::layout_transition`].
    pub fn mode_transition(&self) -> Option<layers::prelude::Transition> {
        let duration = self.mode_duration.clamp(0.0, 10.0);
        if duration <= f32::EPSILON {
            return None;
        }
        Some(layers::prelude::Transition::spring(
            duration,
            self.mode_bounce.clamp(0.0, 1.0),
        ))
    }

    /// One keyboard resize step, as a share of the container.
    pub fn step(&self) -> f32 {
        self.resize_step.clamp(0.01, 0.5)
    }

    /// How much chrome a tile keeps. An unparseable token keeps the default
    /// rather than dropping every tile's bar — the schema rejects one before
    /// it can be written.
    pub fn decoration(&self) -> otto_kit::tile_decoration::TileDecoration {
        otto_kit::tile_decoration::TileDecoration::parse(&self.decoration).unwrap_or_default()
    }
}

/// Key under which the name of workspace `position` on `output` is stored.
pub fn workspace_name_key(output: &str, position: usize) -> String {
    format!("{output}:{position}")
}

/// Change one workspace's persisted record in the `[workspaces]` section of
/// the writable config file, leaving every other section alone.
///
/// `edit` is handed the record as it stands — a default one for a workspace
/// that has none yet — and whatever it leaves behind is written back. An
/// entry `edit` empties is removed rather than written as a bare table.
///
/// The edit goes through `toml_edit`, so the comments, key order and
/// whitespace of the rest of a hand-maintained config survive it byte for
/// byte. The legacy `names` and `gaps` tables are folded into `entries` and
/// dropped from the file the first time this rewrites the section, which is
/// the only migration there is.
pub fn save_workspace_entry(key: &str, edit: impl FnOnce(&mut WorkspaceEntry)) {
    let path = writable_config_path();
    let mut doc = match file::load_document(&path) {
        Ok(doc) => doc,
        Err(err) => {
            warn!("Failed to save the workspace record: {err}");
            return;
        }
    };

    if let Err(err) = edit_workspace_entry(&mut doc, key, edit) {
        warn!(
            "Failed to save the workspace record to {}: {err}",
            path.display()
        );
        return;
    }
    if let Err(err) = file::store_document(&path, &doc) {
        warn!("Failed to save the workspace record: {err}");
    }
}

/// [`save_workspace_entry`] against a document, so the rewrite can be tested
/// without a file.
///
/// Fails rather than overwrite a `workspaces` key that is not a table: the
/// user wrote that, whatever it is.
fn edit_workspace_entry(
    doc: &mut toml_edit::DocumentMut,
    key: &str,
    edit: impl FnOnce(&mut WorkspaceEntry),
) -> Result<(), String> {
    let workspaces = doc
        .as_table_mut()
        .entry("workspaces")
        .or_insert_with(|| toml_edit::Item::Table(toml_edit::Table::new()))
        .as_table_mut()
        .ok_or_else(|| "`workspaces` is not a table".to_string())?;

    // Read what the file says about every workspace — through the same
    // legacy fold the compositor loads with, so an old file's `names` and
    // `gaps` survive the rewrite that removes them.
    let mut entries = read_workspace_entries(workspaces);
    workspaces.remove("names");
    workspaces.remove("gaps");

    let mut entry = entries.remove(key).unwrap_or_default();
    edit(&mut entry);

    let mut table = toml_edit::Table::new();
    // `entries` holds a table per workspace, so it has to be written as a
    // section rather than inlined into `[workspaces]` — otherwise the keys
    // that follow it would land inside the last workspace.
    table.set_implicit(true);
    for (name, entry) in entries
        .iter()
        .chain(std::iter::once((&key.to_string(), &entry)))
    {
        if entry.is_empty() {
            continue;
        }
        table.insert(name, toml_edit::Item::Table(workspace_entry_table(entry)));
    }
    if table.is_empty() {
        workspaces.remove("entries");
    } else {
        workspaces.insert("entries", toml_edit::Item::Table(table));
    }
    Ok(())
}

/// Every workspace record the `[workspaces]` table holds, with the legacy
/// `names` and `gaps` tables folded in on the same rule
/// [`WorkspacesConfig`]'s own deserialiser uses: the record wins where it has
/// a value. Read off the document rather than through serde, because what is
/// being edited is the file's own syntax tree, not a `Config`.
fn read_workspace_entries(workspaces: &toml_edit::Table) -> BTreeMap<String, WorkspaceEntry> {
    let mut entries: BTreeMap<String, WorkspaceEntry> = BTreeMap::new();

    if let Some(table) = workspaces
        .get("entries")
        .and_then(|item| item.as_table_like())
    {
        for (key, item) in table.iter() {
            let Some(fields) = item.as_table_like() else {
                continue;
            };
            entries.insert(
                key.to_string(),
                WorkspaceEntry {
                    name: fields
                        .get("name")
                        .and_then(|v| v.as_str())
                        .map(str::to_string),
                    tiling: fields
                        .get("tiling")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false),
                    inner_gap: fields
                        .get("inner_gap")
                        .and_then(|v| v.as_integer())
                        .map(|n| n as i32),
                    outer_gap: fields
                        .get("outer_gap")
                        .and_then(|v| v.as_integer())
                        .map(|n| n as i32),
                    background: fields
                        .get("background")
                        .and_then(|v| v.as_table_like())
                        .map(WallpaperOverride::from_table)
                        .filter(|record| !record.is_empty()),
                },
            );
        }
    }

    if let Some(table) = workspaces
        .get("names")
        .and_then(|item| item.as_table_like())
    {
        for (key, item) in table.iter() {
            if let Some(name) = item.as_str() {
                entries
                    .entry(key.to_string())
                    .or_default()
                    .name
                    .get_or_insert_with(|| name.to_string());
            }
        }
    }

    if let Some(table) = workspaces.get("gaps").and_then(|item| item.as_table_like()) {
        for (key, item) in table.iter() {
            let Some(fields) = item.as_table_like() else {
                continue;
            };
            let entry = entries.entry(key.to_string()).or_default();
            if let Some(inner) = fields.get("inner").and_then(|v| v.as_integer()) {
                entry.inner_gap.get_or_insert(inner as i32);
            }
            if let Some(outer) = fields.get("outer").and_then(|v| v.as_integer()) {
                entry.outer_gap.get_or_insert(outer as i32);
            }
        }
    }

    entries.retain(|_, entry| !entry.is_empty());
    entries
}

/// One workspace's record as the table it is written as, with everything
/// unset left out — an absent optional, and `tiling = false`, are the default
/// and say nothing.
fn workspace_entry_table(entry: &WorkspaceEntry) -> toml_edit::Table {
    let mut table = toml_edit::Table::new();
    if let Some(name) = &entry.name {
        table.insert("name", toml_edit::value(name.as_str()));
    }
    if entry.tiling {
        table.insert("tiling", toml_edit::value(true));
    }
    if let Some(inner) = entry.inner_gap {
        table.insert("inner_gap", toml_edit::value(inner as i64));
    }
    if let Some(outer) = entry.outer_gap {
        table.insert("outer_gap", toml_edit::value(outer as i64));
    }
    if let Some(background) = entry.background.as_ref().filter(|b| !b.is_empty()) {
        table.insert("background", toml_edit::Item::Table(background.to_table()));
    }
    table
}

/// What Otto offers assistive technologies — see `specs/accessibility.md`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AccessibilityConfig {
    /// Own `org.freedesktop.a11y.Manager` and let assistive technologies watch
    /// and grab keys, and read the shell's own chrome.
    ///
    /// Only ever honoured by a session that owns the screen: a nested Otto
    /// (`--winit`, `--x11`) never claims the name, whatever this says, because
    /// the name belongs to the compositor the user is actually looking at.
    pub enabled: bool,
}

impl Default for AccessibilityConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

/// The desk: the files of the desktop folder drawn behind the windows.
///
/// Only whether it runs lives here; how it looks is `otto-files`' own
/// configuration (`specs/desk.md`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DeskConfig {
    /// Run `otto-files --desk` for the session. Off by default. The
    /// compositor starts it, restarts it if it crashes and stops it when this
    /// is switched off.
    pub enabled: bool,
}

/// The side canvas: the column of client surfaces that slides in from the
/// right edge of an output (`specs/side-canvas.md`).
///
/// All values are logical points.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasConfig {
    /// Width of the column, and so of every item in it.
    pub width: u32,
    /// Space between the column and the edges of the usable area.
    pub margin: u32,
    /// Space between two items.
    pub gap: u32,
    /// Make the canvas part of exposé: the column shows at the right of its
    /// output and takes the pointer once exposé has settled. Off, the canvas
    /// fades out with the rest of the overlay chrome and takes no input
    /// until exposé closes.
    pub show_in_expose: bool,
}

impl CanvasConfig {
    /// The narrowest column an item can usefully be drawn in.
    pub const MIN_WIDTH: u32 = 200;
    /// The widest column; past this it stops being a side panel.
    pub const MAX_WIDTH: u32 = 1200;

    /// [`CanvasConfig::width`], held to the range the layout supports.
    pub fn clamped_width(&self) -> u32 {
        self.width.clamp(Self::MIN_WIDTH, Self::MAX_WIDTH)
    }
}

impl Default for CanvasConfig {
    fn default() -> Self {
        Self {
            width: 400,
            margin: 12,
            gap: 12,
            show_in_expose: true,
        }
    }
}

/// What the desktop shows behind the windows besides the wallpaper and the
/// desk.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopConfig {
    /// The desktop widget: `"none"` or one of the themes Otto draws with
    /// ewwii, `"calendar"`, `"cross_pad"` or `"grid_pad"`. The
    /// compositor runs ewwii for it and follows changes live (see
    /// `src/desktop_widget.rs`).
    pub widget: String,
}

impl Default for DesktopConfig {
    fn default() -> Self {
        Self {
            widget: "none".to_string(),
        }
    }
}

/// The top bar's application menus and clock.
///
/// The compositor does not draw the bar: `otto-bar` reads these over
/// `org.otto.Settings` and follows its `Changed` signal, so they apply live
/// without anything to reconcile here.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TopbarConfig {
    /// Show the focused application's menus beside its name. Off, the bar
    /// also stops serving the menu registrar, so applications keep their menu
    /// bar in their own window.
    pub show_app_menu: bool,
    /// Show the date and time at the bar's right edge.
    pub show_clock: bool,
    /// Show the network indicator (Wi-Fi signal, wired, VPN menu). It
    /// appears only where NetworkManager runs and there is a device.
    pub show_network: bool,
    /// Show the sound indicator (the default output's volume, with a menu
    /// for outputs, inputs and apps). It appears only where PipeWire runs.
    pub show_sound: bool,
    /// Show the notifications bell, with a menu for Do Not Disturb.
    pub show_notifications: bool,
    /// A chrono strftime format for the clock. Empty follows the language's
    /// own convention, or `clock_format` in `otto-bar.toml` where one is set.
    pub clock_format: String,
}

impl Default for TopbarConfig {
    fn default() -> Self {
        Self {
            show_app_menu: true,
            show_clock: true,
            show_network: true,
            show_sound: true,
            show_notifications: false,
            clock_format: String::new(),
        }
    }
}

/// How notifications are presented. otto-islands reads these from
/// `org.otto.Settings` and follows its `Changed` signal; which apps may notify,
/// and which open a banner, is kept per app in the permission store.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NotificationsConfig {
    /// Arrivals settle into their stack without opening, except critical
    /// ones.
    pub do_not_disturb: bool,
}

/// The file index behind search: which folders LocalSearch looks in and what
/// it leaves out.
///
/// These are LocalSearch's own settings, pushed to it (the
/// `org.freedesktop.Tracker3.Miner.Files` schema) by `crate::search_index`.
/// Only keys set in some configuration layer are pushed, so a configuration
/// that never mentions `[search]` leaves LocalSearch exactly as it was; the
/// defaults here are LocalSearch's own.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchConfig {
    /// Folders indexed with everything under them. `~` is the home folder;
    /// LocalSearch's own `$HOME` and `&DESKTOP`-style names are passed through.
    pub folders: Vec<String>,
    /// Leave out any folder holding a `.git` folder.
    pub skip_code_repositories: bool,
    /// Index USB sticks and other removable drives while they are mounted.
    pub index_removable_drives: bool,
}

impl Default for SearchConfig {
    fn default() -> Self {
        Self {
            folders: vec!["~".to_string()],
            skip_code_repositories: true,
            index_removable_drives: false,
        }
    }
}

/// Settings for locking the running session (`ext-session-lock-v1`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LockConfig {
    /// The locker to launch for the `lock` action. It authenticates the user
    /// itself; Otto only hides the session behind it.
    pub locker_command: String,
    /// Arguments passed to `locker_command`.
    pub locker_args: Vec<String>,
    /// Deprecated: the single idle lock timeout Otto had before the idle
    /// stages moved to `[power_management.ac]` and `[power_management.battery]`.
    /// Still read, as the `lock` of both tables when neither sets one of its
    /// own — see [`PowerManagementConfig::legacy_lock_timeout`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_lock_timeout: Option<u64>,
    /// Lock the session before the computer suspends, however the suspend
    /// was asked for (the power menu, the power button, `systemctl suspend`,
    /// the lid), so it wakes to the lock screen. On by default; turning it
    /// off asks for the password. The deprecated
    /// `power_management.on_lid_close = "lock"` turns it on.
    pub on_suspend: bool,
}

/// The default locker, Otto's own `otto-lock`.
pub const DEFAULT_LOCKER: &str = "otto-lock";
/// The default greeter, Otto's own `otto-greeter`.
pub const DEFAULT_GREETER: &str = "otto-greeter";

impl Default for LockConfig {
    fn default() -> Self {
        Self {
            locker_command: DEFAULT_LOCKER.to_string(),
            locker_args: Vec::new(),
            auto_lock_timeout: None,
            on_suspend: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerShellConfig {
    /// Maximum exclusive zone allowed for top edge in logical points (0 = unlimited)
    #[serde(default = "default_max_top")]
    pub max_top: i32,
    /// Maximum exclusive zone allowed for bottom edge in logical points (0 = unlimited)
    #[serde(default = "default_max_bottom")]
    pub max_bottom: i32,
    /// Maximum exclusive zone allowed for left edge in logical points (0 = unlimited)
    #[serde(default = "default_max_left")]
    pub max_left: i32,
    /// Maximum exclusive zone allowed for right edge in logical points (0 = unlimited)
    #[serde(default = "default_max_right")]
    pub max_right: i32,
}

impl Default for LayerShellConfig {
    fn default() -> Self {
        Self {
            max_top: default_max_top(),
            max_bottom: default_max_bottom(),
            max_left: default_max_left(),
            max_right: default_max_right(),
        }
    }
}

fn default_max_top() -> i32 {
    100 // Max 100 logical points for top panels
}

fn default_max_bottom() -> i32 {
    100 // Max 100 logical points for bottom panels/docks
}

fn default_max_left() -> i32 {
    50 // Max 50 logical points for side panels
}

fn default_max_right() -> i32 {
    50 // Max 50 logical points for side panels
}

fn default_magnification() -> bool {
    true
}

fn default_dock_size() -> f64 {
    1.0
}

fn default_genie_scale() -> f64 {
    0.5
}

fn default_genie_span() -> f64 {
    10.0
}

fn default_dock_colorize_color() -> String {
    "#ffffff".to_string()
}

fn default_dock_colorize_intensity() -> f64 {
    1.0
}

fn default_accent_color() -> String {
    "blue".to_string()
}

fn default_rounded_corners() -> bool {
    true
}

fn default_frosting() -> bool {
    true
}

fn default_occlusion_culling() -> bool {
    true
}

fn default_polkit_agent() -> bool {
    true
}

fn default_window_controls_side() -> String {
    "left".to_string()
}

/// Power management configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerManagementConfig {
    /// Enable Otto's lid switch handling (default: true)
    /// When enabled, Otto manages display state on lid close/open
    /// When disabled, all lid handling is delegated to systemd-logind
    #[serde(default = "default_manage_lid_switch")]
    pub manage_lid_switch: bool,

    /// What to do when laptop lid closes (default: "auto")
    /// Options:
    ///   "auto" - Normal laptop: disable screen, then sleep via logind the way
    ///     `sleep` says —
    ///     unless an external monitor is connected or a remote client (RDP
    ///     bridge / screenshare) is actively consuming frames
    ///   "lock" - deprecated: read as "auto" with `lock.on_suspend` on, which
    ///     already locks before every suspend
    ///   "disable_internal_screen" - Disable the screen while the lid is
    ///     closed but stay running, never suspend or lock
    #[serde(default = "default_on_lid_close")]
    pub on_lid_close: LidCloseAction,

    /// What to do when the hardware power button is pressed (default: "lock").
    /// Set to "ignore" to leave the key to systemd-logind / the focused client.
    #[serde(default = "default_on_power_button")]
    pub on_power_button: PowerButtonAction,

    /// How the computer sleeps (default: "suspend_then_hibernate"): when
    /// idle, on lid close, from the
    /// power button's `suspend`, and from the sleep buttons (the login and
    /// lock screens' and the Otto menu's). Holding Cmd on a sleep button
    /// hibernates at once, or suspends when hibernating is the preference.
    /// A way the machine cannot sleep falls back to a suspend
    /// (`otto_kit::power`). The clients read the value from the config files
    /// themselves.
    #[serde(default)]
    pub sleep: SleepAction,

    /// Seconds a `suspend_then_hibernate` sleep stays suspended before it
    /// hibernates (default: 7200). Machine-wide: logind reads it from
    /// systemd-sleep's `HibernateDelaySec`, which `otto-system-config` writes
    /// to a `sleep.conf.d` drop-in alongside this key. What is in force is
    /// read back from systemd's files (`crate::power::hibernate_delay`).
    #[serde(default = "default_hibernate_delay")]
    pub hibernate_delay: u32,

    /// Idle timeouts on AC power, on a machine with no battery, and whenever
    /// the power source cannot be told.
    #[serde(default)]
    pub ac: AcIdleTimeouts,

    /// Idle timeouts while UPower reports the machine running on battery.
    #[serde(default)]
    pub battery: BatteryIdleTimeouts,
}

/// The power source the idle timeouts follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PowerSource {
    /// Mains power, or no battery, or nobody to ask.
    #[default]
    Ac,
    /// Running on battery.
    Battery,
}

/// The least non-zero idle timeout, in seconds. A smaller value is read as
/// this: a session that locks or sleeps seconds after the last keypress is
/// not usable, and the stage would fire before the user could change it back.
pub const MIN_IDLE_TIMEOUT: u64 = 30;

/// The idle stages' timeouts for one power source, in seconds; `0` is never.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IdleTimeouts {
    /// Launch the locker.
    pub lock: u64,
    /// Power the displays off.
    pub screen_off: u64,
    /// Sleep the way `power_management.sleep` says.
    pub sleep: u64,
}

impl IdleTimeouts {
    /// Every non-zero value raised to [`MIN_IDLE_TIMEOUT`].
    pub fn clamped(self) -> Self {
        let clamp = |v: u64| if v == 0 { 0 } else { v.max(MIN_IDLE_TIMEOUT) };
        Self {
            lock: clamp(self.lock),
            screen_off: clamp(self.screen_off),
            sleep: clamp(self.sleep),
        }
    }
}

/// One `[power_management.<source>]` table. Each source has its own defaults,
/// and a key left out of the table takes its source's default, so the two
/// tables are two types.
macro_rules! idle_table {
    ($(#[$doc:meta])* $name:ident {
        lock: $lock:expr, screen_off: $screen_off:expr,
        sleep: $sleep:expr $(,)?
    }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(default)]
        pub struct $name {
            /// Seconds without input before the session locks; `0` never.
            pub lock: u64,
            /// Seconds without input before the displays power off; `0` never.
            pub screen_off: u64,
            /// Seconds without input before the machine sleeps the way
            /// `power_management.sleep` says; `0` never.
            pub sleep: u64,
        }

        impl Default for $name {
            fn default() -> Self {
                Self {
                    lock: $lock,
                    screen_off: $screen_off,
                    sleep: $sleep,
                }
            }
        }

        impl From<$name> for IdleTimeouts {
            fn from(t: $name) -> Self {
                IdleTimeouts {
                    lock: t.lock,
                    screen_off: t.screen_off,
                    sleep: t.sleep,
                }
            }
        }
    };
}

idle_table!(
    /// `[power_management.ac]`.
    AcIdleTimeouts {
        lock: 600,
        screen_off: 600,
        sleep: 0
    }
);
idle_table!(
    /// `[power_management.battery]`.
    BatteryIdleTimeouts {
        lock: 300,
        screen_off: 300,
        sleep: 900
    }
);

impl PowerManagementConfig {
    /// The idle timeouts in force on `source`, clamped, with the deprecated
    /// `lock.auto_lock_timeout` standing in for `lock` when neither table
    /// sets a lock of its own.
    pub fn idle_timeouts(&self, source: PowerSource, lock: &LockConfig) -> IdleTimeouts {
        let mut timeouts: IdleTimeouts = match source {
            PowerSource::Ac => self.ac.into(),
            PowerSource::Battery => self.battery.into(),
        };
        if let Some(legacy) = self.legacy_lock_timeout(lock) {
            timeouts.lock = legacy;
        }
        timeouts.clamped()
    }

    /// The deprecated `lock.auto_lock_timeout`, when it is what applies: set
    /// to lock, and neither table locking of its own.
    ///
    /// A table locks of its own when its `lock` is neither `0` nor that
    /// source's default. The default locks too, but a configuration written
    /// before the tables existed carries the default, and its
    /// `auto_lock_timeout` is what it asked for.
    pub fn legacy_lock_timeout(&self, lock: &LockConfig) -> Option<u64> {
        let own = |lock: u64, default: u64| lock != 0 && lock != default;
        let ac_locks = own(self.ac.lock, AcIdleTimeouts::default().lock);
        let battery_locks = own(self.battery.lock, BatteryIdleTimeouts::default().lock);
        lock.auto_lock_timeout
            .filter(|&t| t > 0 && !ac_locks && !battery_locks)
    }
}

/// How the computer sleeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SleepAction {
    /// Suspend to RAM.
    Suspend,
    /// Suspend to RAM, then hibernate after systemd-sleep's
    /// `HibernateDelaySec`, or sooner when the battery runs low. The default:
    /// where logind cannot hibernate, every caller suspends instead.
    #[default]
    SuspendThenHibernate,
    /// Write memory to disk and power off.
    Hibernate,
}

impl From<SleepAction> for otto_kit::power::PowerAction {
    fn from(sleep: SleepAction) -> Self {
        match sleep {
            SleepAction::Suspend => Self::Suspend,
            SleepAction::SuspendThenHibernate => Self::SuspendThenHibernate,
            SleepAction::Hibernate => Self::Hibernate,
        }
    }
}

/// Action to take when laptop lid is closed
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum LidCloseAction {
    /// Normal laptop behavior: disable screen, then sleep the way
    /// `power_management.sleep` says — unless an
    /// external monitor is connected or a remote session is active
    #[default]
    Auto,
    /// Deprecated, and never in force: still parsed so an older
    /// configuration loads, then read as [`LidCloseAction::Auto`] with
    /// `lock.on_suspend` on — see `Config::read_legacy_lid_lock`.
    Lock,
    /// Disable the screen while the lid is closed but keep running, never
    /// suspend or lock
    DisableInternalScreen,
}

/// Action to take when the hardware power button is pressed
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PowerButtonAction {
    /// Leave the key alone: systemd-logind's `HandlePowerKey` decides, and the
    /// keysym is delivered to the focused client like any other key
    Ignore,
    /// Lock the session by launching the configured locker
    #[default]
    Lock,
    /// Sleep the way `power_management.sleep` says (via logind)
    Suspend,
    /// Power the machine off (via logind)
    Shutdown,
}

impl Default for PowerManagementConfig {
    fn default() -> Self {
        Self {
            manage_lid_switch: default_manage_lid_switch(),
            on_lid_close: default_on_lid_close(),
            on_power_button: default_on_power_button(),
            sleep: SleepAction::default(),
            hibernate_delay: default_hibernate_delay(),
            ac: AcIdleTimeouts::default(),
            battery: BatteryIdleTimeouts::default(),
        }
    }
}

/// Two hours: long enough that a laptop closed for a meeting wakes at once,
/// short enough that one left in a bag overnight keeps its battery.
pub const DEFAULT_HIBERNATE_DELAY: u32 = 7200;

fn default_hibernate_delay() -> u32 {
    DEFAULT_HIBERNATE_DELAY
}

fn default_on_power_button() -> PowerButtonAction {
    PowerButtonAction::Lock
}

fn default_manage_lid_switch() -> bool {
    true
}

fn default_on_lid_close() -> LidCloseAction {
    LidCloseAction::Auto
}

/// Audio configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    /// Enable sound feedback for UI events (default: true)
    #[serde(default = "default_sound_enabled")]
    pub sound_enabled: bool,

    /// XDG Sound Theme name (default: None for auto-detection)
    /// Examples: "freedesktop", "Pop", "ocean"
    /// When None, Otto will auto-detect the system sound theme
    #[serde(default)]
    pub sound_theme: Option<String>,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            sound_enabled: default_sound_enabled(),
            sound_theme: None,
        }
    }
}

fn default_sound_enabled() -> bool {
    true
}

/// Input device configuration
///
/// Note: These settings map directly to libinput configuration options.
/// Names reflect libinput's terminology for compatibility and documentation purposes.
///
/// TODO: Consider providing more user-friendly option names/descriptions while
/// maintaining backward compatibility with libinput terminology.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputConfig {
    #[serde(default = "default_tap_enabled")]
    pub tap_enabled: bool,
    #[serde(default = "default_tap_drag_enabled")]
    pub tap_drag_enabled: bool,
    #[serde(default = "default_tap_drag_lock_enabled")]
    pub tap_drag_lock_enabled: bool,
    #[serde(default = "default_touchpad_click_method")]
    pub touchpad_click_method: TouchpadClickMethod,
    #[serde(default = "default_touchpad_dwt_enabled")]
    pub touchpad_dwt_enabled: bool,
    #[serde(default = "default_touchpad_natural_scroll_enabled")]
    pub touchpad_natural_scroll_enabled: bool,
    #[serde(default = "default_touchpad_left_handed")]
    pub touchpad_left_handed: bool,
    #[serde(default = "default_touchpad_middle_emulation_enabled")]
    pub touchpad_middle_emulation_enabled: bool,
    /// Scroll speed multiplier applied in software. Default is 1.0 (no change).
    /// Values > 1.0 increase scroll speed; values between 0.0 and 1.0 decrease it.
    /// Negative values are clamped to 0.0 to prevent inverted scrolling.
    #[serde(
        default = "default_scroll_speed",
        deserialize_with = "deserialize_scroll_speed"
    )]
    pub scroll_speed: f64,
    /// Pointer acceleration speed. Range: -1.0 (slowest) to 1.0 (fastest), default 0.0.
    /// Applies to all pointer devices (mice and touchpads).
    #[serde(default = "default_pointer_accel_speed")]
    pub pointer_accel_speed: f64,
    /// Pointer acceleration profile. "flat" disables acceleration (raw speed),
    /// "adaptive" applies libinput's default adaptive acceleration curve.
    #[serde(default = "default_pointer_accel_profile")]
    pub pointer_accel_profile: PointerAccelProfile,
    #[serde(default)]
    pub xkb_layout: Option<String>,
    #[serde(default)]
    pub xkb_variant: Option<String>,
    #[serde(default)]
    pub xkb_options: Vec<String>,
    /// Whether Otto's shortcuts follow the Cmd key alone.
    ///
    /// Only meaningful when the layout folds Cmd into Control — see
    /// `altwin:ctrl_win` in `xkb_options`. Then Cmd and the real Ctrl key
    /// produce the same event, and a `Ctrl+W` binding fires from both, closing
    /// the window when the user meant `^W` in a terminal. With this on, Otto
    /// matches its shortcuts on Cmd and leaves the real Ctrl key to the
    /// focused application.
    ///
    /// Unset means "whenever `altwin:ctrl_win` is in `xkb_options`", which is
    /// the only layout it makes sense for. Set it explicitly to force it either
    /// way.
    #[serde(default)]
    pub mac_style_modifiers: Option<bool>,
    /// Whether otto-bar shows the active keyboard layout. Off unless asked
    /// for; the bar draws it only with more than one layout, since one layout
    /// has nothing to tell.
    #[serde(default = "default_show_layout_in_bar")]
    pub show_layout_in_bar: bool,
    /// Holding a letter that has accented forms (e, n, a, …) shows them in a
    /// row at the caret instead of repeating it. On by default.
    #[serde(default = "default_press_and_hold_accents")]
    pub press_and_hold_accents: bool,
    /// Caps Lock starts and stops dictation (`otto-dictate toggle`) instead
    /// of locking capitals, and its light shows whether dictation listens.
    /// Off by default. Keyboard options that remap the key win: it is taken
    /// only while the layout still makes it Caps Lock. See
    /// `specs/dictation.md#caps-lock`.
    #[serde(default)]
    pub caps_lock_dictation: bool,
}

/// Touchpad click method configuration
///
/// Maps to libinput's LIBINPUT_CONFIG_CLICK_METHOD_* enum values.
/// See: https://wayland.freedesktop.org/libinput/doc/latest/clickpad_softbuttons.html
///
/// TODO: Consider more intuitive naming like "finger_count" vs "button_areas"
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TouchpadClickMethod {
    /// Click behavior depends on number of fingers (1=left, 2=right, 3=middle)
    /// Corresponds to LIBINPUT_CONFIG_CLICK_METHOD_CLICKFINGER
    Clickfinger,
    /// Traditional button areas (top-right corner = right click)
    /// Corresponds to LIBINPUT_CONFIG_CLICK_METHOD_BUTTON_AREAS
    ButtonAreas,
}

/// Pointer acceleration profile.
///
/// Maps to libinput's LIBINPUT_CONFIG_ACCEL_PROFILE_* enum values.
/// See: https://wayland.freedesktop.org/libinput/doc/latest/pointer-acceleration.html
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PointerAccelProfile {
    /// No acceleration; pointer speed is directly proportional to physical movement.
    /// Corresponds to LIBINPUT_CONFIG_ACCEL_PROFILE_FLAT
    Flat,
    /// libinput's default adaptive acceleration curve.
    /// Corresponds to LIBINPUT_CONFIG_ACCEL_PROFILE_ADAPTIVE
    Adaptive,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            tap_enabled: default_tap_enabled(),
            tap_drag_enabled: default_tap_drag_enabled(),
            tap_drag_lock_enabled: default_tap_drag_lock_enabled(),
            touchpad_click_method: default_touchpad_click_method(),
            touchpad_dwt_enabled: default_touchpad_dwt_enabled(),
            touchpad_natural_scroll_enabled: default_touchpad_natural_scroll_enabled(),
            touchpad_left_handed: default_touchpad_left_handed(),
            touchpad_middle_emulation_enabled: default_touchpad_middle_emulation_enabled(),
            scroll_speed: default_scroll_speed(),
            pointer_accel_speed: default_pointer_accel_speed(),
            pointer_accel_profile: default_pointer_accel_profile(),
            xkb_layout: None,
            xkb_variant: None,
            xkb_options: Vec::new(),
            mac_style_modifiers: None,
            show_layout_in_bar: default_show_layout_in_bar(),
            press_and_hold_accents: default_press_and_hold_accents(),
            caps_lock_dictation: false,
        }
    }
}

fn default_show_layout_in_bar() -> bool {
    false
}

fn default_press_and_hold_accents() -> bool {
    true
}

fn default_tap_enabled() -> bool {
    true
}

fn default_tap_drag_enabled() -> bool {
    true
}

fn default_tap_drag_lock_enabled() -> bool {
    false
}

fn default_touchpad_click_method() -> TouchpadClickMethod {
    TouchpadClickMethod::Clickfinger
}

fn default_touchpad_dwt_enabled() -> bool {
    true
}

fn default_touchpad_natural_scroll_enabled() -> bool {
    true
}

fn default_touchpad_left_handed() -> bool {
    false
}

fn default_touchpad_middle_emulation_enabled() -> bool {
    false
}

fn default_scroll_speed() -> f64 {
    1.0
}

fn deserialize_scroll_speed<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = f64::deserialize(deserializer)?;
    Ok(value.max(0.0))
}

fn default_pointer_accel_speed() -> f64 {
    0.0
}

fn default_pointer_accel_profile() -> PointerAccelProfile {
    PointerAccelProfile::Adaptive
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockBookmark {
    pub desktop_id: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub exec_args: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum DockBookmarkToml {
    Compact(String),
    Detailed {
        desktop_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        exec_args: Vec<String>,
    },
}

fn serialize_dock_bookmarks<S>(bookmarks: &[DockBookmark], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let encoded: Vec<DockBookmarkToml> = bookmarks
        .iter()
        .map(|bookmark| {
            if bookmark.label.is_none() && bookmark.exec_args.is_empty() {
                DockBookmarkToml::Compact(bookmark.desktop_id.clone())
            } else {
                DockBookmarkToml::Detailed {
                    desktop_id: bookmark.desktop_id.clone(),
                    label: bookmark.label.clone(),
                    exec_args: bookmark.exec_args.clone(),
                }
            }
        })
        .collect();

    encoded.serialize(serializer)
}

fn deserialize_dock_bookmarks<'de, D>(deserializer: D) -> Result<Vec<DockBookmark>, D::Error>
where
    D: Deserializer<'de>,
{
    let encoded = Vec::<DockBookmarkToml>::deserialize(deserializer)?;
    Ok(encoded
        .into_iter()
        .map(|bookmark| match bookmark {
            DockBookmarkToml::Compact(desktop_id) => DockBookmark {
                desktop_id,
                label: None,
                exec_args: Vec::new(),
            },
            DockBookmarkToml::Detailed {
                desktop_id,
                label,
                exec_args,
            } => DockBookmark {
                desktop_id,
                label,
                exec_args,
            },
        })
        .collect())
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisplaysConfig {
    #[serde(default)]
    pub named: BTreeMap<String, DisplayProfile>,
    #[serde(default)]
    pub generic: Vec<DisplayProfileMatch>,
}

impl DisplaysConfig {
    pub fn resolve(
        &self,
        name: &str,
        descriptor: &DisplayDescriptor<'_>,
    ) -> Option<DisplayProfile> {
        if let Some(profile) = self.named.get(name) {
            return Some(profile.clone());
        }

        self.generic
            .iter()
            .find(|entry| entry.matcher.matches(name, descriptor))
            .map(|entry| entry.profile.clone())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisplayProfile {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub primary: bool,
    #[serde(default)]
    pub resolution: Option<DisplayResolution>,
    #[serde(default)]
    pub refresh_hz: Option<f64>,
    #[serde(default)]
    pub position: Option<DisplayPosition>,
    /// The panel's subpixel layout, for when the connector does not report
    /// it (most do not) or reports it wrong.
    #[serde(default)]
    pub subpixel: Option<DisplaySubpixel>,
}

/// Subpixel layout of a panel, named as fontconfig's `rgba` names it.
///
/// It decides whether text is drawn with subpixel antialiasing on that
/// display, by Otto and by the clients it tells through `wl_output`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DisplaySubpixel {
    /// Red, green, blue, left to right.
    Rgb,
    /// Blue, green, red, left to right.
    Bgr,
    /// Red, green, blue, top to bottom.
    Vrgb,
    /// Blue, green, red, top to bottom.
    Vbgr,
    /// No subpixels to address (an OLED with another layout, a projector):
    /// grayscale text.
    None,
}

impl DisplaySubpixel {
    /// The value as the config file spells it, the same as serde's.
    pub fn config_name(self) -> &'static str {
        match self {
            Self::Rgb => "rgb",
            Self::Bgr => "bgr",
            Self::Vrgb => "vrgb",
            Self::Vbgr => "vbgr",
            Self::None => "none",
        }
    }

    /// The layout `name` spells in the config file, if it spells one.
    pub fn from_config_name(name: &str) -> Option<Self> {
        [Self::Rgb, Self::Bgr, Self::Vrgb, Self::Vbgr, Self::None]
            .into_iter()
            .find(|layout| layout.config_name() == name)
    }
}

impl From<DisplaySubpixel> for smithay::output::Subpixel {
    fn from(subpixel: DisplaySubpixel) -> Self {
        match subpixel {
            DisplaySubpixel::Rgb => Self::HorizontalRgb,
            DisplaySubpixel::Bgr => Self::HorizontalBgr,
            DisplaySubpixel::Vrgb => Self::VerticalRgb,
            DisplaySubpixel::Vbgr => Self::VerticalBgr,
            DisplaySubpixel::None => Self::None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct DisplayResolution {
    pub width: u32,
    pub height: u32,
}

impl DisplayResolution {
    #[allow(dead_code)]
    pub fn as_f64(self) -> (f64, f64) {
        (self.width as f64, self.height as f64)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct DisplayPosition {
    pub x: i32,
    pub y: i32,
}

/// Configuration for a virtual (headless) output streamed via PipeWire.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtualOutputConfig {
    /// Unique name for the virtual output (e.g. "virtual-1").
    pub name: String,
    /// Output resolution.
    pub resolution: DisplayResolution,
    /// Target refresh rate in Hz.
    #[serde(default = "default_virtual_refresh_hz")]
    pub refresh_hz: f64,
    /// Output position in the compositor layout.
    #[serde(default)]
    pub position: Option<DisplayPosition>,
    /// When true the pointer can enter this output and windows can be
    /// placed/focused on it, like a physical screen. Default false:
    /// headless outputs are invisible, so reaching them loses content.
    #[serde(default)]
    pub interactive: bool,
    /// When true this output becomes the primary one, so the dock, app
    /// switcher and expose render on it. A headless-only setup (remote
    /// desktop served from a virtual output) needs this: otherwise the
    /// chrome stays on a physical screen nobody is looking at.
    #[serde(default)]
    pub primary: bool,
}

fn default_virtual_refresh_hz() -> f64 {
    60.0
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisplayProfileMatch {
    #[serde(default, rename = "match")]
    pub matcher: DisplayMatcher,
    #[serde(flatten)]
    pub profile: DisplayProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisplayMatcher {
    #[serde(default)]
    pub connector: Option<String>,
    #[serde(default)]
    pub connector_prefix: Option<String>,
    #[serde(default)]
    pub vendor: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub kind: Option<DisplayKind>,
}

impl DisplayMatcher {
    fn matches(&self, connector: &str, descriptor: &DisplayDescriptor<'_>) -> bool {
        if let Some(expected) = &self.connector {
            if expected != connector && descriptor.connector != expected {
                return false;
            }
        }

        if let Some(prefix) = &self.connector_prefix {
            let matches_actual = connector.starts_with(prefix);
            let matches_descriptor = descriptor.connector.starts_with(prefix);
            if !matches_actual && !matches_descriptor {
                return false;
            }
        }

        if let Some(expected_vendor) = &self.vendor {
            match descriptor.vendor {
                Some(vendor) if equals_ignore_case(vendor, expected_vendor) => {}
                _ => return false,
            }
        }

        if let Some(expected_model) = &self.model {
            match descriptor.model {
                Some(model) if equals_ignore_case(model, expected_model) => {}
                _ => return false,
            }
        }

        if let Some(expected_kind) = self.kind {
            if descriptor.kind.unwrap_or(DisplayKind::Unknown) != expected_kind {
                return false;
            }
        }

        true
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum DisplayKind {
    Internal,
    External,
    Virtual,
    #[default]
    Unknown,
}

#[derive(Debug, Clone)]
pub struct DisplayDescriptor<'a> {
    pub connector: &'a str,
    pub vendor: Option<&'a str>,
    pub model: Option<&'a str>,
    pub kind: Option<DisplayKind>,
}

fn equals_ignore_case(actual: &str, expected: &str) -> bool {
    actual.eq_ignore_ascii_case(expected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use std::env;
    use std::fs;

    #[test]
    fn a_lid_lock_is_read_as_sleep_with_lock_on_suspend() {
        let mut config: Config = toml::from_str(
            "[power_management]\non_lid_close = \"lock\"\n[lock]\non_suspend = false\n",
        )
        .expect("parses");
        config.read_legacy_lid_lock();
        assert_eq!(config.power_management.on_lid_close, LidCloseAction::Auto);
        assert!(config.lock.on_suspend);

        let mut config: Config =
            toml::from_str("[power_management]\non_lid_close = \"disable_internal_screen\"\n[lock]\non_suspend = false\n")
                .expect("parses");
        config.read_legacy_lid_lock();
        assert_eq!(
            config.power_management.on_lid_close,
            LidCloseAction::DisableInternalScreen
        );
        assert!(!config.lock.on_suspend, "only the legacy value turns it on");
    }

    #[test]
    fn idle_timeouts_default_per_source() {
        let config = Config::default();
        let pm = &config.power_management;
        let ac = pm.idle_timeouts(PowerSource::Ac, &config.lock);
        let battery = pm.idle_timeouts(PowerSource::Battery, &config.lock);
        assert_eq!(
            ac,
            IdleTimeouts {
                lock: 600,
                screen_off: 600,
                sleep: 0
            }
        );
        assert_eq!(
            battery,
            IdleTimeouts {
                lock: 300,
                screen_off: 300,
                sleep: 900
            }
        );
    }

    #[test]
    fn a_partial_idle_table_keeps_its_own_sources_defaults() {
        let config: Config =
            toml::from_str("[power_management.battery]\nlock = 120\n").expect("parses");
        let battery = config
            .power_management
            .idle_timeouts(PowerSource::Battery, &config.lock);
        assert_eq!(
            battery,
            IdleTimeouts {
                lock: 120,
                screen_off: 300,
                sleep: 900
            }
        );
        assert_eq!(config.power_management.ac, AcIdleTimeouts::default());
    }

    #[test]
    fn idle_timeouts_below_the_minimum_are_raised_but_zero_stays_never() {
        let config: Config =
            toml::from_str("[power_management.ac]\nlock = 5\nscreen_off = 0\n").expect("parses");
        let ac = config
            .power_management
            .idle_timeouts(PowerSource::Ac, &config.lock);
        assert_eq!(ac.lock, MIN_IDLE_TIMEOUT);
        assert_eq!(ac.screen_off, 0);
    }

    #[test]
    fn legacy_auto_lock_timeout_stands_in_when_neither_table_locks() {
        let config: Config = toml::from_str("[lock]\nauto_lock_timeout = 400\n").expect("parses");
        let pm = &config.power_management;
        assert_eq!(pm.legacy_lock_timeout(&config.lock), Some(400));
        assert_eq!(pm.idle_timeouts(PowerSource::Ac, &config.lock).lock, 400);
        assert_eq!(
            pm.idle_timeouts(PowerSource::Battery, &config.lock).lock,
            400
        );

        let config: Config = toml::from_str(
            "[lock]\nauto_lock_timeout = 400\n[power_management.battery]\nlock = 60\n",
        )
        .expect("parses");
        let pm = &config.power_management;
        assert_eq!(pm.legacy_lock_timeout(&config.lock), None);
        assert_eq!(pm.idle_timeouts(PowerSource::Ac, &config.lock).lock, 600);
        assert_eq!(
            pm.idle_timeouts(PowerSource::Battery, &config.lock).lock,
            60
        );

        // A table set to its default or to never does not lock of its own.
        let config: Config = toml::from_str(
            "[lock]\nauto_lock_timeout = 400\n[power_management.ac]\nlock = 600\n\
             [power_management.battery]\nlock = 0\n",
        )
        .expect("parses");
        assert_eq!(
            config.power_management.legacy_lock_timeout(&config.lock),
            Some(400)
        );

        let config: Config = toml::from_str("[lock]\nauto_lock_timeout = 0\n").expect("parses");
        assert_eq!(
            config.power_management.legacy_lock_timeout(&config.lock),
            None
        );
    }

    #[test]
    fn desk_is_off_unless_enabled() {
        assert!(!Config::default().desk.enabled);
        let config: Config = toml::from_str("[desk]\n").expect("empty desk table");
        assert!(!config.desk.enabled);
        let config: Config =
            toml::from_str("[desk]\nenabled = true\n").expect("desk table deserializes");
        assert!(config.desk.enabled);
    }

    /// What `SetOutputSubpixel` writes is what a display profile reads back.
    #[test]
    fn subpixel_names_are_the_config_spelling() {
        for layout in [
            DisplaySubpixel::Rgb,
            DisplaySubpixel::Bgr,
            DisplaySubpixel::Vrgb,
            DisplaySubpixel::Vbgr,
            DisplaySubpixel::None,
        ] {
            let name = layout.config_name();
            let profile: DisplayProfile =
                toml::from_str(&format!("subpixel = \"{name}\"\n")).expect("profile parses");
            assert_eq!(profile.subpixel, Some(layout));
            assert_eq!(DisplaySubpixel::from_config_name(name), Some(layout));
        }
        assert_eq!(DisplaySubpixel::from_config_name("RGB"), None);
    }

    #[test]
    fn theme_scheme_defaults_to_light() {
        let config = Config::default();
        assert!(matches!(config.theme_scheme, ThemeScheme::Light));
    }

    #[test]
    fn theme_scheme_overrides_to_dark_in_toml() {
        let overrides = r#"
            theme_scheme = "Dark"
        "#;

        let config: Config = toml::from_str(overrides).expect("Config should deserialize");
        assert!(matches!(config.theme_scheme, ThemeScheme::Dark));
    }

    #[test]
    fn renderer_defaults_to_vulkan_and_reads_gl() {
        let expected = if cfg!(feature = "vulkan") {
            RendererKind::Vulkan
        } else {
            RendererKind::Gl
        };
        assert_eq!(Config::default().rendering.renderer, expected);

        let config: Config =
            toml::from_str("[rendering]\nrenderer = \"gl\"\n").expect("Config should deserialize");
        assert_eq!(config.rendering.renderer, RendererKind::Gl);

        assert_eq!(RendererKind::from_name("gl"), Some(RendererKind::Gl));
        assert_eq!(
            RendererKind::from_name("vulkan"),
            Some(RendererKind::Vulkan)
        );
        assert_eq!(RendererKind::from_name("metal"), None);
    }

    /// A temporary configuration environment: an empty `XDG_CONFIG_HOME`, no
    /// backend override, and a working directory of its own, so a test can
    /// place a layer at each priority without seeing the developer's real
    /// files — the local override in particular is resolved against the
    /// working directory, which is the checkout when tests run.
    struct ConfigEnv {
        /// Held only to keep the directory alive: dropping it deletes the
        /// tree every other field points into.
        #[allow(dead_code)]
        dir: tempfile::TempDir,
        /// The temporary directory as the process sees it once it is the
        /// working directory, which is what the layer paths are built from.
        path: PathBuf,
        old_xdg: Option<String>,
        old_home: Option<String>,
        old_backend: Option<String>,
        old_cwd: PathBuf,
    }

    impl ConfigEnv {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let old_cwd = env::current_dir().unwrap();
            let old_xdg = env::var("XDG_CONFIG_HOME").ok();
            let old_home = env::var("HOME").ok();
            let old_backend = env::var("OTTO_BACKEND").ok();

            env::set_var("XDG_CONFIG_HOME", dir.path());
            env::remove_var("OTTO_BACKEND");
            env::set_current_dir(dir.path()).unwrap();
            let path = env::current_dir().unwrap();

            ConfigEnv {
                dir,
                path,
                old_xdg,
                old_home,
                old_backend,
                old_cwd,
            }
        }

        /// Write the user layer and return its path.
        fn user_config(&self, contents: &str) -> PathBuf {
            let path = self.path.join("otto").join("config.toml");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, contents).unwrap();
            path
        }

        /// Write the local override — the layer above the user's — and return
        /// its path. It lives in the working directory, which is this one.
        fn local_config(&self, contents: &str) -> PathBuf {
            let path = self.path.join(LOCAL_CONFIG_FILE);
            fs::write(&path, contents).unwrap();
            path
        }
    }

    impl Drop for ConfigEnv {
        fn drop(&mut self) {
            let _ = env::set_current_dir(&self.old_cwd);
            match self.old_xdg.take() {
                Some(old) => env::set_var("XDG_CONFIG_HOME", old),
                None => env::remove_var("XDG_CONFIG_HOME"),
            }
            match self.old_home.take() {
                Some(old) => env::set_var("HOME", old),
                None => env::remove_var("HOME"),
            }
            match self.old_backend.take() {
                Some(old) => env::set_var("OTTO_BACKEND", old),
                None => env::remove_var("OTTO_BACKEND"),
            }
        }
    }

    /// `cargo run` from a checkout, or a session started from a directory with
    /// a leftover `otto_config.toml`: that file is merged over the user's own,
    /// so it is where a setting has to be written to take effect.
    #[test]
    #[serial]
    fn the_writable_config_is_the_layer_that_wins() {
        let env = ConfigEnv::new();
        let user = env.user_config("[dock]\nsize = 0.9\n");
        assert_eq!(writable_config_path(), user);

        let local = env.local_config("[dock]\nsize = 1.0\n");
        assert_eq!(writable_config_path(), local);
    }

    /// With nothing on disk, a setting creates the user's config rather than
    /// dropping a stray `otto_config.toml` into whatever directory the session
    /// happened to start from — which is how such a file gets there.
    #[test]
    #[serial]
    fn an_absent_config_is_written_where_the_user_config_belongs() {
        let env = ConfigEnv::new();
        assert_eq!(
            writable_config_path(),
            env.path.join("otto").join("config.toml")
        );
    }

    /// A backend override is the top layer, so it is where a setting goes —
    /// and the user config below it is only read.
    #[test]
    #[serial]
    fn a_backend_override_takes_the_writes() {
        let env = ConfigEnv::new();
        env.user_config("[dock]\nsize = 0.9\n");
        let backend_override = env.path.join("otto_config.winit.toml");
        fs::write(&backend_override, "[dock]\nsize = 1.4\n").unwrap();

        env::set_var("OTTO_BACKEND", "winit");
        assert_eq!(writable_config_path(), backend_override);
        env::remove_var("OTTO_BACKEND");
    }

    #[test]
    #[serial]
    fn test_get_user_config_path_with_xdg_config_home() {
        let temp_dir = tempfile::tempdir().unwrap();

        // Set XDG_CONFIG_HOME temporarily
        let old_xdg = env::var("XDG_CONFIG_HOME").ok();
        env::set_var("XDG_CONFIG_HOME", temp_dir.path());

        // Create the config file
        let config_dir = temp_dir.path().join("otto");
        fs::create_dir_all(&config_dir).unwrap();
        let config_file = config_dir.join("config.toml");
        fs::write(&config_file, "# test config").unwrap();

        let path = get_user_config_path();
        assert!(path.is_some());
        assert_eq!(path.unwrap(), config_file);

        // Cleanup
        if let Some(old) = old_xdg {
            env::set_var("XDG_CONFIG_HOME", old);
        } else {
            env::remove_var("XDG_CONFIG_HOME");
        }
        // temp_dir automatically cleaned up when dropped
    }

    #[test]
    #[serial]
    fn test_get_user_config_path_without_file() {
        let temp_dir = tempfile::tempdir().unwrap();

        // Set XDG_CONFIG_HOME to a dir without config
        let old_xdg = env::var("XDG_CONFIG_HOME").ok();
        env::set_var("XDG_CONFIG_HOME", temp_dir.path());

        let path = get_user_config_path();
        assert!(path.is_none());

        // Cleanup
        if let Some(old) = old_xdg {
            env::set_var("XDG_CONFIG_HOME", old);
        } else {
            env::remove_var("XDG_CONFIG_HOME");
        }
        // temp_dir automatically cleaned up when dropped
    }

    #[test]
    fn test_config_merge_priority() {
        // Test that config values merge correctly with priority
        let mut base =
            toml::Value::try_from(Config::default()).expect("default config is valid toml");

        // Override with custom values
        let override_toml = r#"
            screen_scale = 3.0
            font_family = "Custom Font"
        "#;
        let override_value: toml::Value = toml::from_str(override_toml).unwrap();

        merge_value(&mut base, override_value);

        let config: Config = base.try_into().unwrap();
        assert_eq!(config.screen_scale, 3.0);
        assert_eq!(config.font_family, "Custom Font");
    }

    #[test]
    fn test_config_partial_override() {
        // Test that partial overrides work correctly
        let mut base =
            toml::Value::try_from(Config::default()).expect("default config is valid toml");

        // Override only screen_scale, leave other values
        let override_toml = r#"
            screen_scale = 1.5
        "#;
        let override_value: toml::Value = toml::from_str(override_toml).unwrap();

        merge_value(&mut base, override_value);

        let config: Config = base.try_into().unwrap();
        assert_eq!(config.screen_scale, 1.5);
        // Other defaults should remain
        assert_eq!(config.cursor_theme, "Otto-MacTahoe");
    }

    #[test]
    fn test_dock_bookmarks_compact_deserialize() {
        let raw = r#"
            [dock]
            bookmarks = ["firefox.desktop", "kitty.desktop"]
        "#;
        let config: Config =
            toml::from_str(raw).expect("compact dock bookmarks should deserialize");

        assert_eq!(config.dock.bookmarks.len(), 2);
        assert_eq!(config.dock.bookmarks[0].desktop_id, "firefox.desktop");
        assert_eq!(config.dock.bookmarks[0].label, None);
        assert!(config.dock.bookmarks[0].exec_args.is_empty());
        assert_eq!(config.dock.bookmarks[1].desktop_id, "kitty.desktop");
    }

    #[test]
    fn test_dock_bookmarks_mixed_deserialize() {
        let raw = r#"
            [dock]
            bookmarks = [
                "firefox.desktop",
                { desktop_id = "kitty.desktop", exec_args = ["--single-instance"] }
            ]
        "#;
        let config: Config = toml::from_str(raw).expect("mixed dock bookmarks should deserialize");

        assert_eq!(config.dock.bookmarks.len(), 2);
        assert_eq!(config.dock.bookmarks[0].desktop_id, "firefox.desktop");
        assert!(config.dock.bookmarks[0].exec_args.is_empty());
        assert_eq!(config.dock.bookmarks[1].desktop_id, "kitty.desktop");
        assert_eq!(
            config.dock.bookmarks[1].exec_args,
            vec!["--single-instance".to_string()]
        );
    }

    #[test]
    fn test_dock_defaults_match_serde_defaults() {
        // `Config::init` seeds the config merge from `Config::default()` serialized
        // to TOML, so `DockConfig::default()` — not the `#[serde(default = ...)]`
        // functions — is what a config file without a `[dock] size` ends up with.
        let dock = DockConfig::default();
        assert_eq!(dock.size, default_dock_size());
        assert_eq!(dock.genie_scale, default_genie_scale());
        assert_eq!(dock.genie_span, default_genie_span());
        assert_eq!(dock.colorize_color, default_dock_colorize_color());
        assert_eq!(dock.colorize_intensity, default_dock_colorize_intensity());
        assert_eq!(dock.magnification, default_magnification());

        let merged =
            toml::Value::try_from(Config::default()).expect("default config is valid toml");
        let from_defaults: Config = merged.try_into().expect("default config round-trips");
        assert_eq!(from_defaults.dock.size, default_dock_size());
    }

    /// Exactly what [`save_dock_bookmarks`] writes, minus the filesystem.
    fn merge_dock_bookmarks(doc: &mut toml_edit::DocumentMut, bookmarks: &[DockBookmark]) {
        let value = toml::Value::try_from(SerializedBookmarks(bookmarks))
            .ok()
            .and_then(|value| file::to_edit_value(&value))
            .expect("bookmarks are valid toml");
        file::set_key(doc, "dock.bookmarks", value).expect("bookmarks are settable");
    }

    #[test]
    fn test_save_dock_config_keeps_hand_edited_keys() {
        let raw = "# hand written\n[dock]\nsize = 1.6\n# the minimise animation\ngenie_scale = 0.3\nautohide = false\n";
        let mut doc: toml_edit::DocumentMut = raw.parse().expect("config should parse");

        merge_dock_bookmarks(
            &mut doc,
            &[DockBookmark {
                desktop_id: "firefox.desktop".to_string(),
                label: None,
                exec_args: Vec::new(),
            }],
        );

        // The dock's own list is written…
        assert_eq!(
            file::get_key(&doc, "dock.bookmarks")
                .and_then(|v| v.as_array())
                .map(|b| b.len()),
            Some(1)
        );
        // …and nothing else in the file moves: not the keys the user set,
        assert_eq!(
            file::get_key(&doc, "dock.size").and_then(|v| v.as_float()),
            Some(1.6)
        );
        assert_eq!(
            file::get_key(&doc, "dock.genie_scale").and_then(|v| v.as_float()),
            Some(0.3)
        );
        assert_eq!(
            file::get_key(&doc, "dock.autohide").and_then(|v| v.as_bool()),
            Some(false)
        );
        // nor their comments.
        let out = doc.to_string();
        assert!(out.contains("# hand written"), "{out}");
        assert!(out.contains("# the minimise animation"), "{out}");
    }

    #[test]
    #[serial]
    fn test_saving_a_workspace_record_keeps_the_rest_of_the_file() {
        let env = ConfigEnv::new();
        let config_file = env.user_config(
            "# my desktop\nscreen_scale = 2.0\n\n[dock]\n# tuned by hand\ngenie_scale = 0.3\n",
        );

        save_workspace_entry(&workspace_name_key("eDP-1", 0), |entry| {
            entry.name = Some("Work".to_string());
            entry.tiling = true;
        });
        save_workspace_entry(&workspace_name_key("eDP-1", 1), |entry| {
            entry.name = Some("Mail".to_string());
        });

        let written = fs::read_to_string(&config_file).unwrap();
        assert!(written.contains("# my desktop"), "{written}");
        assert!(written.contains("# tuned by hand"), "{written}");
        assert!(written.contains("genie_scale = 0.3"), "{written}");
        assert!(
            written.contains("[workspaces.entries.\"eDP-1:0\"]"),
            "the record is written as its own section:\n{written}"
        );

        let config: Config = toml::from_str(&written).expect("the file stays parsable");
        let first = &config.workspaces.entries["eDP-1:0"];
        assert_eq!(first.name.as_deref(), Some("Work"));
        assert!(first.tiling);
        // Nothing unset is written: `tiling = false` and an absent gap say
        // exactly what leaving them out says.
        assert!(!written.contains("tiling = false"), "{written}");
        assert!(!written.contains("inner_gap"), "{written}");
        assert_eq!(config.workspaces.entries.len(), 2);

        // A second edit of the same workspace replaces its record rather than
        // accumulating beside it, and leaves the other workspace alone.
        save_workspace_entry(&workspace_name_key("eDP-1", 0), |entry| {
            entry.name = Some("Play".to_string());
            entry.tiling = false;
            entry.inner_gap = Some(0);
            entry.outer_gap = Some(0);
        });
        let written = fs::read_to_string(&config_file).unwrap();
        assert!(written.contains("# my desktop"), "{written}");
        let config: Config = toml::from_str(&written).expect("the file stays parsable");
        assert_eq!(config.workspaces.entries.len(), 2);
        assert_eq!(
            config.workspaces.entries["eDP-1:0"],
            WorkspaceEntry {
                name: Some("Play".to_string()),
                tiling: false,
                inner_gap: Some(0),
                outer_gap: Some(0),
                background: None,
            }
        );
        assert_eq!(
            config.workspaces.entries["eDP-1:1"].name.as_deref(),
            Some("Mail")
        );
    }

    /// A workspace whose last setting is cleared loses its record rather than
    /// leaving an empty table behind.
    #[test]
    fn an_emptied_workspace_record_is_removed() {
        let mut doc: toml_edit::DocumentMut = "".parse().unwrap();
        edit_workspace_entry(&mut doc, "eDP-1:0", |entry| {
            entry.name = Some("Work".to_string())
        })
        .unwrap();
        edit_workspace_entry(&mut doc, "eDP-1:0", |entry| entry.name = None).unwrap();

        let written = doc.to_string();
        assert!(!written.contains("eDP-1:0"), "{written}");
        let config: Config = toml::from_str(&written).expect("the file stays parsable");
        assert!(config.workspaces.entries.is_empty());
    }

    /// The two tables that came before the record are still read, and folded
    /// into it — a config written by an older Otto keeps working.
    #[test]
    fn legacy_names_and_gaps_fold_into_the_record() {
        let raw = r#"
[workspaces.names]
"eDP-1:0" = "Work"
"eDP-1:1" = "Mail"

[workspaces.gaps."eDP-1:0"]
inner = 0
outer = 4
"#;
        let config: Config = toml::from_str(raw).expect("a legacy file still parses");
        assert_eq!(
            config.workspaces.entries["eDP-1:0"],
            WorkspaceEntry {
                name: Some("Work".to_string()),
                tiling: false,
                inner_gap: Some(0),
                outer_gap: Some(4),
                background: None,
            }
        );
        assert_eq!(
            config.workspaces.entries["eDP-1:1"].name.as_deref(),
            Some("Mail")
        );
    }

    /// Where a file carries both shapes — written by a newer Otto, then edited
    /// by an older one — the record wins and the legacy table only fills gaps.
    #[test]
    fn the_record_wins_over_the_legacy_tables() {
        let raw = r#"
[workspaces.names]
"eDP-1:0" = "Old"
"eDP-1:1" = "Only in names"

[workspaces.entries."eDP-1:0"]
name = "New"
tiling = true
"#;
        let config: Config = toml::from_str(raw).expect("both shapes parse together");
        assert_eq!(
            config.workspaces.entries["eDP-1:0"].name.as_deref(),
            Some("New")
        );
        assert!(config.workspaces.entries["eDP-1:0"].tiling);
        assert_eq!(
            config.workspaces.entries["eDP-1:1"].name.as_deref(),
            Some("Only in names")
        );
    }

    /// Writing drops the legacy tables from the file: the fold happens once,
    /// on the next rewrite of the section, and the file then has one shape.
    #[test]
    fn writing_a_record_drops_the_legacy_tables() {
        let raw = "# mine\n[workspaces]\nswitch_duration = 0.5\n\n                   [workspaces.names]\n\"eDP-1:0\" = \"Work\"\n\n                   [workspaces.gaps.\"eDP-1:0\"]\ninner = 0\nouter = 4\n";
        let mut doc: toml_edit::DocumentMut = raw.parse().unwrap();
        edit_workspace_entry(&mut doc, "eDP-1:0", |entry| entry.tiling = true).unwrap();

        let written = doc.to_string();
        assert!(!written.contains("workspaces.names"), "{written}");
        assert!(!written.contains("workspaces.gaps"), "{written}");
        assert!(written.contains("# mine"), "{written}");

        // And nothing was lost on the way: the name and the gaps the legacy
        // tables held are now fields of the record.
        let config: Config = toml::from_str(&written).expect("the file stays parsable");
        assert_eq!(
            config.workspaces.entries["eDP-1:0"],
            WorkspaceEntry {
                name: Some("Work".to_string()),
                tiling: true,
                inner_gap: Some(0),
                outer_gap: Some(4),
                background: None,
            }
        );
        assert_eq!(config.workspaces.switch_duration, 0.5);
    }

    #[test]
    #[serial]
    fn test_persist_and_forget_touch_only_one_key() {
        let env = ConfigEnv::new();
        let config_file = env.user_config(
            "# my desktop\nscreen_scale = 2.0\n\n[dock]\n# tuned by hand\ngenie_scale = 0.3\n",
        );

        persist_key("dock.size", &toml::Value::Float(1.25)).expect("size should persist");
        let written = fs::read_to_string(&config_file).unwrap();
        assert!(written.contains("size = 1.25"), "{written}");
        assert!(written.contains("# my desktop"), "{written}");
        assert!(written.contains("# tuned by hand"), "{written}");
        assert!(written.contains("genie_scale = 0.3"), "{written}");
        assert!(stored_key("dock.size").is_some());

        // Resetting takes the key back out, and nothing else with it.
        forget_key("dock.size").expect("size should be forgettable");
        let written = fs::read_to_string(&config_file).unwrap();
        assert!(!written.contains("size = 1.25"), "{written}");
        assert!(written.contains("genie_scale = 0.3"), "{written}");
        assert!(stored_key("dock.size").is_none());

        // …and once the last dock key goes, so does the empty `[dock]` table.
        forget_key("dock.genie_scale").expect("genie_scale should be forgettable");
        let written = fs::read_to_string(&config_file).unwrap();
        assert!(!written.contains("[dock]"), "{written}");
        assert!(written.contains("screen_scale = 2.0"), "{written}");

        // Forgetting a key that was never written is not an error.
        forget_key("dock.autohide").expect("an absent key resets cleanly");
    }

    #[test]
    fn test_dock_position_round_trip() {
        let config: Config = toml::from_str(
            r#"
            [dock]
            position = "left"
        "#,
        )
        .expect("dock position should deserialize");
        assert_eq!(config.dock.position, DockPosition::Left);
        assert!(config.dock.position.is_vertical());

        // Absent means bottom, and the dock writes its own choice back.
        let default: Config = toml::from_str("[dock]\n").expect("empty dock table should parse");
        assert_eq!(default.dock.position, DockPosition::Bottom);

        let mut doc: toml_edit::DocumentMut = "[dock]\n".parse().expect("config should parse");
        let value = toml::Value::try_from(DockPosition::Right)
            .ok()
            .and_then(|value| file::to_edit_value(&value))
            .expect("a dock position is valid toml");
        file::set_key(&mut doc, "dock.position", value).expect("position is settable");
        assert_eq!(
            file::get_key(&doc, "dock.position").and_then(|v| v.as_str()),
            Some("right")
        );
    }

    /// The whole `[dock]` table exactly as an affected build serialized it.
    fn materialized_dock_table(overrides: &[(&str, &str)]) -> String {
        let mut keys: Vec<(&str, String)> = vec![
            ("size", "1.0".to_string()),
            ("genie_scale", "0.5".to_string()),
            ("genie_span", "10.0".to_string()),
            ("colorize_icons", "false".to_string()),
            ("colorize_color", "\"#ffffff\"".to_string()),
            ("colorize_intensity", "1.0".to_string()),
            ("autohide", "false".to_string()),
            ("magnification", "true".to_string()),
            ("bookmarks", "[]".to_string()),
        ];
        for (key, value) in overrides {
            match keys.iter_mut().find(|(name, _)| name == key) {
                Some(entry) => entry.1 = (*value).to_string(),
                None => keys.push((key, (*value).to_string())),
            }
        }
        let body: String = keys
            .iter()
            .map(|(key, value)| format!("{key} = {value}\n"))
            .collect();
        format!("[dock]\n{body}")
    }

    #[test]
    fn test_reports_the_materialized_table_old_builds_wrote() {
        let doc: toml::Value =
            toml::from_str(&materialized_dock_table(&[])).expect("config should parse");
        let reported = materialized_dock_keys(&doc);

        // Every key those builds copied in with no intent behind it.
        assert_eq!(
            reported,
            vec![
                "size",
                "genie_scale",
                "genie_span",
                "colorize_icons",
                "colorize_color",
                "colorize_intensity"
            ]
        );
    }

    #[test]
    fn test_reports_the_zeroed_defaults_old_builds_wrote() {
        // What an old build left when the derived `Default` zeroed the colours,
        // with `genie_*` copied from a real config.
        let raw = materialized_dock_table(&[
            ("genie_scale", "0.3"),
            ("genie_span", "23.0"),
            ("colorize_color", "\"\""),
            ("colorize_intensity", "0.0"),
        ]);
        let doc: toml::Value = toml::from_str(&raw).expect("config should parse");
        let reported = materialized_dock_keys(&doc);

        assert!(reported.contains(&"size"));
        assert!(reported.contains(&"colorize_color"));
        assert!(reported.contains(&"colorize_intensity"));
        // A value that is neither the default nor a zero could have been chosen.
        assert!(!reported.contains(&"genie_span"));
    }

    #[test]
    fn test_reports_defaults_written_as_integers() {
        let raw = materialized_dock_table(&[
            ("size", "1"),
            ("genie_span", "10"),
            ("colorize_intensity", "1"),
        ]);
        let doc: toml::Value = toml::from_str(&raw).expect("config should parse");

        assert_eq!(materialized_dock_keys(&doc).len(), 6);
    }

    #[test]
    fn test_reports_nothing_for_a_partial_dock_table() {
        // Nothing but the intact machine-written table qualifies: a table
        // missing a key is somebody's own config, even where a value happens to
        // equal the default.
        let raw = format!(
            "[dock]\nsize = 1.0\ngenie_scale = {}\n",
            default_genie_scale()
        );
        let doc: toml::Value = toml::from_str(&raw).expect("config should parse");

        assert!(materialized_dock_keys(&doc).is_empty());
    }

    #[test]
    fn test_reports_nothing_when_the_table_carries_a_newer_key() {
        // `position` postdates the affected builds, so a table holding one was
        // written after them — by a human, or by a build that no longer
        // materialises anything.
        let raw = materialized_dock_table(&[("position", "\"left\"")]);
        let doc: toml::Value = toml::from_str(&raw).expect("config should parse");

        assert!(materialized_dock_keys(&doc).is_empty());
    }

    #[test]
    fn test_reporting_never_touches_the_user_config() {
        // The regression this migration used to be: a hand-written config that
        // pins several defaults on purpose lost them, and lost its comments with
        // them. Detection may fire; the file must come back byte for byte.
        let dir = std::env::temp_dir().join("otto-config-report-test");
        std::fs::create_dir_all(&dir).expect("temp dir is creatable");
        let path = dir.join("config.toml");
        let raw = r##"# my carefully maintained otto config
[dock]
size = 1.0                 # the default size, pinned on purpose
genie_scale = 0.5
genie_span = 10.0
colorize_icons = false
colorize_color = "#ffffff" # white icons
colorize_intensity = 1.0   # full strength
autohide = false
magnification = true
bookmarks = []
"##;
        std::fs::write(&path, raw).expect("test config is writable");

        report_materialized_dock_keys_in_file(&path);

        assert_eq!(
            std::fs::read_to_string(&path).expect("test config is readable"),
            raw
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_dock_bookmarks_compact_serialize() {
        let dock = DockConfig {
            bookmarks: vec![
                DockBookmark {
                    desktop_id: "firefox.desktop".to_string(),
                    label: None,
                    exec_args: Vec::new(),
                },
                DockBookmark {
                    desktop_id: "kitty.desktop".to_string(),
                    label: None,
                    exec_args: Vec::new(),
                },
            ],
            ..DockConfig::default()
        };
        let value = toml::Value::try_from(dock).expect("dock config should serialize");
        let bookmarks = value
            .get("bookmarks")
            .and_then(toml::Value::as_array)
            .expect("bookmarks should be serialized as array");

        assert_eq!(bookmarks.len(), 2);
        assert_eq!(bookmarks[0].as_str(), Some("firefox.desktop"));
        assert_eq!(bookmarks[1].as_str(), Some("kitty.desktop"));
    }

    #[test]
    fn test_dock_bookmarks_detailed_serialize_when_needed() {
        let dock = DockConfig {
            bookmarks: vec![DockBookmark {
                desktop_id: "kitty.desktop".to_string(),
                label: None,
                exec_args: vec!["--single-instance".to_string()],
            }],
            ..DockConfig::default()
        };
        let value = toml::Value::try_from(dock).expect("dock config should serialize");
        let bookmarks = value
            .get("bookmarks")
            .and_then(toml::Value::as_array)
            .expect("bookmarks should be serialized as array");
        let first = bookmarks[0]
            .as_table()
            .expect("bookmark should serialize as detailed table when args exist");

        assert_eq!(
            first.get("desktop_id").and_then(toml::Value::as_str),
            Some("kitty.desktop")
        );
        assert_eq!(
            first
                .get("exec_args")
                .and_then(toml::Value::as_array)
                .map(|arr| arr.len()),
            Some(1)
        );
    }

    #[test]
    #[serial]
    fn test_backend_override_candidates() {
        let winit = backend_override_candidates("winit");
        assert_eq!(winit, vec!["otto_config.winit.toml"]);

        let udev = backend_override_candidates("tty-udev");
        assert_eq!(
            udev,
            vec!["otto_config.tty-udev.toml", "otto_config.udev.toml"]
        );

        let x11 = backend_override_candidates("x11");
        assert_eq!(x11, vec!["otto_config.x11.toml", "otto_config.udev.toml"]);

        let custom = backend_override_candidates("custom");
        assert_eq!(custom, vec!["otto_config.custom.toml"]);
    }

    #[test]
    fn scroll_speed_clamps_negatives_and_defaults_to_one() {
        for (raw, want) in [("-2.5", 0.0), ("0.0", 0.0), ("2.5", 2.5)] {
            let config: Config = toml::from_str(&format!("[input]\nscroll_speed = {raw}\n"))
                .expect("Config should deserialize");
            assert_eq!(config.input.scroll_speed, want, "scroll_speed = {raw}");
        }
        let config: Config = toml::from_str("[input]\n").expect("empty input table");
        assert_eq!(config.input.scroll_speed, 1.0);
    }

    #[test]
    fn test_exec_once_deserialization() {
        let toml_str = r#"
            [[exec_once]]
            cmd = "waybar"

            [[exec_once]]
            cmd = "swaybg"
            args = ["-i", "/path/to/wallpaper.png"]
        "#;

        let config: Config = toml::from_str(toml_str).expect("Config should deserialize");
        assert_eq!(config.exec_once.len(), 2);
        assert_eq!(config.exec_once[0].cmd, "waybar");
        assert!(
            config.exec_once[0].args.is_empty(),
            "args should default to empty"
        );
        assert_eq!(config.exec_once[1].cmd, "swaybg");
        assert_eq!(
            config.exec_once[1].args,
            vec!["-i", "/path/to/wallpaper.png"]
        );
    }

    #[test]
    fn exec_once_entries_are_enabled_unless_they_say_not() {
        let toml_str = r#"
            [[exec_once]]
            cmd = "otto-bar"

            [[exec_once]]
            cmd = "otto-stash"
            enabled = false
        "#;
        let config: Config = toml::from_str(toml_str).expect("Config should deserialize");
        assert!(config.exec_once[0].enabled);
        assert!(!config.exec_once[1].enabled);
    }

    #[test]
    fn test_exec_once_defaults_to_empty() {
        let config = Config::default();
        assert!(
            config.exec_once.is_empty(),
            "exec_once should default to empty"
        );
    }

    /// The wallpaper layout keys read into a layout; a typo in the mode is
    /// `fill`, and numbers out of range are pulled back in, rather than the
    /// whole file being rejected.
    #[test]
    fn wallpaper_layout_reads_and_sanitises() {
        use otto_kit::wallpaper::{Layout, Mode};
        let config: Config = toml::from_str(
            "background_mode = \"fit\"\nbackground_position_x = 0.25\nbackground_position_y = 0.0\nbackground_zoom = 2.0\n",
        )
        .unwrap();
        assert_eq!(
            config.wallpaper_layout(),
            Layout {
                mode: Mode::Fit,
                position: (0.25, 0.0),
                zoom: 2.0,
            }
        );
        let config: Config = toml::from_str(
            "background_mode = \"zoomed\"\nbackground_position_x = 4.0\nbackground_zoom = 0.1\n",
        )
        .unwrap();
        let layout = config.wallpaper_layout();
        assert_eq!(layout.mode, Mode::Fill);
        assert_eq!(layout.position, (1.0, 0.5));
        assert_eq!(layout.zoom, 1.0);
        // Unset, it is today's behaviour: filled and centred.
        assert_eq!(Config::default().wallpaper_layout(), Layout::default());
    }

    /// The example config is what the packages install as
    /// `/etc/otto/config.toml`, so it is the default a fresh install runs
    /// with. It has to parse, and it has to bring up the desktop the user
    /// guide describes — every binding in it resolves, the bar and the
    /// island start, and the dock is not empty.
    #[test]
    fn shipped_example_config_is_a_usable_default() {
        let toml_str = include_str!("../../otto_config.example.toml");
        let mut config: Config = toml::from_str(toml_str).expect("example config deserializes");
        config.rebuild_shortcut_bindings();

        let started: Vec<&str> = config.exec_once.iter().map(|e| e.cmd.as_str()).collect();
        assert!(started.contains(&"otto-bar"), "the top bar autostarts");
        assert!(
            started.contains(&"otto-islands"),
            "the dynamic island autostarts"
        );
        assert!(started.contains(&"otto-stash"), "the stash autostarts");
        assert!(started.contains(&"otto-dictate"), "dictation autostarts");
        assert!(
            started.contains(&"otto-canvas"),
            "the side canvas sample autostarts"
        );

        assert!(!config.dock.bookmarks.is_empty(), "the dock has bookmarks");
        assert!(
            config.displays.named.is_empty() && config.displays.generic.is_empty(),
            "no display profile forces a mode or a position on unknown hardware"
        );

        // Every binding in the file resolved: a skipped one only warns.
        assert_eq!(
            config.shortcut_bindings().len(),
            config.keyboard_shortcuts.len(),
            "every shipped shortcut parses"
        );
        assert!(
            !config.shortcut_bindings().iter().any(|b| matches!(
                b.action,
                shortcuts::ShortcutAction::Builtin(shortcuts::BuiltinAction::Quit)
            )),
            "quitting rides on the always-on keys, not a shipped binding"
        );
    }
}

#[cfg(test)]
mod lock_tests {
    use super::*;

    fn layer(text: &str) -> toml::Value {
        toml::from_str(text).expect("test layer parses")
    }

    fn merged(layers: &[(&str, bool)]) -> (toml::Value, Vec<bool>) {
        let mut merged = toml::Value::try_from(Config::default()).expect("default is toml");
        let mut locks = Vec::new();
        let stray = layers
            .iter()
            .map(|(text, system)| merge_layer(&mut merged, layer(text), *system, &mut locks))
            .collect();
        (merged, stray)
    }

    #[test]
    fn a_locked_key_keeps_the_system_value() {
        let (merged, stray) = merged(&[
            (
                "locked = [\"dock.size\"]\n[dock]\nsize = 1.5\nautohide = false\n",
                true,
            ),
            ("[dock]\nsize = 2.0\nautohide = true\n", false),
        ]);
        assert_eq!(stray, [false, false]);
        assert_eq!(merged["dock"]["size"].as_float(), Some(1.5));
        // A key the system does not lock is still the user's.
        assert_eq!(merged["dock"]["autohide"].as_bool(), Some(true));
        // `locked` itself never reaches the configuration.
        assert!(merged.get(LOCKED_KEY).is_none());
    }

    #[test]
    fn locked_outside_the_system_layer_is_ignored() {
        let (merged, stray) = merged(&[
            ("[dock]\nsize = 1.5\n", true),
            ("locked = [\"dock.size\"]\n[dock]\nsize = 2.0\n", false),
            ("[dock]\nsize = 0.75\n", false),
        ]);
        assert_eq!(stray, [false, true, false]);
        assert_eq!(merged["dock"]["size"].as_float(), Some(0.75));
        assert!(merged.get(LOCKED_KEY).is_none());
    }

    #[test]
    fn a_lock_with_no_system_value_drops_the_user_value() {
        let (merged, _) = merged(&[
            ("locked = [\"dock.autohide\"]\n", true),
            ("[dock]\nautohide = true\n", false),
        ]);
        assert_eq!(
            merged["dock"]["autohide"].as_bool(),
            Some(Config::default().dock.autohide)
        );
    }

    #[test]
    fn the_merged_layers_still_make_a_config() {
        let (merged, _) = merged(&[
            ("locked = [\"dock.size\", 3]\n[dock]\nsize = 1.5\n", true),
            ("locked = []\n[dock]\nsize = 2.0\n", false),
        ]);
        let config: Config = merged.try_into().expect("locks do not break the config");
        assert_eq!(config.dock.size, 1.5);
    }

    #[test]
    fn locks_are_read_from_the_system_document() {
        let doc = layer("locked = [\"dock.size\", 7, \"lock.on_suspend\"]\n");
        assert_eq!(locks_in(&doc), ["dock.size", "lock.on_suspend"]);
        assert!(locks_in(&layer("[dock]\nsize = 1.0\n")).is_empty());
    }
}
