//! The keyboard pane.
//!
//! Rows carrying an `id` are bound to `org.otto.Settings`. The shortcuts are
//! a table on a sheet of their own: every binding the compositor has in
//! force, grouped by what it does, with a search field, a key pill per line
//! that records new keys, and a line filled in place that adds one.
//! Bindings are read from the compositor once at startup and edited here;
//! they are a keyed collection, which the settings contract has no
//! identifier for, so nothing is written back.

// Rust guideline compliant 2026-02-21

use std::sync::{Mutex, OnceLock};

use otto_kit::components::grouped_table::{
    Cell, Column, Footer, Form, FormItem, Group as TableGroup, KeysLook, Line, Search, Table,
    TableHit, Width,
};
use otto_kit::components::menu_item::MenuItem;
use otto_kit::key_combo::{self, Modifiers, Recorded};

use crate::model::{group, untitled, Control, Pane, Row};
use crate::panes::account::SheetView;
use crate::shortcut_actions::{self, Group};

/// The new line's text fields: its name, and its command, app, or the
/// search over Otto's actions, by what it does.
pub const NAME_ID: &str = "shortcut.name";
pub const COMMAND_ID: &str = "shortcut.command";
/// The new line's choices: what it does, and which of Otto's actions.
const KIND_ID: &str = "shortcut.kind";
pub const ACTION_MENU_ID: &str = "shortcut.action";
/// The new line's key pill and buttons.
const DRAFT_KEYS_ID: &str = "shortcut.keys";
const CANCEL_ID: &str = "shortcut.cancel";
const ADD_ID: &str = "shortcut.add";

/// Width of the Shortcut column: room for four modifier symbols and a media
/// key's name in their pill.
const KEYS_COLUMN_W: f32 = 140.0;
/// Width of the column holding a changed line's reset button.
const RESET_COLUMN_W: f32 = 24.0;
/// The glyph of the reset button, and the text drawn where the glyph set
/// lacks it.
const RESET_GLYPH: (&str, &str) = ("edit-undo-symbolic", "\u{21BA}");

/// One shortcut: the combination that triggers it and the action it runs,
/// written the way the compositor describes it (`TileWindowLeft`,
/// `Workspace 2`, `run kitty`, `open browser`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub keys: String,
    pub action: String,
    /// The name a shortcut added in the table was given. Such a shortcut is
    /// listed under Custom, by this name.
    pub name: Option<String>,
    /// The name of the app a command line runs, from its desktop entry,
    /// looked up once when the line is made (see [`Binding::resolved`]).
    pub app: Option<String>,
}

impl Binding {
    fn new(keys: &str, action: &str) -> Self {
        Self {
            keys: keys.to_string(),
            action: action.to_string(),
            name: None,
            app: None,
        }
    }

    /// The binding with the app its command runs looked up. Reads desktop
    /// entries, so it runs where a line is made, never while drawing.
    fn resolved(mut self) -> Self {
        self.app = shortcut_actions::app_name(&self.action);
        self
    }

    fn described(&self) -> shortcut_actions::Described {
        shortcut_actions::describe_with_app(&self.action, self.app.as_deref())
    }

    fn group(&self) -> Group {
        if self.name.is_some() {
            Group::Custom
        } else {
            self.described().group
        }
    }

    /// The command a line runs or the app it opens, shown under its title;
    /// none for Otto's own actions.
    fn detail(&self) -> Option<String> {
        let described = self.described();
        match &self.name {
            Some(_) => shortcut_actions::command_of(&self.action),
            None => described.detail,
        }
    }

    /// The keys this action ships with, for one of Otto's own; none for a
    /// shortcut someone added.
    fn shipped_keys(&self) -> Option<String> {
        if self.name.is_some() {
            return None;
        }
        shipped()
            .into_iter()
            .find(|b| b.action == self.action)
            .map(|b| b.keys)
    }

    /// Whether its keys differ from the ones it ships with.
    fn is_changed(&self) -> bool {
        self.shipped_keys()
            .is_some_and(|keys| !key_combo::same(&self.keys, &keys))
    }

    fn label(&self) -> String {
        match &self.name {
            Some(name) => name.clone(),
            None => self.described().label,
        }
    }

    /// Whether the line can be written over in the form: a command, an app,
    /// or one of Otto's actions the registry knows.
    fn editable(&self) -> bool {
        shortcut_actions::command_of(&self.action).is_some()
            || shortcut_actions::builtin_named(&self.action).is_some()
    }

    /// The form's answers for this line as it stands, to edit it.
    fn as_draft(&self, index: usize) -> Draft {
        let mut draft = Draft {
            name: self.label(),
            keys: self.keys.clone(),
            editing: Some(index),
            ..Draft::default()
        };
        if let Some(command) = self.action.strip_prefix("run ") {
            draft.command = command.trim().to_string();
        } else if let Some(app) = self.action.strip_prefix("open ") {
            draft.kind = DraftKind::Open;
            draft.open = app.trim().to_string();
        } else if let Some(builtin) = shortcut_actions::builtin_named(&self.action) {
            draft.kind = DraftKind::Action;
            draft.action = Some(builtin.name);
        }
        draft
    }

    /// Whether the search `query`, already lower case, finds this binding:
    /// in its label, its description, its keys as written or as shown.
    fn matches(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        let described = self.described();
        let label = self.name.clone().unwrap_or(described.label);
        [
            label.as_str(),
            described.description.unwrap_or(""),
            self.action.as_str(),
            self.keys.as_str(),
            key_combo::glyphs(&self.keys).as_str(),
            key_combo::display_words(&self.keys).as_str(),
        ]
        .iter()
        .any(|text| text.to_lowercase().contains(query))
    }
}

/// The set the shipped config binds (`otto_config.example.toml`): what the
/// table shows when the compositor cannot be asked, and what Restore
/// Defaults puts back.
fn shipped() -> Vec<Binding> {
    [
        ("Ctrl+Return", "open terminal"),
        ("Ctrl+Space", "run otto-launcher"),
        ("Ctrl+Shift+P", "run otto-launcher --windows"),
        ("Ctrl+period", "run otto-emoji"),
        ("Ctrl+ArrowUp", "ToggleMaximizeWindow"),
        ("Ctrl+ArrowLeft", "TileWindowLeft"),
        ("Ctrl+ArrowRight", "TileWindowRight"),
        ("Ctrl+Tab", "ApplicationSwitchNext"),
        ("Ctrl+Shift+ISO_Left_Tab", "ApplicationSwitchPrev"),
        ("Ctrl+grave", "ApplicationSwitchNextWindow"),
        ("Ctrl+q", "ApplicationSwitchQuit"),
        ("Ctrl+1", "Workspace 0"),
        ("Ctrl+2", "Workspace 1"),
        ("Ctrl+3", "Workspace 2"),
        ("Ctrl+4", "Workspace 3"),
        ("Prior", "ExposeShowAll"),
        ("Next", "ExposeShowDesktop"),
        ("Ctrl+Alt+g", "run otto-stash add"),
        ("Ctrl+Alt+Shift+r", "run otto-stash add-region"),
        ("Ctrl+Alt+Shift+g", "run otto-stash send"),
        ("Ctrl+Alt+Shift+c", "run otto-stash cancel"),
        ("Ctrl+Alt+m", "run otto-dictate toggle"),
        ("Ctrl+Alt+Shift+m", "run otto-dictate ask"),
        ("XF86MonBrightnessUp", "BrightnessUp"),
        ("XF86MonBrightnessDown", "BrightnessDown"),
        ("XF86AudioRaiseVolume", "VolumeUp"),
        ("XF86AudioLowerVolume", "VolumeDown"),
        ("XF86AudioMute", "VolumeMute"),
        ("XF86AudioPlay", "MediaPlayPause"),
        ("XF86AudioNext", "MediaNext"),
        ("XF86AudioPrev", "MediaPrev"),
        ("XF86AudioStop", "MediaStop"),
    ]
    .into_iter()
    .map(|(keys, action)| Binding::new(keys, action))
    .collect()
}

