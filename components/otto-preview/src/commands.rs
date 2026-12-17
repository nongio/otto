//! Studio's commands, in one list: the menus in the top bar, the keys and the
//! keyboard shortcuts sheet all read it, so a key the menu shows is a key
//! that works, and the sheet lists every one.

use otto_kit::app_menu::{Menu, MenuEntry};
use otto_kit::Modifiers;
use smithay_client_toolkit::seat::keyboard::Keysym;

use crate::chrome::Tool;
use crate::editing::MarkupTool;
use crate::viewer::Viewer;

/// Something the window does, from a menu or a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Close,
    Save,
    SaveAs,
    Undo,
    Redo,
    Copy,
    SelectAll,
    Pen,
    ShowMarks,
    DeleteMark,
    Markup,
    MarkupSelect,
    MarkupHighlight,
    MarkupUnderline,
    MarkupStrikeOut,
    MarkupDraw,
    MarkupText,
    MarkupSignature,
    NewSignature,
    SignatureFromPhoto,
    ManageSignatures,
    DeleteSelection,
    ZoomIn,
    ZoomOut,
    ZoomFit,
    PreviousPage,
    NextPage,
    Sidebar,
    Chat,
    Shortcuts,
}

const ALL: [Command; 30] = [
    Command::Close,
    Command::Save,
    Command::SaveAs,
    Command::Undo,
    Command::Redo,
    Command::Copy,
    Command::SelectAll,
    Command::Pen,
    Command::ShowMarks,
    Command::DeleteMark,
    Command::Markup,
    Command::MarkupSelect,
    Command::MarkupHighlight,
    Command::MarkupUnderline,
    Command::MarkupStrikeOut,
    Command::MarkupDraw,
    Command::MarkupText,
    Command::MarkupSignature,
    Command::NewSignature,
    Command::SignatureFromPhoto,
    Command::ManageSignatures,
    Command::DeleteSelection,
    Command::ZoomIn,
    Command::ZoomOut,
    Command::ZoomFit,
    Command::PreviousPage,
    Command::NextPage,
    Command::Sidebar,
    Command::Chat,
    Command::Shortcuts,
];

impl Command {
    /// What the menu item says when it is picked.
    pub fn id(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Save => "save",
            Self::SaveAs => "save_as",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::Copy => "copy",
            Self::SelectAll => "select_all",
            Self::Pen => "pen",
            Self::ShowMarks => "show_marks",
            Self::DeleteMark => "delete_mark",
            Self::Markup => "markup",
            Self::MarkupSelect => "markup_select",
            Self::MarkupHighlight => "markup_highlight",
            Self::MarkupUnderline => "markup_underline",
            Self::MarkupStrikeOut => "markup_strike_out",
            Self::MarkupDraw => "markup_draw",
            Self::MarkupText => "markup_text",
            Self::MarkupSignature => "markup_signature",
            Self::NewSignature => "new_signature",
            Self::SignatureFromPhoto => "signature_from_photo",
            Self::ManageSignatures => "manage_signatures",
            Self::DeleteSelection => "delete_selection",
            Self::ZoomIn => "zoom_in",
            Self::ZoomOut => "zoom_out",
            Self::ZoomFit => "zoom_fit",
            Self::PreviousPage => "previous_page",
            Self::NextPage => "next_page",
            Self::Sidebar => "sidebar",
            Self::Chat => "chat",
            Self::Shortcuts => "shortcuts",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        ALL.into_iter().find(|command| command.id() == id)
    }

