//! Key combinations: written the way Otto's shortcut table reads them, shown
//! the way people read them, and recorded from the keys a person presses.
//!
//! A combination is text: modifiers in a fixed order joined by `+`, then one
//! xkb key name, as in `Ctrl+Shift+q` or `Logo+Return`. That is the syntax
//! the compositor's `[keyboard_shortcuts]` table takes. [`shortcut`] turns
//! it into the [`Shortcut`] menus show, so it is drawn in their glyphs
//! (`⌃⇧Q`, [`glyphs`]); [`display_words`] writes it in words
//! (`Ctrl+Shift+Q`), for searching and reading aloud; and [`record`] is
//! the decision a shortcut recorder makes on each key press. Holding the
//! keyboard while recording is [`crate::key_capture`]'s job.

// Rust guideline compliant 2026-02-21

use crate::app_menu::Shortcut;

/// Modifiers held with a key, in the order a combination writes them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// The logo key, which the config also accepts as Super, Meta, Win or
    /// Command.
    pub logo: bool,
}

impl Modifiers {
    /// Whether no modifier is held.
    pub fn is_empty(self) -> bool {
        self == Self::default()
    }

    /// The modifiers as the leading part of a combination, `Ctrl+Shift+`.
    pub fn prefix(self) -> String {
        self.names().map(|name| format!("{name}+")).collect()
    }

    /// The modifiers with `key`, as menus show a shortcut. An empty key
    /// gives the modifiers alone (`⌃⇧`), what a recorder shows while it
    /// waits for the key that completes the combination.
    pub fn with_key(self, key: impl Into<String>) -> Shortcut {
        Shortcut {
            ctrl: self.ctrl,
            alt: self.alt,
            shift: self.shift,
            cmd: self.logo,
            key: key.into(),
        }
    }

    /// The modifiers as their keycaps read, `Ctrl+Shift+`.
    pub fn words(self) -> String {
        self.names()
            .map(|name| format!("{}+", word_for_modifier(name)))
            .collect()
    }

    fn names(self) -> impl Iterator<Item = &'static str> {
        [
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
            (self.logo, "Logo"),
        ]
        .into_iter()
        .filter(|(held, _)| *held)
        .map(|(_, name)| name)
    }
}

/// A pressed combination written the way the compositor's trigger parser
/// reads it.
///
/// `key` is the xkb name of the keysym the press produced. Letters are
/// written lower case: the compositor folds a letter's case before matching.
/// Everything else keeps the name xkb gave it, since that is what the
/// compositor compares against: Shift+Tab arrives as `ISO_Left_Tab`.
///
/// # Examples
///
/// ```
/// use otto_kit::key_combo::{combination, Modifiers};
///
/// let held = Modifiers { ctrl: true, shift: true, ..Modifiers::default() };
/// assert_eq!(combination(held, "Q"), "Ctrl+Shift+q");
/// ```
pub fn combination(modifiers: Modifiers, key: &str) -> String {
    let key = if key.len() == 1 && key.chars().all(|c| c.is_ascii_alphabetic()) {
        key.to_ascii_lowercase()
    } else {
        key.to_string()
    };
    format!("{}{key}", modifiers.prefix())
}

/// What a recorder does with one key press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recorded {
    /// A modifier went down: keep listening, showing what is held.
    Listening,
    /// Escape on its own: stop without a change.
    Cancelled,
    /// Backspace on its own: the combination is removed.
    Cleared,
    /// A key completed the combination, written as [`combination`] does.
    Combination(String),
}

/// The decision a shortcut recorder makes on a key press.
///
/// `held` is the modifiers down with the key, `key` the xkb name of its
/// keysym, and `is_modifier` whether the key is itself a modifier. Escape and
/// Backspace on their own are the two answers a recorder keeps for itself; a
/// shortcut on either bare key is not one worth having.
pub fn record(held: Modifiers, key: &str, is_modifier: bool) -> Recorded {
    if is_modifier {
        return Recorded::Listening;
    }
    match key {
        "Escape" if held.is_empty() => Recorded::Cancelled,
        "BackSpace" if held.is_empty() => Recorded::Cleared,
        key => Recorded::Combination(combination(held, key)),
    }
}

/// A combination split into its modifiers and its key, with every spelling
/// the compositor accepts brought to one: modifier aliases, `Esc`, the
/// `Arrow` names, and a letter's case.
fn canonical(combo: &str) -> Option<(Modifiers, String)> {
    let parts: Vec<&str> = combo.split('+').map(str::trim).collect();
    let (key, mods) = parts.split_last()?;
    if key.is_empty() {
        return None;
    }
    let mut held = Modifiers::default();
    for modifier in mods {
        match modifier.to_ascii_lowercase().as_str() {
            "ctrl" | "control" | "primary" => held.ctrl = true,
            "alt" => held.alt = true,
            "shift" => held.shift = true,
            "logo" | "super" | "meta" | "win" | "command" => held.logo = true,
            _ => return None,
        }
    }
    let key = match *key {
        "Esc" => "Escape",
        "ArrowUp" => "Up",
        "ArrowDown" => "Down",
        "ArrowLeft" => "Left",
        "ArrowRight" => "Right",
        "Page_Up" => "Prior",
        "Page_Down" => "Next",
        other => other,
    };
    Some((held, key.to_ascii_lowercase()))
}