/// What is being recorded: a line's new keys, or the new line's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordTarget {
    Binding(usize),
    Draft,
}

/// Something listening for a combination to be pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recording {
    pub target: RecordTarget,
    /// The modifiers held so far, shown until a key completes the
    /// combination.
    pub held: Modifiers,
}

/// Recorded keys that another line already uses, waiting for an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Conflict {
    binding: usize,
    keys: String,
    other: usize,
}

/// What the new shortcut does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DraftKind {
    #[default]
    Run,
    Open,
    Action,
}

impl DraftKind {
    const ALL: [DraftKind; 3] = [DraftKind::Run, DraftKind::Open, DraftKind::Action];
}

/// The new line's answers so far.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Draft {
    name: String,
    kind: DraftKind,
    /// The command line for Run, the app or role for Open.
    command: String,
    open: String,
    /// The one of Otto's actions picked from the pop-up.
    action: Option<&'static str>,
    keys: String,
    /// The line whose keys these are already, which adding takes them from.
    other: Option<usize>,
    /// The line the form is written over, when it edits one rather than
    /// adding a new one.
    editing: Option<usize>,
}

impl Draft {
    /// The action as the compositor would describe it, once there is one.
    fn action_line(&self) -> Option<String> {
        match self.kind {
            DraftKind::Run => {
                let command = self.command.trim();
                (!command.is_empty()).then(|| format!("run {command}"))
            }
            DraftKind::Open => {
                let app = self.open.trim();
                (!app.is_empty()).then(|| format!("open {app}"))
            }
            DraftKind::Action => self.action.map(str::to_string),
        }
    }

    /// The name the line is listed by: what was typed, or for one of Otto's
    /// actions, the action's own name.
    fn title(&self) -> Option<String> {
        match (self.kind, self.action) {
            (DraftKind::Action, Some(action)) => {
                shortcut_actions::builtin_named(action).map(|b| otto_kit::t!(b.label).to_string())
            }
            (DraftKind::Action, None) => None,
            _ => Some(self.name.trim().to_string()).filter(|name| !name.is_empty()),
        }
    }

    fn ready(&self) -> bool {
        self.title().is_some() && self.action_line().is_some() && !self.keys.is_empty()
    }
}

#[derive(Debug)]
struct State {
    bindings: Vec<Binding>,
    query: String,
    /// The group the table shows the lines of.
    group: Group,
    selected: Option<usize>,
    /// The table's sheet is up.
    open: bool,
    /// The lines' scroll is to go back to the top: another group, a new
    /// line at the top.
    scroll_reset: bool,
    /// The line control under the pointer, drawn with the hover tint.
    hovered: Option<ShortcutButton>,
    /// How far the lines are scrolled.
    offset: f32,
    recording: Option<Recording>,
    conflict: Option<Conflict>,
    draft: Option<Draft>,
    /// The form's pop-up of Otto's actions is up.
    action_menu_open: bool,
}

/// The table's state.
///
/// Process-wide because [`crate::model::panes`] rebuilds every pane on every
/// frame, so a row cannot own anything that has to outlive one: the same
/// reason the settings values live in a store rather than in the model.
fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(State {
            bindings: shipped(),
            query: String::new(),
            group: Group::ALL[0],
            selected: None,
            open: false,
            scroll_reset: false,
            hovered: None,
            offset: 0.0,
            recording: None,
            conflict: None,
            draft: None,
            action_menu_open: false,
        })
    })
}

/// Replace the bindings with the ones the compositor has in force, given as
/// `(keys, action)` pairs.
pub fn load(pairs: Vec<(String, String)>) {
    let mut state = state().lock().unwrap();
    state.bindings = pairs
        .into_iter()
        .map(|(keys, action)| {
            Binding {
                keys,
                action,
                name: None,
                app: None,
            }
            .resolved()
        })
        .collect();
    state.selected = None;
    state.conflict = None;
    state.recording = None;
}

/// The bindings as they stand.
#[cfg(test)]
fn bindings() -> Vec<Binding> {
    state().lock().unwrap().bindings.clone()
}

/// Where a press on the table landed, by what it means.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShortcutHit {
    /// The search field, this far into its text.
    Search { local_x: f32 },
    /// The button that empties the search field.
    ClearSearch,
    /// A group in the list of groups: shows its lines.
    Group(Group),
    /// A line, anywhere but its keys or its button: selects it.
    Row(usize),
    /// A button. A line's keys are its button too.
    Button(ShortcutButton),
    /// A text field of the new line, this far into its text.
    Field { id: &'static str, local_x: f32 },
    /// A segment of one of the new line's choices.
    Choice { id: &'static str, index: usize },
    /// The form's pop-up button of Otto's actions: open its menu.
    ActionMenu,
}

/// The table's buttons, which act on release over the one pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutButton {
    /// A line's keys: start listening for new ones, or stop.
    Edit(usize),
    /// Put a line's keys back to the ones it ships with.
    Reset(usize),
    /// Put the table's sheet away.
    Done,
    /// Take the recorded keys from the line that has them.
    Replace,
    /// Keep the keys as they were.
    Keep,
    Add,
    Remove,
    Restore,
    /// The new line's key pill: listen for its keys, or stop.
    RecordDraft,
    /// Drop the new line.
    CancelDraft,
    /// Add the new line, or save the line edited, once it is filled in.
    AddDraft,
    /// The footer's Edit…, or a double click on a line: write over the
    /// line in the form.
    EditLine(usize),
}

/// What each line of the table is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineTarget {
    Binding(usize),
    Notice,
    /// The line being filled in.
    Draft,
}

/// The table as drawn, what each of its lines is, and which group each
/// entry of its list of groups stands for.
#[derive(Debug, Clone, PartialEq)]
pub struct TableView {
    pub table: Table,
    /// The selected line, which the footer's Edit… acts on.
    pub selected: Option<usize>,
    pub targets: Vec<LineTarget>,
    pub groups: Vec<Group>,
}

/// The column of a line that holds its keys, and the one after it with the
/// reset button.
const KEYS_COLUMN: usize = 1;
const RESET_COLUMN: usize = 2;