    pub fn label(self) -> String {
        match self {
            Self::Close => otto_kit::t_owned!("studio-close"),
            Self::Save => otto_kit::t_owned!("studio-save"),
            Self::SaveAs => otto_kit::t_owned!("studio-save-as"),
            Self::Undo => otto_kit::t_owned!("studio-undo"),
            Self::Redo => otto_kit::t_owned!("studio-redo"),
            Self::Copy => otto_kit::t_owned!("studio-copy"),
            Self::SelectAll => otto_kit::t_owned!("studio-select-all"),
            Self::Pen => otto_kit::t_owned!("studio-pen"),
            Self::ShowMarks => otto_kit::t_owned!("studio-show-marks"),
            Self::DeleteMark => otto_kit::t_owned!("studio-delete-mark"),
            Self::Markup => otto_kit::t_owned!("studio-markup"),
            Self::MarkupSelect => otto_kit::t_owned!("studio-markup-select"),
            Self::MarkupHighlight => otto_kit::t_owned!("studio-markup-highlight"),
            Self::MarkupUnderline => otto_kit::t_owned!("studio-markup-underline"),
            Self::MarkupStrikeOut => otto_kit::t_owned!("studio-markup-strike-out"),
            Self::MarkupDraw => otto_kit::t_owned!("studio-markup-draw"),
            Self::MarkupText => otto_kit::t_owned!("studio-markup-text"),
            Self::MarkupSignature => otto_kit::t_owned!("studio-markup-signature"),
            Self::NewSignature => otto_kit::t_owned!("studio-new-signature"),
            Self::SignatureFromPhoto => otto_kit::t_owned!("studio-signature-from-photo"),
            Self::ManageSignatures => otto_kit::t_owned!("studio-manage-signatures"),
            Self::DeleteSelection => otto_kit::t_owned!("studio-delete-selection"),
            Self::ZoomIn => otto_kit::t_owned!("studio-zoom-in"),
            Self::ZoomOut => otto_kit::t_owned!("studio-zoom-out"),
            Self::ZoomFit => otto_kit::t_owned!("studio-zoom-fit"),
            Self::PreviousPage => otto_kit::t_owned!("studio-previous-page"),
            Self::NextPage => otto_kit::t_owned!("studio-next-page"),
            Self::Sidebar => otto_kit::t_owned!("studio-sidebar"),
            Self::Chat => otto_kit::t_owned!("studio-chat"),
            Self::Shortcuts => otto_kit::t_owned!("studio-shortcuts"),
        }
    }

