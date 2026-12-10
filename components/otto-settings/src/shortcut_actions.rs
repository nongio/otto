//! What each shortcut action is called and which group it is listed under.
//!
//! The one place that knows how an action reads to a person. The compositor
//! describes a binding's action as one line of text
//! (`describe_action` in `src/config/shortcuts.rs` at the repository root):
//! a builtin's name (`TileWindowLeft`), a builtin with its index
//! (`Workspace 2`), a command (`run otto-stash add`) or a default app
//! (`open browser`). [`describe`] turns that line into a label and a group.
//!
//! Labels are Fluent keys rather than text, so this table holds no language
//! and could move to a crate the compositor also reads without change.

// Rust guideline compliant 2026-02-21

/// The groups the shortcut table lists actions under, in the order shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    Launch,
    Windows,
    /// The tiling layout's commands: they act on a tiling workspace.
    Tiling,
    Apps,
    Workspaces,
    Capture,
    Media,
    System,
    /// Shortcuts added in the table, whatever they do.
    Custom,
}

impl Group {
    /// Every group, in the order the table lists them.
    pub const ALL: [Group; 9] = [
        Group::Launch,
        Group::Windows,
        Group::Tiling,
        Group::Apps,
        Group::Workspaces,
        Group::Capture,
        Group::Media,
        Group::System,
        Group::Custom,
    ];

    /// The Solar glyph the group is listed with, and the sidebar glyph
    /// drawn where the set is not installed.
    pub fn icon(self) -> (&'static str, &'static str) {
        match self {
            Group::Launch => ("otto-pane-search-symbolic", "search"),
            // Windows takes a single window's frame; Tiling the grid the
            // Settings sidebar's Tiling pane is listed with.
            Group::Windows => ("zoom-fit-best-symbolic", "tiling"),
            Group::Tiling => ("otto-pane-tiling-symbolic", "tiling"),
            Group::Apps => ("otto-view-grid-symbolic", "dock"),
            Group::Workspaces => ("otto-view-columns-symbolic", "monitor"),
            Group::Capture => ("otto-pane-microphone-symbolic", "microphone"),
            Group::Media => ("otto-pane-sound-symbolic", "sound"),
            Group::System => ("otto-pane-settings-symbolic", "settings"),
            Group::Custom => ("otto-pen-symbolic", "keyboard"),
        }
    }

    /// The group's title.
    pub fn label(self) -> &'static str {
        match self {
            Group::Launch => otto_kit::t!("settings-shortcuts-group-launch"),
            Group::Windows => otto_kit::t!("settings-shortcuts-group-windows"),
            Group::Tiling => otto_kit::t!("settings-shortcuts-group-tiling"),
            Group::Apps => otto_kit::t!("settings-shortcuts-group-apps"),
            Group::Workspaces => otto_kit::t!("settings-shortcuts-group-workspaces"),
            Group::Capture => otto_kit::t!("settings-shortcuts-group-capture"),
            Group::Media => otto_kit::t!("settings-shortcuts-group-media"),
            Group::System => otto_kit::t!("settings-shortcuts-group-system"),
            Group::Custom => otto_kit::t!("settings-shortcuts-group-custom"),
        }
    }
}

/// A builtin action: the name the config writes, the Fluent key of its
/// label, its group, and a sentence for the ones whose label needs one.
#[derive(Debug, Clone, Copy)]
pub struct Builtin {
    pub name: &'static str,
    pub label: &'static str,
    pub group: Group,
    pub description: Option<&'static str>,
}

const fn builtin(name: &'static str, label: &'static str, group: Group) -> Builtin {
    Builtin {
        name,
        label,
        group,
        description: None,
    }
}

const fn explained(
    name: &'static str,
    label: &'static str,
    group: Group,
    description: &'static str,
) -> Builtin {
    Builtin {
        name,
        label,
        group,
        description: Some(description),
    }
}