impl TableView {
    /// What a press the table reported means.
    pub fn meaning(&self, hit: TableHit) -> Option<ShortcutHit> {
        let target = |line: usize| self.targets.get(line).copied();
        Some(match hit {
            TableHit::Search { local_x } => ShortcutHit::Search { local_x },
            TableHit::ClearSearch => ShortcutHit::ClearSearch,
            TableHit::Group(index) => ShortcutHit::Group(*self.groups.get(index)?),
            TableHit::Row { line, column } => match target(line)? {
                LineTarget::Binding(index) if column == Some(KEYS_COLUMN) => {
                    ShortcutHit::Button(ShortcutButton::Edit(index))
                }
                LineTarget::Binding(index) => ShortcutHit::Row(index),
                LineTarget::Notice | LineTarget::Draft => return None,
            },
            TableHit::Button { line, column } => match target(line)? {
                LineTarget::Binding(index) if column == RESET_COLUMN => {
                    ShortcutHit::Button(ShortcutButton::Reset(index))
                }
                LineTarget::Binding(index) => ShortcutHit::Button(ShortcutButton::Edit(index)),
                LineTarget::Notice | LineTarget::Draft => return None,
            },
            TableHit::NoticeButton { button: 0, .. } => ShortcutHit::Button(ShortcutButton::Keep),
            TableHit::NoticeButton { .. } => ShortcutHit::Button(ShortcutButton::Replace),
            TableHit::Add => ShortcutHit::Button(ShortcutButton::Add),
            TableHit::Remove => ShortcutHit::Button(ShortcutButton::Remove),
            TableHit::Edit => ShortcutHit::Button(ShortcutButton::EditLine(self.selected?)),
            TableHit::Action => ShortcutHit::Button(ShortcutButton::Restore),
            TableHit::Done => ShortcutHit::Button(ShortcutButton::Done),
            TableHit::Field { id, local_x } => ShortcutHit::Field { id, local_x },
            TableHit::Choice { id, index } => ShortcutHit::Choice { id, index },
            TableHit::FormButton(DRAFT_KEYS_ID) => ShortcutHit::Button(ShortcutButton::RecordDraft),
            TableHit::FormButton(ACTION_MENU_ID) => ShortcutHit::ActionMenu,
            TableHit::FormButton(CANCEL_ID) => ShortcutHit::Button(ShortcutButton::CancelDraft),
            TableHit::FormButton(ADD_ID) => ShortcutHit::Button(ShortcutButton::AddDraft),
            TableHit::FormButton(_) => return None,
        })
    }

    /// The line control at `hit`, a pill or a reset button, for the hover.
    pub fn control_at(&self, hit: TableHit) -> Option<ShortcutButton> {
        match (hit, self.meaning(hit)?) {
            (
                TableHit::Button { .. },
                ShortcutHit::Button(button @ (ShortcutButton::Edit(_) | ShortcutButton::Reset(_))),
            ) => Some(button),
            _ => None,
        }
    }
}

/// The groups that have something to show for the search `query` (already
/// lower case), in the order they are listed, and the one the table shows:
/// the selected group, or the first that has something when it has nothing.
fn shown_groups(state: &State, query: &str) -> (Vec<Group>, Option<Group>) {
    let groups: Vec<Group> = Group::ALL
        .into_iter()
        .filter(|group| {
            // The new line is written under Custom, which is listed while
            // it is, empty or not.
            (*group == Group::Custom && state.draft.as_ref().is_some_and(|d| d.editing.is_none()))
                || state
                    .bindings
                    .iter()
                    .any(|b| b.group() == *group && b.matches(query))
        })
        .collect();
    let shown = if groups.contains(&state.group) {
        Some(state.group)
    } else {
        groups.first().copied()
    };
    (groups, shown)
}

/// Build the table from the state as it stands.
pub fn table_view() -> TableView {
    let state = state().lock().unwrap();
    let query = state.query.trim().to_lowercase();
    let (groups, shown) = shown_groups(&state, &query);
    let mut lines = Vec::new();
    let mut targets = Vec::new();

    // The form, and the notice under it when its keys are taken.
    let push_form = |lines: &mut Vec<Line>, targets: &mut Vec<LineTarget>, draft: &Draft| {
        lines.push(Line::Form(draft_form(
            draft,
            state.recording,
            state.action_menu_open,
        )));
        targets.push(LineTarget::Draft);
        if let Some(other) = draft.other.and_then(|other| state.bindings.get(other)) {
            lines.push(Line::Notice {
                text: otto_kit::t_owned!(
                    "settings-shortcuts-draft-conflict",
                    keys = key_combo::glyphs(&draft.keys),
                    action = other.label()
                ),
                buttons: Vec::new(),
                default: None,
            });
            targets.push(LineTarget::Notice);
        }
    };
    // A new line is written at the top of Custom.
    if let Some(draft) = state
        .draft
        .as_ref()
        .filter(|d| d.editing.is_none() && shown == Some(Group::Custom))
    {
        push_form(&mut lines, &mut targets, draft);
    }

    let mut members: Vec<usize> = state
        .bindings
        .iter()
        .enumerate()
        .filter(|(_, b)| Some(b.group()) == shown && b.matches(&query))
        .map(|(index, _)| index)
        .collect();
    // Custom lines have no order of their own: they are listed by title.
    if shown == Some(Group::Custom) {
        members.sort_by_cached_key(|index| state.bindings[*index].label().to_lowercase());
    }
    for index in members {
        let binding = &state.bindings[index];
        // A line being edited is the form, in its place.
        if let Some(draft) = state.draft.as_ref().filter(|d| d.editing == Some(index)) {
            push_form(&mut lines, &mut targets, draft);
            continue;
        }
        let listening = state
            .recording
            .filter(|r| r.target == RecordTarget::Binding(index));
        let (text, look) = match listening {
            Some(recording) if recording.held.is_empty() => (
                otto_kit::t!("settings-shortcuts-listening").to_string(),
                KeysLook::Listening,
            ),
            Some(recording) => (
                format!("{}\u{2026}", recording.held.with_key("").glyphs()),
                KeysLook::Listening,
            ),
            None if binding.keys.is_empty() => (
                otto_kit::t!("settings-shortcuts-unset").to_string(),
                KeysLook::Unset,
            ),
            None => (key_combo::glyphs(&binding.keys), KeysLook::Set),
        };
        let reset = if binding.is_changed() {
            Cell::Icon {
                glyph: RESET_GLYPH.0,
                fallback: RESET_GLYPH.1,
            }
        } else {
            Cell::Empty
        };
        let hovered = match state.hovered {
            Some(ShortcutButton::Edit(i)) if i == index => Some(KEYS_COLUMN),
            Some(ShortcutButton::Reset(i)) if i == index => Some(RESET_COLUMN),
            _ => None,
        };
        let title = match binding.detail() {
            Some(detail) => Cell::Titled {
                title: binding.label(),
                detail,
            },
            None => Cell::Text(binding.label()),
        };
        lines.push(Line::Row {
            cells: vec![title, Cell::Keys { text, look }, reset],
            selected: state.selected == Some(index),
            hovered,
        });
        targets.push(LineTarget::Binding(index));

        if let Some(conflict) = state.conflict.as_ref().filter(|c| c.binding == index) {
            let other = state
                .bindings
                .get(conflict.other)
                .map(Binding::label)
                .unwrap_or_default();
            lines.push(Line::Notice {
                text: otto_kit::t_owned!(
                    "settings-shortcuts-conflict",
                    keys = key_combo::glyphs(&conflict.keys),
                    action = other
                ),
                buttons: vec![
                    otto_kit::t!("common-cancel").to_string(),
                    otto_kit::t!("settings-shortcuts-replace").to_string(),
                ],
                default: Some(1),
            });
            targets.push(LineTarget::Notice);
        }
    }

    let empty = if query.is_empty() {
        otto_kit::t!("settings-shortcuts-none")
    } else {
        otto_kit::t!("settings-shortcuts-no-match")
    };
    TableView {
        table: Table {
            intro: None,
            search: Some(Search {
                placeholder: otto_kit::t!("settings-shortcuts-search").to_string(),
                value: state.query.clone(),
            }),
            groups: groups
                .iter()
                .map(|g| TableGroup {
                    title: g.label().to_string(),
                })
                .collect(),
            selected_group: shown.and_then(|g| groups.iter().position(|x| *x == g)),
            columns: vec![
                Column::new(0.0),
                Column::new(KEYS_COLUMN_W).trailing(),
                Column::new(RESET_COLUMN_W),
            ],
            lines,
            offset: state.offset,
            empty: empty.to_string(),
            footer: Some(Footer {
                can_add: true,
                can_remove: state.selected.is_some(),
                edit: Some(otto_kit::t!("settings-shortcuts-edit").to_string()),
                can_edit: state
                    .selected
                    .and_then(|i| state.bindings.get(i))
                    .is_some_and(Binding::editable),
                action: Some(otto_kit::t!("settings-shortcuts-restore").to_string()),
                done: Some(otto_kit::t!("settings-shortcuts-done").to_string()),
            }),
        },
        targets,
        groups,
        selected: state.selected,
    }
}