/// Whether two combinations name the same keys, however each is spelled.
///
/// Text that is not a combination matches nothing, itself included.
pub fn same(a: &str, b: &str) -> bool {
    match (canonical(a), canonical(b)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// A modifier as its keycap reads.
fn word_for_modifier(name: &str) -> &'static str {
    match name {
        "Ctrl" => crate::t!("key-name-ctrl"),
        "Alt" => crate::t!("key-name-alt"),
        "Shift" => crate::t!("key-name-shift"),
        _ => crate::t!("key-name-super"),
    }
}

/// A key the way [`Shortcut`] spells it, so its glyph is the one menus
/// draw: `↩` for Return, `⇞` for Page Up, the arrows. Keys with no glyph are
/// written as [`key_word`] writes them.
fn shortcut_key(key: &str) -> String {
    let named = match key {
        "Return" | "KP_Enter" => "Return",
        "Tab" | "ISO_Left_Tab" => "Tab",
        "Escape" | "Esc" => "Esc",
        "BackSpace" => "Backspace",
        "Prior" | "Page_Up" => "PageUp",
        "Next" | "Page_Down" => "PageDown",
        "Up" | "ArrowUp" => "Up",
        "Down" | "ArrowDown" => "Down",
        "Left" | "ArrowLeft" => "Left",
        "Right" | "ArrowRight" => "Right",
        _ => return key_word(key),
    };
    named.to_string()
}

/// A key's name as people read it: an arrow for the arrow keys, the
/// keycap's word for the other named keys, the character for punctuation,
/// and the letter in upper case.
pub fn key_word(key: &str) -> String {
    let symbol = match key {
        "Up" | "ArrowUp" => Some("\u{2191}"),
        "Down" | "ArrowDown" => Some("\u{2193}"),
        "Left" | "ArrowLeft" => Some("\u{2190}"),
        "Right" | "ArrowRight" => Some("\u{2192}"),
        "grave" => Some("`"),
        "period" => Some("."),
        "comma" => Some(","),
        "minus" => Some("-"),
        "equal" => Some("="),
        "plus" => Some("+"),
        "slash" => Some("/"),
        "backslash" => Some("\\"),
        "semicolon" => Some(";"),
        "apostrophe" => Some("'"),
        "bracketleft" => Some("["),
        "bracketright" => Some("]"),
        _ => None,
    };
    if let Some(symbol) = symbol {
        return symbol.to_string();
    }
    let word = match key {
        "space" => Some(crate::t!("key-name-space")),
        "Return" | "KP_Enter" => Some(crate::t!("key-name-return")),
        "Tab" | "ISO_Left_Tab" => Some(crate::t!("key-name-tab")),
        "Prior" | "Page_Up" => Some(crate::t!("key-name-page-up")),
        "Next" | "Page_Down" => Some(crate::t!("key-name-page-down")),
        "BackSpace" => Some(crate::t!("key-name-backspace")),
        "Delete" => Some(crate::t!("key-name-delete")),
        "Home" => Some(crate::t!("key-name-home")),
        "End" => Some(crate::t!("key-name-end")),
        "Escape" | "Esc" => Some(crate::t!("key-name-escape")),
        "XF86MonBrightnessUp" => Some(crate::t!("key-name-brightness-up")),
        "XF86MonBrightnessDown" => Some(crate::t!("key-name-brightness-down")),
        "XF86AudioRaiseVolume" => Some(crate::t!("key-name-volume-up")),
        "XF86AudioLowerVolume" => Some(crate::t!("key-name-volume-down")),
        "XF86AudioMute" => Some(crate::t!("key-name-mute")),
        "XF86AudioMicMute" => Some(crate::t!("key-name-mic-mute")),
        "XF86AudioPlay" => Some(crate::t!("key-name-play")),
        "XF86AudioPause" => Some(crate::t!("key-name-pause")),
        "XF86AudioNext" => Some(crate::t!("key-name-next-track")),
        "XF86AudioPrev" => Some(crate::t!("key-name-previous-track")),
        "XF86AudioStop" => Some(crate::t!("key-name-stop")),
        _ => None,
    };
    if let Some(word) = word {
        return word.to_string();
    }
    if let Some(rest) = key.strip_prefix("XF86") {
        return spaced_words(rest);
    }
    if key.chars().count() == 1 {
        return key.to_uppercase();
    }
    key.to_string()
}

/// `LaunchMail` as `Launch Mail`: an XF86 key with no name of its own.
fn spaced_words(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (i, c) in name.chars().enumerate() {
        if i > 0 && c.is_ascii_uppercase() {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// A combination as a menu's [`Shortcut`], for drawing it in the glyphs
/// menus and tooltips use. `None` for text that is not a combination.
///
/// # Examples
///
/// ```
/// use otto_kit::key_combo::shortcut;
///
/// assert_eq!(shortcut("Ctrl+Shift+q").unwrap().glyphs(), "\u{2303}\u{21E7}Q");
/// assert_eq!(shortcut("Logo+Return").unwrap().glyphs(), "\u{2318}\u{21A9}");
/// ```
pub fn shortcut(combo: &str) -> Option<Shortcut> {
    let (held, _) = canonical(combo)?;
    let key = combo.rsplit('+').next()?.trim();
    Some(held.with_key(shortcut_key(key)))
}

/// A combination in the glyphs menus show it in (see [`Shortcut::glyphs`]),
/// or the text as it is when it is not one.
pub fn glyphs(combo: &str) -> String {
    shortcut(combo).map_or_else(|| combo.to_string(), |s| s.glyphs())
}

/// A combination in words, the modifiers and the key joined by `+`: what
/// search matches besides the symbols, and what is read aloud.
///
/// # Examples
///
/// ```
/// use otto_kit::key_combo::display_words;
///
/// assert_eq!(display_words("Ctrl+Shift+q"), "Ctrl+Shift+Q");
/// ```
pub fn display_words(combo: &str) -> String {
    let (Some((held, _)), Some(key)) = (canonical(combo), combo.rsplit('+').next()) else {
        return combo.to_string();
    };
    format!("{}{}", held.words(), key_word(key.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(ctrl: bool, alt: bool, shift: bool, logo: bool) -> Modifiers {
        Modifiers {
            ctrl,
            alt,
            shift,
            logo,
        }
    }

    #[test]
    fn a_combination_is_written_the_way_the_compositor_parses_it() {
        let ctrl_shift = held(true, false, true, false);
        assert_eq!(combination(ctrl_shift, "Q"), "Ctrl+Shift+q");
        assert_eq!(
            combination(ctrl_shift, "ISO_Left_Tab"),
            "Ctrl+Shift+ISO_Left_Tab"
        );
        assert_eq!(combination(Modifiers::default(), "Prior"), "Prior");
        assert_eq!(
            combination(held(true, true, true, true), "Return"),
            "Ctrl+Alt+Shift+Logo+Return"
        );
    }

    #[test]
    fn escape_and_backspace_alone_answer_the_recorder() {
        let none = Modifiers::default();
        assert_eq!(record(none, "Escape", false), Recorded::Cancelled);
        assert_eq!(record(none, "BackSpace", false), Recorded::Cleared);
        assert_eq!(record(none, "Control_L", true), Recorded::Listening);
        let ctrl = held(true, false, false, false);
        assert_eq!(
            record(ctrl, "Escape", false),
            Recorded::Combination("Ctrl+Escape".into())
        );
    }

    #[test]
    fn spellings_of_the_same_keys_are_the_same_combination() {
        assert!(same("Ctrl+Esc", "Control+Escape"));
        assert!(same("Ctrl+ArrowUp", "Ctrl+Up"));
        assert!(same("Logo+B", "Super+b"));
        assert!(!same("Ctrl+q", "Ctrl+Shift+q"));
        assert!(!same("", ""));
    }

    #[test]
    fn a_combination_shows_in_the_menus_glyphs() {
        assert_eq!(
            glyphs("Ctrl+Shift+ISO_Left_Tab"),
            "\u{2303}\u{21E7}\u{21E5}"
        );
        assert_eq!(glyphs("Logo+Return"), "\u{2318}\u{21A9}");
        assert_eq!(glyphs("Prior"), "\u{21DE}");
        assert_eq!(glyphs("Ctrl+grave"), "\u{2303}`");
        assert_eq!(glyphs("Ctrl+Alt+Shift+g"), "\u{2303}\u{2325}\u{21E7}G");
        assert_eq!(glyphs("Ctrl+ArrowUp"), "\u{2303}\u{2191}");
        assert_eq!(glyphs("Ctrl+space"), "\u{2303}Space");
        assert_eq!(glyphs("XF86LaunchMail"), "Launch Mail");
        assert_eq!(glyphs("Hyper+x"), "Hyper+x");
    }

    #[test]
    fn a_combination_reads_as_its_keycaps_words() {
        assert_eq!(display_words("Ctrl+Shift+ISO_Left_Tab"), "Ctrl+Shift+Tab");
        assert_eq!(display_words("Logo+Return"), "Super+Return");
        assert_eq!(display_words("Prior"), "Page Up");
        assert_eq!(display_words("Escape"), "Esc");
    }
}