    /// Its key, as the menu and the sheet write it. Cmd works wherever Ctrl
    /// does: Otto hands it to apps as either.
    pub fn shortcut(self) -> Option<&'static str> {
        Some(match self {
            Self::Close => "Ctrl+W",
            Self::Save => "Ctrl+S",
            Self::SaveAs => "Ctrl+Shift+S",
            Self::Undo => "Ctrl+Z",
            Self::Redo => "Ctrl+Y",
            Self::Copy => "Ctrl+C",
            Self::SelectAll => "Ctrl+A",
            Self::Pen => "Ctrl+Shift+A",
            Self::ShowMarks => "Ctrl+Shift+H",
            Self::DeleteMark => "Backspace",
            Self::Markup => "Ctrl+Shift+E",
            Self::DeleteSelection => "Delete",
            Self::ZoomIn => "Ctrl++",
            Self::ZoomOut => "Ctrl+-",
            Self::ZoomFit => "Ctrl+0",
            Self::PreviousPage => "PageUp",
            Self::NextPage => "PageDown",
            Self::Sidebar
            | Self::MarkupSelect
            | Self::MarkupHighlight
            | Self::MarkupUnderline
            | Self::MarkupStrikeOut
            | Self::MarkupDraw
            | Self::MarkupText
            | Self::MarkupSignature
            | Self::NewSignature
            | Self::SignatureFromPhoto
            | Self::ManageSignatures => return None,
            Self::Chat => "Ctrl+K",
            Self::Shortcuts => "Ctrl+/",
        })
    }

    /// The toolbar button that does the same, run through it so a menu and
    /// a click cannot differ.
    pub fn tool(self) -> Option<Tool> {
        Some(match self {
            Self::Undo => Tool::Undo,
            Self::Save => Tool::Save,
            Self::Redo => Tool::Redo,
            Self::Pen => Tool::Mark,
            Self::ShowMarks => Tool::ShowMarks,
            Self::Markup => Tool::Markup,
            Self::ZoomIn => Tool::ZoomIn,
            Self::ZoomOut => Tool::ZoomOut,
            Self::ZoomFit => Tool::ZoomFit,
            Self::PreviousPage => Tool::PreviousPage,
            Self::NextPage => Tool::NextPage,
            Self::Sidebar => Tool::Sidebar,
            Self::Chat => Tool::Chat,
            _ => return None,
        })
    }

    /// The command a toolbar button runs, for its tooltip.
    pub fn for_tool(tool: Tool) -> Self {
        match tool {
            Tool::ZoomOut => Self::ZoomOut,
            Tool::ZoomFit => Self::ZoomFit,
            Tool::ZoomIn => Self::ZoomIn,
            Tool::PreviousPage => Self::PreviousPage,
            Tool::NextPage => Self::NextPage,
            Tool::Sidebar => Self::Sidebar,
            Tool::Chat => Self::Chat,
            Tool::Mark => Self::Pen,
            Tool::ShowMarks => Self::ShowMarks,
            Tool::Undo => Self::Undo,
            Tool::Redo => Self::Redo,
            Tool::Markup => Self::Markup,
            Tool::Save => Self::Save,
        }
    }

    /// The markup strip's tool it picks, run through the strip's own path
    /// so a menu and a click cannot differ.
    pub fn markup_tool(self) -> Option<MarkupTool> {
        Some(match self {
            Self::MarkupSelect => MarkupTool::Select,
            Self::MarkupHighlight => MarkupTool::Highlight,
            Self::MarkupUnderline => MarkupTool::Underline,
            Self::MarkupStrikeOut => MarkupTool::StrikeOut,
            Self::MarkupDraw => MarkupTool::Draw,
            Self::MarkupText => MarkupTool::Text,
            Self::MarkupSignature => MarkupTool::Signature,
            _ => return None,
        })
    }

    /// The command that picks a markup tool, for its tooltip.
    pub fn for_markup_tool(tool: MarkupTool) -> Self {
        match tool {
            MarkupTool::Select => Self::MarkupSelect,
            MarkupTool::Highlight => Self::MarkupHighlight,
            MarkupTool::Underline => Self::MarkupUnderline,
            MarkupTool::StrikeOut => Self::MarkupStrikeOut,
            MarkupTool::Draw => Self::MarkupDraw,
            MarkupTool::Text => Self::MarkupText,
            MarkupTool::Signature => Self::MarkupSignature,
        }
    }

    /// What its tooltip says: its label, and its key when it has one.
    pub fn tip(self, anchor: otto_kit::skia::Rect) -> otto_kit::components::tooltip::Tip {
        otto_kit::components::tooltip::Tip::new(self.label(), anchor).with_shortcut(self.shortcut())
    }

    /// Whether it can run on `viewer` now.
    fn enabled(self, viewer: &Viewer) -> bool {
        match self {
            Self::Copy => viewer.has_selection() || viewer.chat_selection,
            Self::DeleteMark => !viewer.marks.pending().is_empty(),
            Self::DeleteSelection => viewer
                .editing
                .as_ref()
                .is_some_and(|editing| editing.selected.is_some()),
            Self::Close | Self::SelectAll | Self::Shortcuts => true,
            Self::SaveAs => viewer.editable(),
            Self::NewSignature | Self::SignatureFromPhoto | Self::ManageSignatures => {
                viewer.tool_enabled(Tool::Markup)
            }
            command if command.markup_tool().is_some() => viewer.tool_enabled(Tool::Markup),
            command => command.tool().is_none_or(|tool| viewer.tool_enabled(tool)),
        }
    }

    /// Whether it is on, for the ones that are toggles.
    fn checked(self, viewer: &Viewer) -> Option<bool> {
        match self {
            Self::Pen => Some(viewer.marking),
            Self::ShowMarks => Some(!viewer.marks_hidden),
            Self::Markup => Some(viewer.markup.is_some()),
            Self::Sidebar => Some(viewer.sidebar_open()),
            Self::Chat => Some(viewer.chat_open),
            command => command
                .markup_tool()
                .map(|tool| viewer.markup == Some(tool)),
        }
    }

    fn entry(self, viewer: &Viewer) -> MenuEntry {
        let mut entry = MenuEntry::item(self.id(), self.label()).enabled(self.enabled(viewer));
        if let Some(shortcut) = self.shortcut() {
            entry = entry.with_shortcut(shortcut);
        }
        if let Some(checked) = self.checked(viewer) {
            entry = entry.checked(checked);
        }
        entry
    }
}

/// The menus as they read for `viewer` now.
pub fn menus(viewer: &Viewer) -> Vec<Menu> {
    sections()
        .into_iter()
        .map(|(title, groups)| {
            let mut items = Vec::new();
            for group in groups {
                if !items.is_empty() {
                    items.push(MenuEntry::Separator);
                }
                items.extend(group.into_iter().map(|command| command.entry(viewer)));
            }
            Menu::new(title, items)
        })
        .collect()
}