/// The line being filled in: what it does and its name over its command,
/// app or action, its keys, and the buttons that end it.
fn draft_form(draft: &Draft, recording: Option<Recording>, menu_open: bool) -> Form {
    let listening = recording.filter(|r| r.target == RecordTarget::Draft);
    let (text, look) = match listening {
        Some(recording) if recording.held.is_empty() => (
            otto_kit::t!("settings-shortcuts-listening").to_string(),
            KeysLook::Listening,
        ),
        Some(recording) => (
            format!("{}\u{2026}", recording.held.with_key("").glyphs()),
            KeysLook::Listening,
        ),
        None if draft.keys.is_empty() => (
            otto_kit::t!("settings-shortcuts-record").to_string(),
            KeysLook::Unset,
        ),
        None => (key_combo::glyphs(&draft.keys), KeysLook::Set),
    };
    let field = |id, value: &str, placeholder: &str| FormItem::Field {
        id,
        value: value.to_string(),
        placeholder: placeholder.to_string(),
        width: Width::Fill,
    };
    let kind = FormItem::Choice {
        id: KIND_ID,
        labels: vec![
            otto_kit::t!("settings-shortcuts-kind-run").to_string(),
            otto_kit::t!("settings-shortcuts-kind-open").to_string(),
            otto_kit::t!("settings-shortcuts-kind-action").to_string(),
        ],
        selected: DraftKind::ALL.iter().position(|k| *k == draft.kind),
        width: Width::Fit,
    };
    let (first, what) = match draft.kind {
        DraftKind::Run => (
            field(
                NAME_ID,
                &draft.name,
                otto_kit::t!("settings-shortcuts-name"),
            ),
            field(
                COMMAND_ID,
                &draft.command,
                otto_kit::t!("settings-shortcuts-command"),
            ),
        ),
        DraftKind::Open => (
            field(
                NAME_ID,
                &draft.name,
                otto_kit::t!("settings-shortcuts-name"),
            ),
            field(
                COMMAND_ID,
                &draft.open,
                otto_kit::t!("settings-shortcuts-app"),
            ),
        ),
        // One of Otto's actions is named by itself, picked from a pop-up of
        // all of them where the command goes.
        DraftKind::Action => {
            let menu = FormItem::Menu {
                id: ACTION_MENU_ID,
                label: draft
                    .action
                    .and_then(shortcut_actions::builtin_named)
                    .map(|b| otto_kit::t!(b.label).to_string()),
                placeholder: otto_kit::t!("settings-shortcuts-choose-action").to_string(),
                open: menu_open,
                width: Width::Fill,
            };
            return draft_rows(vec![kind], menu, draft, text, look);
        }
    };
    draft_rows(vec![kind, first], what, draft, text, look)
}

/// The form's two rows: `top`, then what the line does, its keys and the
/// buttons that end it.
fn draft_rows(
    top: Vec<FormItem>,
    what: FormItem,
    draft: &Draft,
    text: String,
    look: KeysLook,
) -> Form {
    Form {
        rows: vec![
            top,
            vec![
                what,
                FormItem::Keys {
                    id: DRAFT_KEYS_ID,
                    text,
                    look,
                },
                FormItem::Button {
                    id: CANCEL_ID,
                    label: otto_kit::t!("common-cancel").to_string(),
                    default: false,
                    enabled: true,
                },
                FormItem::Button {
                    id: ADD_ID,
                    label: if draft.editing.is_some() {
                        otto_kit::t!("common-save").to_string()
                    } else {
                        otto_kit::t!("settings-shortcuts-add-line").to_string()
                    },
                    default: true,
                    enabled: draft.ready(),
                },
            ],
        ],
    }
}

/// What the search field holds.
pub fn query() -> String {
    state().lock().unwrap().query.clone()
}

/// Search for `query`.
pub fn set_query(query: &str) {
    state().lock().unwrap().query = query.to_string();
}

/// Select the line at `index`, for "−".
pub fn select(index: usize) {
    state().lock().unwrap().selected = Some(index);
}

/// Show `group`'s lines, from the top.
pub fn select_group(group: Group) {
    let mut state = state().lock().unwrap();
    if state.group != group {
        state.group = group;
        state.selected = None;
        state.conflict = None;
        state.offset = 0.0;
        state.scroll_reset = true;
    }
}

/// Note which line control the pointer is over. Returns whether that
/// changed, so the caller repaints only then.
pub fn set_hovered(control: Option<ShortcutButton>) -> bool {
    let mut state = state().lock().unwrap();
    let changed = state.hovered != control;
    state.hovered = control;
    changed
}

/// Note how far the scroll pane holding the lines has them scrolled, which
/// pressing on them is measured against.
pub fn set_offset(offset: f32) {
    state().lock().unwrap().offset = offset;
}

/// Whether the lines' scroll is to go back to the top, once.
pub fn take_scroll_reset() -> bool {
    std::mem::take(&mut state().lock().unwrap().scroll_reset)
}

/// Act on a button pressed.
pub fn press(button: ShortcutButton) {
    let mut state = state().lock().unwrap();
    match button {
        ShortcutButton::Edit(index) => {
            let listening = state.recording.map(|r| r.target) == Some(RecordTarget::Binding(index));
            state.conflict = None;
            state.selected = Some(index);
            state.recording = (!listening).then_some(Recording {
                target: RecordTarget::Binding(index),
                held: Modifiers::default(),
            });
        }
        ShortcutButton::Reset(index) => {
            state.recording = None;
            state.conflict = None;
            if let Some(keys) = state.bindings.get(index).and_then(Binding::shipped_keys) {
                assign(&mut state, index, keys);
            }
        }
        ShortcutButton::Replace => {
            if let Some(conflict) = state.conflict.take() {
                if let Some(other) = state.bindings.get_mut(conflict.other) {
                    other.keys.clear();
                }
                if let Some(binding) = state.bindings.get_mut(conflict.binding) {
                    binding.keys = conflict.keys;
                }
            }
        }
        ShortcutButton::Keep => state.conflict = None,
        // The sheet opens from `main.rs`, which also gives its first field
        // the keyboard.
        ShortcutButton::RecordDraft => {
            let listening = state.recording.map(|r| r.target) == Some(RecordTarget::Draft);
            state.recording = (!listening && state.draft.is_some()).then_some(Recording {
                target: RecordTarget::Draft,
                held: Modifiers::default(),
            });
        }
        ShortcutButton::CancelDraft => {
            state.draft = None;
            state.recording = None;
        }
        ShortcutButton::AddDraft => add_draft(&mut state),
        // The new line is written at the top of Custom.
        ShortcutButton::Add => {
            state.open = true;
            state.group = Group::Custom;
            state.offset = 0.0;
            state.scroll_reset = true;
            state.selected = None;
            state.recording = None;
            state.conflict = None;
            state.draft = Some(Draft::default());
        }
        // Writing over a line drops any other form that was open.
        ShortcutButton::EditLine(index) => {
            if let Some(draft) = state
                .bindings
                .get(index)
                .filter(|b| b.editable())
                .map(|b| b.as_draft(index))
            {
                state.selected = Some(index);
                state.recording = None;
                state.conflict = None;
                state.draft = Some(draft);
            }
        }
        ShortcutButton::Remove => {
            if let Some(index) = state.selected.take() {
                state.draft = None;
                if index < state.bindings.len() {
                    state.bindings.remove(index);
                }
                // Indices past the removed line have moved up.
                state.recording = None;
                state.conflict = None;
            }
        }
        ShortcutButton::Done => close(&mut state),
        ShortcutButton::Restore => {
            state.draft = None;
            state.bindings = shipped();
            state.selected = None;
            state.recording = None;
            state.conflict = None;
        }
    }
}