/// Every builtin that takes no index, as `parse_builtin` in
/// `src/config/shortcuts.rs` accepts it. A name missing here still shows, by
/// its own name, under System.
pub const BUILTINS: &[Builtin] = &[
    builtin(
        "CanvasToggle",
        "settings-shortcut-canvas-toggle",
        Group::Launch,
    ),
    builtin(
        "CloseWindow",
        "settings-shortcut-close-window",
        Group::Windows,
    ),
    builtin(
        "ToggleMaximizeWindow",
        "settings-shortcut-maximize-window",
        Group::Windows,
    ),
    builtin(
        "TileWindowLeft",
        "settings-shortcut-tile-left",
        Group::Windows,
    ),
    builtin(
        "TileWindowRight",
        "settings-shortcut-tile-right",
        Group::Windows,
    ),
    builtin(
        "TilingToggle",
        "settings-shortcut-tiling-toggle",
        Group::Tiling,
    ),
    builtin("FocusLeft", "settings-shortcut-focus-left", Group::Tiling),
    builtin("FocusRight", "settings-shortcut-focus-right", Group::Tiling),
    builtin("FocusUp", "settings-shortcut-focus-up", Group::Tiling),
    builtin("FocusDown", "settings-shortcut-focus-down", Group::Tiling),
    builtin(
        "MoveContainerLeft",
        "settings-shortcut-move-left",
        Group::Tiling,
    ),
    builtin(
        "MoveContainerRight",
        "settings-shortcut-move-right",
        Group::Tiling,
    ),
    builtin(
        "MoveContainerUp",
        "settings-shortcut-move-up",
        Group::Tiling,
    ),
    builtin(
        "MoveContainerDown",
        "settings-shortcut-move-down",
        Group::Tiling,
    ),
    builtin(
        "SplitHorizontal",
        "settings-shortcut-split-horizontal",
        Group::Tiling,
    ),
    builtin(
        "SplitVertical",
        "settings-shortcut-split-vertical",
        Group::Tiling,
    ),
    builtin(
        "ResizeGrowWidth",
        "settings-shortcut-grow-width",
        Group::Tiling,
    ),
    builtin(
        "ResizeShrinkWidth",
        "settings-shortcut-shrink-width",
        Group::Tiling,
    ),
    builtin(
        "ResizeGrowHeight",
        "settings-shortcut-grow-height",
        Group::Tiling,
    ),
    builtin(
        "ResizeShrinkHeight",
        "settings-shortcut-shrink-height",
        Group::Tiling,
    ),
    builtin(
        "EqualizeContainer",
        "settings-shortcut-equalize",
        Group::Tiling,
    ),
    builtin(
        "FloatingToggle",
        "settings-shortcut-floating-toggle",
        Group::Tiling,
    ),
    explained(
        "FocusModeToggle",
        "settings-shortcut-focus-mode-toggle",
        Group::Tiling,
        "settings-shortcut-focus-mode-toggle-detail",
    ),
    builtin(
        "ApplicationSwitchNext",
        "settings-shortcut-next-app",
        Group::Apps,
    ),
    builtin(
        "ApplicationSwitchPrev",
        "settings-shortcut-previous-app",
        Group::Apps,
    ),
    builtin(
        "ApplicationSwitchNextWindow",
        "settings-shortcut-next-window",
        Group::Apps,
    ),
    explained(
        "ApplicationSwitchQuit",
        "settings-shortcut-quit-app",
        Group::Apps,
        "settings-shortcut-quit-app-detail",
    ),
    builtin(
        "ExposeShowAll",
        "settings-shortcut-show-all",
        Group::Workspaces,
    ),
    builtin(
        "ExposeShowDesktop",
        "settings-shortcut-show-desktop",
        Group::Workspaces,
    ),
    builtin(
        "BrightnessUp",
        "settings-shortcut-brightness-up",
        Group::Media,
    ),
    builtin(
        "BrightnessDown",
        "settings-shortcut-brightness-down",
        Group::Media,
    ),
    builtin("VolumeUp", "settings-shortcut-volume-up", Group::Media),
    builtin("VolumeDown", "settings-shortcut-volume-down", Group::Media),
    builtin("VolumeMute", "settings-shortcut-mute", Group::Media),
    builtin(
        "MediaPlayPause",
        "settings-shortcut-play-pause",
        Group::Media,
    ),
    builtin("MediaNext", "settings-shortcut-next-track", Group::Media),
    builtin(
        "MediaPrev",
        "settings-shortcut-previous-track",
        Group::Media,
    ),
    builtin("MediaStop", "settings-shortcut-stop", Group::Media),
    builtin("Quit", "settings-shortcut-quit", Group::System),
    builtin("LockSession", "settings-shortcut-lock", Group::System),
    builtin("ScaleUp", "settings-shortcut-scale-up", Group::System),
    builtin("ScaleDown", "settings-shortcut-scale-down", Group::System),
    builtin("RotateOutput", "settings-shortcut-rotate", Group::System),
    explained(
        "ToggleDecorations",
        "settings-shortcut-decorations",
        Group::System,
        "settings-shortcut-decorations-detail",
    ),
    builtin(
        "SceneSnapshot",
        "settings-shortcut-scene-snapshot",
        Group::System,
    ),
    builtin(
        "SkpSnapshot",
        "settings-shortcut-skp-snapshot",
        Group::System,
    ),
];