/// The menus' titles and their commands, in groups split by separators.
fn sections() -> Vec<(String, Vec<Vec<Command>>)> {
    use Command::*;
    vec![
        (
            otto_kit::t_owned!("studio-menu-file"),
            vec![vec![Save, SaveAs], vec![Close]],
        ),
        (
            otto_kit::t_owned!("studio-menu-edit"),
            vec![
                vec![Undo, Redo],
                vec![Copy, SelectAll],
                vec![DeleteSelection],
            ],
        ),
        (
            otto_kit::t_owned!("studio-menu-markup"),
            vec![
                vec![Markup],
                vec![
                    MarkupSelect,
                    MarkupHighlight,
                    MarkupUnderline,
                    MarkupStrikeOut,
                    MarkupDraw,
                    MarkupText,
                    MarkupSignature,
                ],
                vec![NewSignature, SignatureFromPhoto, ManageSignatures],
            ],
        ),
        (
            otto_kit::t_owned!("studio-menu-marks"),
            vec![vec![Pen, ShowMarks], vec![DeleteMark]],
        ),
        (
            otto_kit::t_owned!("studio-menu-view"),
            vec![
                vec![ZoomIn, ZoomOut, ZoomFit],
                vec![PreviousPage, NextPage],
                vec![Sidebar, Chat],
            ],
        ),
        (
            otto_kit::t_owned!("studio-menu-help"),
            vec![vec![Shortcuts]],
        ),
    ]
}

/// The command a key runs from anywhere in the window, chat or not; the
/// document's own keys (scrolling, zoom, copy) stay with the viewer.
pub fn global_key(keysym: Keysym, modifiers: Modifiers) -> Option<Command> {
    let ctrl = modifiers.ctrl || modifiers.logo;
    if !ctrl || modifiers.alt {
        return None;
    }
    match (keysym, modifiers.shift) {
        (Keysym::k | Keysym::K, false) => Some(Command::Chat),
        (Keysym::a | Keysym::A, true) => Some(Command::Pen),
        (Keysym::h | Keysym::H, true) => Some(Command::ShowMarks),
        (Keysym::e | Keysym::E, true) => Some(Command::Markup),
        (Keysym::slash | Keysym::question, _) => Some(Command::Shortcuts),
        _ => None,
    }
}

/// The command a key runs with the document focused: the file's versions.
pub fn document_key(keysym: Keysym, modifiers: Modifiers) -> Option<Command> {
    let ctrl = modifiers.ctrl || modifiers.logo;
    if !ctrl || modifiers.alt {
        return None;
    }
    match (keysym, modifiers.shift) {
        (Keysym::z | Keysym::Z, false) => Some(Command::Undo),
        (Keysym::z | Keysym::Z, true) | (Keysym::y | Keysym::Y, false) => Some(Command::Redo),
        _ => None,
    }
}