/// What is listening for a combination, if anything.
pub fn recording() -> Option<Recording> {
    state().lock().unwrap().recording
}

/// Update the modifiers shown as held while listening.
pub fn set_held(held: Modifiers) {
    if let Some(recording) = state().lock().unwrap().recording.as_mut() {
        recording.held = held;
    }
}

/// Stop listening without a change. Returns whether anything was.
pub fn stop_recording() -> bool {
    state().lock().unwrap().recording.take().is_some()
}

/// Give the line at `index` the keys `keys`, or, when another line has them,
/// ask which keeps them.
fn assign(state: &mut State, index: usize, keys: String) {
    match holder(&state.bindings, &keys, Some(index)).filter(|_| !keys.is_empty()) {
        Some(other) => {
            state.conflict = Some(Conflict {
                binding: index,
                keys,
                other,
            })
        }
        None => {
            if let Some(binding) = state.bindings.get_mut(index) {
                binding.keys = keys;
            }
        }
    }
}

/// The line other than `except` whose keys are `keys`, if one is.
fn holder(bindings: &[Binding], keys: &str, except: Option<usize>) -> Option<usize> {
    bindings
        .iter()
        .enumerate()
        .find(|(index, b)| Some(*index) != except && key_combo::same(&b.keys, keys))
        .map(|(index, _)| index)
}

/// Act on what the recorder made of a key press, and stop listening unless
/// it is still waiting for a key.
pub fn finish_recording(outcome: Recorded) {
    let mut state = state().lock().unwrap();
    let Some(recording) = state.recording else {
        return;
    };
    let keys = match outcome {
        Recorded::Listening => return,
        Recorded::Cancelled => None,
        Recorded::Cleared => Some(String::new()),
        Recorded::Combination(keys) => Some(keys),
    };
    state.recording = None;
    let Some(keys) = keys else {
        return;
    };
    match recording.target {
        RecordTarget::Binding(index) => assign(&mut state, index, keys),
        RecordTarget::Draft => {
            let editing = state.draft.as_ref().and_then(|d| d.editing);
            let other = holder(&state.bindings, &keys, editing).filter(|_| !keys.is_empty());
            if let Some(draft) = state.draft.as_mut() {
                draft.keys = keys;
                draft.other = other;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The new-shortcut sheet
// ---------------------------------------------------------------------------

/// Whether a field is this pane's.
pub fn owns(id: &str) -> bool {
    id.starts_with("shortcut.")
}

/// The new line's text fields in the order Tab walks them; empty when
/// there is none.
pub fn sheet_fields() -> Vec<&'static str> {
    match state().lock().unwrap().draft.as_ref() {
        Some(draft) if draft.kind == DraftKind::Action => Vec::new(),
        Some(_) => vec![NAME_ID, COMMAND_ID],
        None => Vec::new(),
    }
}

/// What a field of the new line holds.
pub fn field_value(id: &str) -> String {
    let state = state().lock().unwrap();
    let Some(draft) = state.draft.as_ref() else {
        return String::new();
    };
    match (id, draft.kind) {
        (NAME_ID, _) => draft.name.clone(),
        (COMMAND_ID, DraftKind::Open) => draft.open.clone(),
        (COMMAND_ID, _) => draft.command.clone(),
        _ => String::new(),
    }
}

/// A field of the new line changed: called as it is typed into, so the
/// actions offered and whether Add works follow each key.
pub fn commit_text(id: &str, text: &str) {
    let mut state = state().lock().unwrap();
    let Some(draft) = state.draft.as_mut() else {
        return;
    };
    match (id, draft.kind) {
        (NAME_ID, _) => draft.name = text.to_string(),
        (COMMAND_ID, DraftKind::Open) => draft.open = text.to_string(),
        (COMMAND_ID, DraftKind::Action) => {}
        (COMMAND_ID, _) => draft.command = text.to_string(),
        _ => {}
    }
}

/// A segment of the form's kind was picked.
pub fn choose(id: &str, index: usize) {
    let mut state = state().lock().unwrap();
    let Some(draft) = state.draft.as_mut() else {
        return;
    };
    if id == KIND_ID {
        if let Some(kind) = DraftKind::ALL.get(index) {
            draft.kind = *kind;
        }
    }
}

/// The form's pop-up of Otto's actions: every one the registry knows, by
/// its label, under its group's heading, the line's own checked. Each row's
/// action id is the action's name, which [`pick_action`] takes.
pub fn action_menu() -> Vec<MenuItem> {
    let state = state().lock().unwrap();
    let current = state.draft.as_ref().and_then(|d| d.action);
    let mut items = Vec::new();
    for group in Group::ALL {
        let mut members: Vec<_> = shortcut_actions::BUILTINS
            .iter()
            .filter(|b| b.group == group)
            .collect();
        if members.is_empty() {
            continue;
        }
        members.sort_by_key(|b| otto_kit::t!(b.label));
        items.push(MenuItem::header(group.label()));
        items.extend(members.into_iter().map(|b| {
            MenuItem::action(otto_kit::t!(b.label))
                .with_action_id(b.name)
                .with_checked(Some(b.name) == current)
        }));
    }
    items
}

/// One of Otto's actions was picked from the form's pop-up, by its name.
pub fn pick_action(name: &str) {
    let mut state = state().lock().unwrap();
    state.action_menu_open = false;
    if let (Some(draft), Some(builtin)) =
        (state.draft.as_mut(), shortcut_actions::builtin_named(name))
    {
        draft.action = Some(builtin.name);
    }
}

/// Note whether the form's pop-up of Otto's actions is up, which its field
/// draws.
pub fn set_action_menu_open(open: bool) {
    state().lock().unwrap().action_menu_open = open;
}

/// Escape or Cancel: drop the new line, or with none, put the sheet away.
pub fn close_sheet() {
    let mut state = state().lock().unwrap();
    if state.draft.take().is_none() {
        close(&mut state);
    }
    if state.recording.map(|r| r.target) == Some(RecordTarget::Draft) {
        state.recording = None;
    }
}

/// Put the table's sheet away, with nothing left listening or asked.
fn close(state: &mut State) {
    state.open = false;
    state.recording = None;
    state.conflict = None;
    state.hovered = None;
}

/// Put the table up on its sheet.
pub fn open() {
    let mut state = state().lock().unwrap();
    state.open = true;
    state.offset = 0.0;
    state.scroll_reset = true;
}

/// Whether the table's sheet is up.
pub fn is_open() -> bool {
    state().lock().unwrap().open
}

/// Add the shortcut the sheet describes, if it is complete, and put the
/// sheet away. Keys another line had move to the new one.
pub fn submit() {
    let mut state = state().lock().unwrap();
    if state.draft.is_none() {
        close(&mut state);
    } else {
        add_draft(&mut state);
    }
}

/// Add the new line, or save the line edited, if it is filled in, and
/// select it. Keys another line had move to it.
fn add_draft(state: &mut State) {
    let Some(draft) = state.draft.clone().filter(Draft::ready) else {
        return;
    };
    let (Some(action), Some(title)) = (draft.action_line(), draft.title()) else {
        return;
    };
    if let Some(other) = holder(&state.bindings, &draft.keys, draft.editing) {
        state.bindings[other].keys.clear();
    }
    // A line keeps a name only where it differs from the one its action
    // would be listed by, so one of Otto's own goes to its group. Reads
    // desktop entries: this runs on Add or Save, not drawing.
    let plain = Binding::new(&draft.keys, &action).resolved();
    let name = (plain.label() != title
        || (draft.editing.is_none() && draft.kind != DraftKind::Action))
        .then_some(title);
    let line = Binding { name, ..plain };
    let index = match draft.editing.filter(|i| *i < state.bindings.len()) {
        Some(index) => {
            state.bindings[index] = line;
            index
        }
        None => {
            state.bindings.push(line);
            state.bindings.len() - 1
        }
    };
    state.selected = Some(index);
    state.group = state.bindings[index].group();
    state.draft = None;
    state.recording = None;
}

/// The table's sheet, while it is up.
pub fn sheet() -> Option<SheetView> {
    if !is_open() {
        return None;
    }
    Some(SheetView {
        title: otto_kit::t!("settings-shortcuts-title").to_string(),
        body: None,
        fields: Vec::new(),
        action: otto_kit::t!("settings-shortcuts-done"),
        destructive: false,
        message: None,
        busy: false,
        blocked: false,
        cancellable: true,
        cancel: false,
        share: None,
        check: None,
        table: Some(Box::new(table_view())),
    })
}

/// Put the table's sheet up in a state `--png` can draw: `table` (as it
/// opens), `media` (a later group shown), `recording` (a line waiting for
/// keys), `conflict` (keys another line has), `modified` (a line with keys
/// other than its own, showing its reset button, with the pointer on it),
/// `new` (the new line, part filled in), `new-conflict` (that line with
/// taken keys), `new-action` (the new line with no action of Otto's picked
/// yet), `new-action-picked` (one picked, its pop-up drawn open),
/// `custom` (commands a config binds, by title, one selected) or `edit` (the
/// selected one written over in the form). Returns whether `state` was one of these.
pub fn stage_preview(state: &str) -> bool {
    let preview = state;
    open();
    let line = |action: &str| {
        let bindings = &self::state().lock().unwrap().bindings;
        bindings.iter().position(|b| b.action == action)
    };
    match state {
        "table" => {}
        "media" => select_group(Group::Media),
        "recording" => {
            select_group(Group::Windows);
            let Some(index) = line("TileWindowRight") else {
                return false;
            };
            press(ShortcutButton::Edit(index));
            set_held(Modifiers {
                ctrl: true,
                shift: true,
                ..Modifiers::default()
            });
        }
        "conflict" => {
            select_group(Group::Windows);
            let Some(index) = line("TileWindowRight") else {
                return false;
            };
            press(ShortcutButton::Edit(index));
            finish_recording(Recorded::Combination("Ctrl+q".into()));
        }
        "modified" => {
            select_group(Group::Windows);
            let Some(index) = line("TileWindowRight") else {
                return false;
            };
            press(ShortcutButton::Edit(index));
            finish_recording(Recorded::Combination("Ctrl+Alt+ArrowRight".into()));
            set_hovered(Some(ShortcutButton::Reset(index)));
        }
        "new" | "new-conflict" => {
            press(ShortcutButton::Add);
            commit_text(NAME_ID, "Scratch terminal");
            commit_text(COMMAND_ID, "alacritty --class scratch");
            let keys = if state == "new" {
                "Ctrl+Alt+Return"
            } else {
                "Ctrl+Return"
            };
            press(ShortcutButton::RecordDraft);
            finish_recording(Recorded::Combination(keys.into()));
        }
        "new-action" => {
            press(ShortcutButton::Add);
            choose(KIND_ID, 2);
        }
        "new-action-picked" => {
            press(ShortcutButton::Add);
            choose(KIND_ID, 2);
            pick_action("TileWindowLeft");
            set_action_menu_open(true);
        }
        "custom" | "edit" => {
            let mut guard = self::state().lock().unwrap();
            let state = &mut *guard;
            for (keys, action) in [
                ("Ctrl+Alt+t", "run kitty --single-instance"),
                ("Ctrl+Alt+z", "run /usr/bin/zathura"),
                ("Ctrl+Alt+b", "open firefox.desktop"),
                ("Ctrl+Alt+s", "run /usr/bin/otto-stash add"),
            ] {
                state.bindings.push(Binding::new(keys, action).resolved());
            }
            state.bindings.push(Binding {
                keys: "Ctrl+Alt+a".into(),
                action: "run alacritty --class scratch".into(),
                name: Some("Scratch terminal".into()),
                app: None,
            });
            state.group = Group::Custom;
            // A line selected, which the footer's Edit… acts on.
            let zathura = state
                .bindings
                .iter()
                .position(|b| b.action.contains("zathura"));
            state.selected = zathura;
            drop(guard);
            if let (Some(index), "edit") = (zathura, preview) {
                press(ShortcutButton::EditLine(index));
            }
        }
        _ => return false,
    }
    true
}

/// The Shortcuts row's label and its one button.
fn shortcuts_label() -> &'static str {
    otto_kit::t!("settings-shortcuts-row")
}

fn customise() -> &'static str {
    otto_kit::t!("settings-shortcuts-customise")
}

fn customise_buttons() -> &'static [&'static str] {
    static BUTTONS: OnceLock<Vec<&'static str>> = OnceLock::new();
    BUTTONS.get_or_init(|| vec![customise()])
}