/// Otto's own helpers bound in the shipped config, by command line.
const COMMANDS: &[(&str, &str, Group)] = &[
    ("otto-launcher", "settings-shortcut-launcher", Group::Launch),
    (
        "otto-launcher --windows",
        "settings-shortcut-find-window",
        Group::Launch,
    ),
    ("otto-emoji", "settings-shortcut-emoji", Group::Launch),
    (
        "otto-stash add",
        "settings-shortcut-stash-add",
        Group::Capture,
    ),
    (
        "otto-stash add-region",
        "settings-shortcut-stash-region",
        Group::Capture,
    ),
    (
        "otto-stash send",
        "settings-shortcut-stash-send",
        Group::Capture,
    ),
    (
        "otto-stash cancel",
        "settings-shortcut-stash-cancel",
        Group::Capture,
    ),
    (
        "otto-dictate toggle",
        "settings-shortcut-dictate",
        Group::Capture,
    ),
    (
        "otto-dictate ask",
        "settings-shortcut-dictate-ask",
        Group::Capture,
    ),
];

/// Default-app roles with a label of their own.
const ROLES: &[(&str, &str)] = &[
    ("terminal", "settings-shortcut-open-terminal"),
    ("shell", "settings-shortcut-open-terminal"),
    ("browser", "settings-shortcut-open-browser"),
    ("file_manager", "settings-shortcut-open-files"),
    ("files", "settings-shortcut-open-files"),
];

/// The builtin named `name`, if it takes no index.
pub fn builtin_named(name: &str) -> Option<&'static Builtin> {
    BUILTINS.iter().find(|b| b.name == name)
}

/// How an action reads: its label, its group, the sentence that goes with
/// it where it has one, and for a command no registry entry names, the
/// command itself, shown under the label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Described {
    pub label: String,
    pub group: Group,
    pub description: Option<&'static str>,
    pub detail: Option<String>,
}