/// What the keyboard shortcuts sheet lists: every menu's commands with a
/// key, then the keys that are no menu's.
pub fn sheet() -> Vec<(String, Vec<(String, String)>)> {
    let mut sheet: Vec<(String, Vec<(String, String)>)> = sections()
        .into_iter()
        .map(|(title, groups)| {
            let rows = groups
                .into_iter()
                .flatten()
                .filter_map(|command| Some((command.label(), command.shortcut()?.to_owned())))
                .collect();
            (title, rows)
        })
        .filter(|(_, rows): &(String, Vec<_>)| !rows.is_empty())
        .collect();
    // Redo has a second key the menu has no room for.
    let redo = Command::Redo.label();
    for (_, rows) in &mut sheet {
        for (label, keys) in rows.iter_mut() {
            if *label == redo {
                keys.push_str(" · Ctrl+Shift+Z");
            }
        }
    }
    sheet.push((
        otto_kit::t_owned!("studio-sheet-document"),
        vec![
            (
                otto_kit::t_owned!("studio-sheet-scroll"),
                "↑ ↓ ← →".to_owned(),
            ),
            (otto_kit::t_owned!("studio-sheet-page"), "Space".to_owned()),
            (
                otto_kit::t_owned!("studio-sheet-ends"),
                "Home End".to_owned(),
            ),
            (
                otto_kit::t_owned!("studio-sheet-zoom-pointer"),
                "Ctrl+Scroll".to_owned(),
            ),
            (otto_kit::t_owned!("studio-sheet-stop"), "Esc".to_owned()),
            (
                otto_kit::t_owned!("studio-sheet-next-field"),
                "Tab".to_owned(),
            ),
        ],
    ));
    sheet.push((
        otto_kit::t_owned!("studio-sheet-chat"),
        vec![
            (otto_kit::t_owned!("studio-sheet-send"), "Enter".to_owned()),
            (
                otto_kit::t_owned!("studio-sheet-dictate"),
                "Ctrl+D".to_owned(),
            ),
            (
                otto_kit::t_owned!("studio-sheet-stop-agent"),
                "Ctrl+C".to_owned(),
            ),
            (
                otto_kit::t_owned!("studio-sheet-to-document"),
                "Esc".to_owned(),
            ),
        ],
    ));
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mods(ctrl: bool, shift: bool, logo: bool) -> Modifiers {
        Modifiers {
            ctrl,
            shift,
            logo,
            ..Modifiers::default()
        }
    }

    #[test]
    fn every_command_reads_back_from_its_id() {
        for command in ALL {
            assert_eq!(Command::from_id(command.id()), Some(command));
        }
    }

    #[test]
    fn every_button_and_markup_tool_runs_its_own_command() {
        for command in ALL {
            if let Some(tool) = command.tool() {
                assert_eq!(Command::for_tool(tool), command);
            }
            if let Some(tool) = command.markup_tool() {
                assert_eq!(Command::for_markup_tool(tool), command);
            }
        }
        for tool in MarkupTool::ALL {
            assert_eq!(Command::for_markup_tool(tool).markup_tool(), Some(tool));
        }
    }

    #[test]
    fn the_markup_menu_lists_every_tool_and_the_signature_commands() {
        let (_, groups) = sections()
            .into_iter()
            .find(|(_, groups)| groups.iter().flatten().any(|c| *c == Command::MarkupSelect))
            .expect("a menu with the markup tools");
        let listed: Vec<Command> = groups.into_iter().flatten().collect();
        assert_eq!(listed.first(), Some(&Command::Markup));
        assert!(listed.ends_with(&[
            Command::NewSignature,
            Command::SignatureFromPhoto,
            Command::ManageSignatures
        ]));
        for tool in MarkupTool::ALL {
            assert!(listed.contains(&Command::for_markup_tool(tool)), "{tool:?}");
        }
    }

    #[test]
    fn undo_and_redo_answer_ctrl_and_cmd() {
        for (ctrl, logo) in [(true, false), (false, true)] {
            assert_eq!(
                document_key(Keysym::z, mods(ctrl, false, logo)),
                Some(Command::Undo)
            );
            assert_eq!(
                document_key(Keysym::Z, mods(ctrl, true, logo)),
                Some(Command::Redo)
            );
            assert_eq!(
                document_key(Keysym::y, mods(ctrl, false, logo)),
                Some(Command::Redo)
            );
        }
        assert_eq!(document_key(Keysym::z, mods(false, false, false)), None);
    }

    #[test]
    fn the_pen_the_marks_the_chat_and_the_sheet_have_keys() {
        let ctrl_shift = mods(true, true, false);
        assert_eq!(global_key(Keysym::A, ctrl_shift), Some(Command::Pen));
        assert_eq!(global_key(Keysym::H, ctrl_shift), Some(Command::ShowMarks));
        assert_eq!(
            global_key(Keysym::k, mods(false, false, true)),
            Some(Command::Chat)
        );
        assert_eq!(
            global_key(Keysym::slash, mods(true, false, false)),
            Some(Command::Shortcuts)
        );
        // Ctrl+A without Shift is the document's select all.
        assert_eq!(global_key(Keysym::a, mods(true, false, false)), None);
    }

    #[test]
    fn the_pen_is_offered_only_with_the_chat_open() {
        let mut viewer = Viewer::new(std::path::PathBuf::from("/tmp/a.png"), (960.0, 720.0));
        assert!(!Command::Pen.enabled(&viewer));
        viewer.toggle_chat();
        // Open, it waits only for something on screen to point at.
        assert_eq!(
            Command::Pen.enabled(&viewer),
            viewer.marking || !viewer.frames().is_empty()
        );
        assert_eq!(Command::for_tool(Tool::Mark), Command::Pen);
    }

    #[test]
    fn every_key_a_menu_shows_reads_as_a_shortcut() {
        for command in ALL {
            if let Some(shortcut) = command.shortcut() {
                assert!(
                    otto_kit::app_menu::Shortcut::parse(shortcut).is_some(),
                    "{shortcut}"
                );
            }
        }
    }
}