/// A press on this pane's push buttons: Customise… puts the table up.
pub fn press_row(row: &str, button: &str) {
    if row == shortcuts_label() && button == customise() {
        open();
    }
}

pub fn build() -> Pane {
    Pane {
        name: otto_kit::t!("settings-pane-keyboard"),
        icon: "keyboard",
        intro: None,
        groups: vec![
            untitled(vec![
                Row::new(
                    otto_kit::t!("settings-key-repeat-delay"),
                    Control::Slider {
                        value: 300.0,
                        min: 100.0,
                        max: 1000.0,
                        readout: "300 ms".into(),
                    },
                )
                .id("keyboard_repeat_delay"),
                Row::new(
                    otto_kit::t!("settings-key-repeat-rate"),
                    Control::Slider {
                        value: 30.0,
                        min: 5.0,
                        max: 60.0,
                        readout: "30 / s".into(),
                    },
                )
                .id("keyboard_repeat_rate"),
                Row::new(
                    otto_kit::t!("settings-press-and-hold-accents"),
                    Control::Toggle(true),
                )
                .id("input.press_and_hold_accents"),
            ]),
            group(
                otto_kit::t!("settings-group-input-source"),
                super::keyboard_layouts::rows(),
            ),
            group(
                otto_kit::t!("settings-group-shortcuts"),
                vec![
                    Row::new(shortcuts_label(), Control::Button(customise_buttons()))
                        .detail(otto_kit::t!("settings-shortcuts-row-detail").to_string()),
                ],
            ),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tests share the process-wide state, so each puts it back to a
    /// known set first and they run one at a time.
    fn fresh(bindings: Vec<Binding>) -> std::sync::MutexGuard<'static, ()> {
        static SERIAL: Mutex<()> = Mutex::new(());
        let guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let mut state = state().lock().unwrap();
        state.bindings = bindings;
        state.query.clear();
        state.group = Group::ALL[0];
        state.offset = 0.0;
        state.hovered = None;
        state.selected = None;
        state.recording = None;
        state.conflict = None;
        state.draft = None;
        state.open = false;
        guard
    }

    fn binding_lines(view: &TableView) -> Vec<usize> {
        view.targets
            .iter()
            .filter_map(|t| match t {
                LineTarget::Binding(i) => Some(*i),
                _ => None,
            })
            .collect()
    }

    fn actions(view: &TableView) -> Vec<String> {
        binding_lines(view)
            .into_iter()
            .map(|i| bindings()[i].action.clone())
            .collect()
    }

    #[test]
    fn the_groups_are_listed_and_the_first_is_shown() {
        let _guard = fresh(shipped());
        let view = table_view();
        assert_eq!(
            view.groups,
            vec![
                Group::Launch,
                Group::Windows,
                Group::Apps,
                Group::Workspaces,
                Group::Capture,
                Group::Media
            ]
        );
        assert_eq!(view.table.selected_group, Some(0));
        assert_eq!(binding_lines(&view).len(), 4);

        select_group(Group::Media);
        let view = table_view();
        assert_eq!(view.table.selected_group, Some(5));
        assert_eq!(binding_lines(&view).len(), 9);
        assert_eq!(
            view.meaning(TableHit::Group(1)),
            Some(ShortcutHit::Group(Group::Windows))
        );
    }

    #[test]
    fn a_search_hides_empty_groups_and_moves_off_one_that_has_nothing() {
        let _guard = fresh(shipped());
        select_group(Group::Media);
        set_query("tile");
        let view = table_view();
        assert_eq!(view.groups, vec![Group::Windows]);
        assert_eq!(view.table.selected_group, Some(0));
        assert_eq!(actions(&view), vec!["TileWindowLeft", "TileWindowRight"]);

        set_query("XF86AudioMute");
        assert_eq!(actions(&table_view()), vec!["VolumeMute"]);

        // The group chosen before comes back with the full list.
        set_query("");
        assert_eq!(table_view().table.selected_group, Some(5));
    }

    #[test]
    fn a_press_on_the_keys_pill_edits_and_the_pointer_tints_it() {
        let _guard = fresh(shipped());
        let view = table_view();
        let first = binding_lines(&view)[0];
        let pill = TableHit::Button {
            line: 0,
            column: KEYS_COLUMN,
        };
        assert_eq!(
            view.meaning(pill),
            Some(ShortcutHit::Button(ShortcutButton::Edit(first)))
        );
        assert_eq!(
            view.meaning(TableHit::Row {
                line: 0,
                column: Some(0)
            }),
            Some(ShortcutHit::Row(first))
        );
        assert_eq!(view.control_at(pill), Some(ShortcutButton::Edit(first)));
        let tinted = |view: &TableView| {
            matches!(
                view.table.lines[0],
                Line::Row {
                    hovered: Some(KEYS_COLUMN),
                    ..
                }
            )
        };
        assert!(!tinted(&view));
        assert!(set_hovered(Some(ShortcutButton::Edit(first))));
        assert!(!set_hovered(Some(ShortcutButton::Edit(first))));
        assert!(tinted(&table_view()));
    }

    #[test]
    fn a_changed_line_alone_shows_reset_and_reset_restores_its_keys() {
        let _guard = fresh(shipped());
        select_group(Group::Windows);
        let index = bindings()
            .iter()
            .position(|b| b.action == "TileWindowRight")
            .unwrap();
        let line_of = |view: &TableView| {
            view.targets
                .iter()
                .position(|t| *t == LineTarget::Binding(index))
                .unwrap()
        };
        let reset_shown = |view: &TableView| match &view.table.lines[line_of(view)] {
            Line::Row { cells, .. } => matches!(cells[RESET_COLUMN], Cell::Icon { .. }),
            _ => false,
        };
        assert!(!reset_shown(&table_view()));

        press(ShortcutButton::Edit(index));
        finish_recording(Recorded::Combination("Ctrl+Alt+ArrowRight".into()));
        let view = table_view();
        assert!(reset_shown(&view));
        let button = TableHit::Button {
            line: line_of(&view),
            column: RESET_COLUMN,
        };
        assert_eq!(
            view.meaning(button),
            Some(ShortcutHit::Button(ShortcutButton::Reset(index)))
        );

        press(ShortcutButton::Reset(index));
        assert_eq!(bindings()[index].keys, "Ctrl+ArrowRight");
        assert!(!reset_shown(&table_view()));
    }

    #[test]
    fn a_shortcut_someone_added_has_no_keys_to_go_back_to() {
        let _guard = fresh(vec![Binding {
            keys: "Ctrl+Alt+t".into(),
            action: "run kitty".into(),
            name: Some("Terminal".into()),
            app: None,
        }]);
        select_group(Group::Custom);
        match &table_view().table.lines[0] {
            Line::Row { cells, .. } => assert_eq!(cells[RESET_COLUMN], Cell::Empty),
            line => panic!("not a row: {line:?}"),
        }
    }

    #[test]
    fn another_group_or_a_new_line_scrolls_back_to_the_top() {
        let _guard = fresh(shipped());
        take_scroll_reset();
        set_offset(80.0);
        assert_eq!(table_view().table.offset, 80.0);
        select_group(Group::Media);
        assert!(take_scroll_reset());
        assert!(!take_scroll_reset());
        press(ShortcutButton::Add);
        assert!(take_scroll_reset());
    }

    #[test]
    fn recording_keys_another_line_has_asks_before_taking_them() {
        let _guard = fresh(vec![
            Binding::new("Ctrl+q", "ApplicationSwitchQuit"),
            Binding::new("Ctrl+Tab", "ApplicationSwitchNext"),
        ]);
        press(ShortcutButton::Edit(1));
        assert_eq!(
            recording().map(|r| r.target),
            Some(RecordTarget::Binding(1))
        );
        finish_recording(Recorded::Combination("Ctrl+Q".into()));
        assert_eq!(recording(), None);
        // Unchanged until answered, with the question under the line.
        assert_eq!(bindings()[1].keys, "Ctrl+Tab");
        assert!(table_view().targets.contains(&LineTarget::Notice));

        press(ShortcutButton::Replace);
        assert_eq!(bindings()[1].keys, "Ctrl+Q");
        assert_eq!(bindings()[0].keys, "");
        assert!(!table_view().targets.contains(&LineTarget::Notice));
    }

    #[test]
    fn escape_leaves_the_keys_and_free_keys_are_taken_at_once() {
        let _guard = fresh(vec![Binding::new("Ctrl+q", "ApplicationSwitchQuit")]);
        press(ShortcutButton::Edit(0));
        finish_recording(Recorded::Listening);
        assert!(recording().is_some());
        finish_recording(Recorded::Cancelled);
        assert_eq!(bindings()[0].keys, "Ctrl+q");

        press(ShortcutButton::Edit(0));
        finish_recording(Recorded::Combination("Ctrl+Alt+q".into()));
        assert_eq!(bindings()[0].keys, "Ctrl+Alt+q");
    }

    /// The new line as the table shows it.
    fn draft_line() -> Option<Form> {
        let view = table_view();
        let line = view.targets.iter().position(|t| *t == LineTarget::Draft)?;
        match &view.table.lines[line] {
            Line::Form(form) => Some(form.clone()),
            _ => None,
        }
    }

    /// Whether the new line's Add is enabled.
    fn can_add() -> bool {
        draft_line().is_some_and(|form| {
            form.rows.iter().flatten().any(|item| {
                matches!(
                    item,
                    FormItem::Button {
                        id: ADD_ID,
                        enabled: true,
                        ..
                    }
                )
            })
        })
    }

    #[test]
    fn plus_writes_a_new_line_in_place_and_add_takes_it_once_complete() {
        let _guard = fresh(vec![Binding::new("Ctrl+Return", "open terminal")]);
        press(ShortcutButton::Add);
        // The line is at the top of Custom, listed while it is written.
        let view = table_view();
        assert_eq!(view.targets.first(), Some(&LineTarget::Draft));
        assert!(view.groups.contains(&Group::Custom));
        assert!(!can_add());

        commit_text(NAME_ID, "Scratch terminal");
        commit_text(COMMAND_ID, "alacritty --class scratch");
        press(ShortcutButton::RecordDraft);
        finish_recording(Recorded::Combination("Ctrl+Return".into()));
        assert!(can_add());
        // The keys are taken: a notice under the line says so before adding.
        let view = table_view();
        assert_eq!(view.targets.get(1), Some(&LineTarget::Notice));

        press(ShortcutButton::AddDraft);
        assert!(draft_line().is_none());
        let all = bindings();
        assert_eq!(all[0].keys, "");
        assert_eq!(all[1].action, "run alacritty --class scratch");
        assert_eq!(all[1].label(), "Scratch terminal");
        assert_eq!(all[1].group(), Group::Custom);
        assert_eq!(
            all[1].detail().as_deref(),
            Some("alacritty --class scratch")
        );
    }

    #[test]
    fn escape_drops_the_new_line_before_the_sheet() {
        let _guard = fresh(shipped());
        open();
        press(ShortcutButton::Add);
        close_sheet();
        assert!(draft_line().is_none());
        assert!(sheet().is_some());
        close_sheet();
        assert!(sheet().is_none());
    }

    #[test]
    fn an_otto_action_is_picked_from_a_menu_and_names_its_line() {
        let _guard = fresh(Vec::new());
        press(ShortcutButton::Add);
        choose(KIND_ID, 2);
        // No field: the action's pop-up is where the command was.
        assert!(sheet_fields().is_empty());
        let menu = action_menu();
        // Every action, under its group's heading.
        let actions = menu.iter().filter(|i| i.action_id().is_some()).count();
        assert_eq!(actions, shortcut_actions::BUILTINS.len());
        assert!(!can_add());
        pick_action("LockSession");
        press(ShortcutButton::RecordDraft);
        finish_recording(Recorded::Combination("Logo+l".into()));
        assert!(can_add());
        press(ShortcutButton::AddDraft);
        assert_eq!(bindings()[0].action, "LockSession");
        assert!(bindings()[0].name.is_none());
    }

    #[test]
    fn edit_writes_over_the_selected_line_in_place_and_save_keeps_it() {
        let _guard = fresh(vec![
            Binding::new("Ctrl+Alt+z", "run zathura"),
            Binding::new("Ctrl+Return", "open terminal"),
        ]);
        select_group(Group::Custom);
        // Edit… acts on the selected line, once there is one.
        let footer = |view: &TableView| view.table.footer.clone().unwrap();
        assert!(!footer(&table_view()).can_edit);
        select(0);
        let view = table_view();
        assert!(footer(&view).can_edit);
        assert_eq!(
            view.meaning(TableHit::Edit),
            Some(ShortcutHit::Button(ShortcutButton::EditLine(0)))
        );

        press(ShortcutButton::EditLine(0));
        // The form takes the line's place, prefilled.
        assert_eq!(table_view().targets, vec![LineTarget::Draft]);
        assert_eq!(field_value(COMMAND_ID), "zathura");
        assert!(field_value(NAME_ID).contains("zathura"));
        assert!(can_add());

        commit_text(NAME_ID, "Reader");
        commit_text(COMMAND_ID, "zathura --fork");
        press(ShortcutButton::RecordDraft);
        finish_recording(Recorded::Combination("Ctrl+Return".into()));
        // Keys another line has are flagged, and Save takes them over.
        assert_eq!(
            table_view().targets,
            vec![LineTarget::Draft, LineTarget::Notice]
        );
        press(ShortcutButton::AddDraft);
        let all = bindings();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].action, "run zathura --fork");
        assert_eq!(all[0].label(), "Reader");
        assert_eq!(all[0].keys, "Ctrl+Return");
        assert_eq!(all[1].keys, "");
        assert!(draft_line().is_none());
    }

    #[test]
    fn one_form_at_a_time_and_escape_drops_it_before_the_sheet() {
        let _guard = fresh(vec![Binding::new("Ctrl+Alt+z", "run zathura")]);
        open();
        press(ShortcutButton::Add);
        // Editing a line drops the new one, without adding it.
        press(ShortcutButton::EditLine(0));
        assert_eq!(bindings().len(), 1);
        assert_eq!(table_view().targets, vec![LineTarget::Draft]);
        close_sheet();
        assert!(draft_line().is_none());
        assert_eq!(bindings()[0].action, "run zathura");
        assert!(sheet().is_some());
    }

    #[test]
    fn one_of_ottos_actions_is_edited_as_an_action() {
        let _guard = fresh(vec![Binding::new("Ctrl+q", "ApplicationSwitchQuit")]);
        press(ShortcutButton::EditLine(0));
        assert!(sheet_fields().is_empty());
        // Its pop-up shows it, checked.
        assert!(action_menu()
            .iter()
            .any(|i| i.action_id() == Some("ApplicationSwitchQuit") && i.checked == Some(true)));
        press(ShortcutButton::AddDraft);
        // Saved unchanged, it keeps its group and has no name of its own.
        let line = &bindings()[0];
        assert_eq!(line.action, "ApplicationSwitchQuit");
        assert!(line.name.is_none());
    }

    #[test]
    fn custom_lines_are_listed_by_title_with_their_command_under_it() {
        let _guard = fresh(vec![
            Binding::new("Ctrl+Alt+z", "run zathura"),
            Binding::new("Ctrl+Alt+a", "run /usr/bin/alacritty --class scratch"),
            Binding::new("Ctrl+Space", "run /usr/bin/otto-launcher"),
        ]);
        select_group(Group::Custom);
        let view = table_view();
        let titles: Vec<String> = view
            .table
            .lines
            .iter()
            .map(|line| match line {
                Line::Row { cells, .. } => match &cells[0] {
                    Cell::Titled { title, detail } => format!("{title} | {detail}"),
                    other => format!("{other:?}"),
                },
                other => format!("{other:?}"),
            })
            .collect();
        // Otto's own launcher is named by the registry and is not custom.
        assert_eq!(titles.len(), 2);
        assert!(titles[0].contains("alacritty --class scratch"));
        assert!(titles[0].ends_with("/usr/bin/alacritty --class scratch"));
        assert!(titles[1].contains("zathura"));
        assert!(table_view().table.lines.len() == 2);
        // The command is searchable.
        set_query("class scratch");
        assert_eq!(table_view().table.lines.len(), 1);
    }

    #[test]
    fn minus_removes_the_selected_line_and_restore_brings_the_set_back() {
        let _guard = fresh(shipped());
        select(0);
        press(ShortcutButton::Remove);
        assert_eq!(bindings().len(), shipped().len() - 1);
        press(ShortcutButton::Restore);
        assert_eq!(bindings(), shipped());
    }

    #[test]
    fn customise_opens_the_sheet_and_done_or_escape_puts_it_away() {
        let _guard = fresh(shipped());
        assert!(sheet().is_none());
        press_row(shortcuts_label(), customise());
        assert!(sheet().is_some_and(|view| view.table.is_some()));
        close_sheet();
        assert!(sheet().is_none());

        // Done, in the table's footer, puts it away too, and stops a line
        // listening.
        open();
        press(ShortcutButton::Edit(0));
        assert!(recording().is_some());
        let view = table_view();
        assert_eq!(
            view.meaning(TableHit::Done),
            Some(ShortcutHit::Button(ShortcutButton::Done))
        );
        press(ShortcutButton::Done);
        assert!(sheet().is_none());
        assert!(recording().is_none());
    }
}