/// A command line with its program cut to its basename and its spaces
/// evened out, as the registry compares them: `/usr/bin/otto-stash  add` is
/// `otto-stash add`.
fn normalized(command: &str) -> String {
    let mut words = command.split_whitespace();
    let program = words.next().unwrap_or("");
    let program = program.rsplit('/').next().unwrap_or(program);
    std::iter::once(program)
        .chain(words)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The command a `run` line runs or the app an `open` line opens, as the
/// config writes it.
pub fn command_of(action: &str) -> Option<String> {
    action
        .strip_prefix("run ")
        .or_else(|| action.strip_prefix("open "))
        .map(|rest| rest.trim().to_string())
}

/// The display name of the app a `run` or `open` line starts, from its
/// desktop entry, for a line the registry does not name. Reads desktop
/// entries (cached by the kit), so call it where a line is made, not while
/// drawing.
pub fn app_name(action: &str) -> Option<String> {
    if let Some(command) = action.strip_prefix("run ") {
        let command = normalized(command);
        if COMMANDS.iter().any(|(line, ..)| *line == command) {
            return None;
        }
        let program = command.split(' ').next()?;
        return otto_kit::desktop_entry::lookup_app_by_binary(program).map(|app| app.name);
    }
    let app = action.strip_prefix("open ")?.trim();
    if ROLES.iter().any(|(role, _)| *role == app) {
        return None;
    }
    otto_kit::desktop_entry::lookup_app(app.trim_end_matches(".desktop")).map(|app| app.name)
}

/// An action line, as the compositor describes it, made readable.
#[cfg(test)]
pub fn describe(action: &str) -> Described {
    describe_with_app(action, None)
}

/// [`describe`], with the name of the app a command line starts, from
/// [`app_name`]: such a line reads "Open <app>". A command line neither the
/// registry nor a desktop entry names reads "Run <program and arguments>".
/// Both are listed under Custom, with the command under the label.
pub fn describe_with_app(action: &str, app: Option<&str>) -> Described {
    let plain = |label: String, group| Described {
        label,
        group,
        description: None,
        detail: None,
    };
    let custom = |label: String| Described {
        label,
        group: Group::Custom,
        description: None,
        detail: command_of(action),
    };
    if let Some(b) = builtin_named(action) {
        return Described {
            label: otto_kit::t!(b.label).to_string(),
            group: b.group,
            description: b.description.map(|key| otto_kit::t!(key)),
            detail: None,
        };
    }
    if let Some(command) = action.strip_prefix("run ") {
        let command = normalized(command);
        return match (COMMANDS.iter().find(|(line, ..)| *line == command), app) {
            (Some((_, key, group)), _) => plain(otto_kit::t!(*key).to_string(), *group),
            (None, Some(app)) => custom(otto_kit::t_owned!("settings-shortcut-open", app = app)),
            (None, None) => custom(otto_kit::t_owned!(
                "settings-shortcut-run",
                command = command
            )),
        };
    }
    if let Some(role) = action.strip_prefix("open ") {
        let role = role.trim();
        return match ROLES.iter().find(|(name, _)| *name == role) {
            Some((_, key)) => plain(otto_kit::t!(*key).to_string(), Group::Launch),
            None => custom(otto_kit::t_owned!(
                "settings-shortcut-open",
                app = app.unwrap_or(role.trim_end_matches(".desktop"))
            )),
        };
    }
    // An index in the config counts from zero; people count from one.
    if let Some((name, index)) = action.split_once(' ') {
        if let Ok(index) = index.trim().parse::<usize>() {
            let number = index + 1;
            match name {
                "Workspace" => {
                    return plain(
                        otto_kit::t_owned!("settings-shortcut-workspace", number = number),
                        Group::Workspaces,
                    )
                }
                "Screen" => {
                    return plain(
                        otto_kit::t_owned!("settings-shortcut-screen", number = number),
                        Group::System,
                    )
                }
                _ => {}
            }
        }
    }
    plain(action.to_string(), Group::System)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_is_listed_once() {
        for (i, a) in BUILTINS.iter().enumerate() {
            assert!(
                BUILTINS[i + 1..].iter().all(|b| b.name != a.name),
                "{} is listed twice",
                a.name
            );
        }
    }

    #[test]
    fn each_form_of_action_finds_its_group() {
        assert_eq!(describe("TileWindowLeft").group, Group::Windows);
        // The tiling layout's commands have a group of their own; the
        // floating window's snaps stay in Windows.
        for name in [
            "TilingToggle",
            "FocusLeft",
            "MoveContainerUp",
            "ResizeGrowWidth",
            "FloatingToggle",
        ] {
            assert_eq!(describe(name).group, Group::Tiling, "{name}");
        }
        assert_eq!(describe("ToggleMaximizeWindow").group, Group::Windows);
        assert_eq!(describe("Workspace 0").group, Group::Workspaces);
        assert!(describe("Workspace 0").label.contains('1'));
        assert_eq!(describe("run otto-stash add").group, Group::Capture);
        assert_eq!(
            describe("run /usr/bin/otto-stash add").group,
            Group::Capture
        );
        let kitty = describe("run /usr/bin/kitty --single-instance");
        assert_eq!(kitty.group, Group::Custom);
        assert!(kitty.label.contains("kitty --single-instance"));
        assert!(!kitty.label.contains("/usr/bin"));
        assert_eq!(
            kitty.detail.as_deref(),
            Some("/usr/bin/kitty --single-instance")
        );
        let named = describe_with_app("run kitty", Some("Kitty"));
        assert_eq!(
            named.label,
            describe_with_app("open kitty.desktop", Some("Kitty")).label
        );
        assert!(named.label.contains("Kitty"));
        assert_eq!(describe("open terminal").group, Group::Launch);
        assert_eq!(describe("SomethingNew").label, "SomethingNew");
        assert_eq!(describe("SomethingNew").group, Group::System);
    }

    #[test]
    fn a_builtin_reads_as_words_not_its_name() {
        assert_ne!(describe("TileWindowLeft").label, "TileWindowLeft");
        assert!(describe("ToggleDecorations").description.is_some());
    }
}
