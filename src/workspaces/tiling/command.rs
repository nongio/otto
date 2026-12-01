//! The i3 command language, parsed.
//!
//! One hand-written parser, no dependency, shared by the D-Bus `RunCommand`
//! method, the `otto-msg` CLI and the headless tests — so an `i3-msg` or
//! `swaymsg` script ports to Otto with a rename (see
//! `docs/developer/tiling-plan.md`, *Command language*).
//!
//! Nothing here touches the compositor: [`parse`] turns text into
//! [`Command`]s and [`crate::shell::commands`] runs them through the same
//! handlers the keybindings use.
//!
//! Commands are separated by `;`. Errors carry the byte offset of the
//! offending token so `otto-msg` can point at it the way `swaymsg` does.

use super::floating::Layer;
use super::tree::{Axis, Direction};

/// Which workspace `workspace …` asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceTarget {
    /// A workspace number, 1-based as i3 writes it.
    Number(usize),
    Next,
    Prev,
}

/// Which keyboard layout `input … xkb_switch_layout …` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutTarget {
    /// A layout index, 0-based as sway writes it.
    Index(usize),
    Next,
    Prev,
}

/// The three-state argument i3 gives every toggleable command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum Toggle {
    Toggle,
    Enable,
    Disable,
}

/// `split h|v|toggle`, and `layout splith|splitv|toggle split`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisArg {
    /// An explicit axis: `h`/`splith` is [`Axis::Row`], `v`/`splitv` is
    /// [`Axis::Column`].
    Axis(Axis),
    /// Flip whatever is in force.
    Toggle,
}

/// How much a `resize` step moves, before it is resolved against the
/// container it applies to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Amount {
    /// A percentage of the container's extent — i3's `ppt`.
    Ppt(f32),
    /// Logical pixels, resolved against the container's extent at run time.
    Px(i32),
}

/// Which gap `gaps …` sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapScope {
    Inner,
    Outer,
}

/// How far a `gaps` command reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapTarget {
    /// Override the focused workspace only. The default, as in sway.
    Current,
    /// Set the session default and drop every per-workspace override.
    All,
}

/// One parsed command.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// `focus left|right|up|down`
    Focus(Direction),
    /// `focus parent`
    FocusParent,
    /// `focus child`
    FocusChild,
    /// `move left|right|up|down`
    Move(Direction),
    /// `move container to workspace <n>`
    MoveToWorkspace(usize),
    /// `workspace <n|next|prev>`
    Workspace(WorkspaceTarget),
    /// `split h|v|toggle`
    Split(AxisArg),
    /// `layout splith|splitv|toggle split`
    Layout(AxisArg),
    /// `resize grow|shrink width|height <n> px|ppt`
    Resize {
        axis: Axis,
        grow: bool,
        amount: Amount,
    },
    /// `floating toggle|enable|disable`
    Floating(Toggle),
    /// `focus mode_toggle|floating|tiling` — `None` is `mode_toggle`, which
    /// flips to whichever layer focus is not on.
    FocusMode(Option<Layer>),
    /// `fullscreen [toggle]`
    Fullscreen,
    /// `kill`
    Kill,
    /// `[criteria] minimize` — Otto's own: minimise the window a criteria
    /// matches, or the focused one, into the dock, as its minimise button
    /// does.
    Minimize(Option<Criteria>),
    /// `[criteria] quit` — Otto's own: close every window of the application
    /// the matched (or focused) window belongs to, as the dock's Quit does.
    Quit(Option<Criteria>),
    /// `exit` — end the session, as the `Quit` shortcut does.
    Exit,
    /// `logout` — Otto's own: ask every window to close, and end the session
    /// once they have. Stands down if an application asks something first.
    Logout,
    /// `tiling toggle|enable|disable`
    Tiling(Toggle),
    /// `expose [show|hide|toggle]` — the window overview, as `Ctrl+Up` opens
    /// it. Bare `expose` toggles.
    Expose(Toggle),
    /// `gaps inner|outer <n> [current|all]`
    Gaps {
        scope: GapScope,
        target: GapTarget,
        amount: i32,
    },
    /// `[app_id="…"] focus` — focus the one window a criteria matches,
    /// wherever it is, switching workspace to reach it.
    FocusWindow(Criteria),
    /// `rename workspace [<n>] to <name>` — name the focused workspace, or
    /// the numbered one on the focused output.
    RenameWorkspace {
        /// The workspace to name, 1-based. `None` is the focused one.
        number: Option<usize>,
        name: String,
    },
    /// `input type:keyboard xkb_switch_layout <n>|next|prev` — sway's layout
    /// switch. Otto has one keyboard, so `type:keyboard`, `otto:keyboard` and
    /// `*` all name it.
    SwitchLayout(LayoutTarget),
    /// `output <name>|* bg|background <file> [<mode>] [<#colour>]`, and
    /// `output <name>|* bg <#colour> solid_color` — sway's wallpaper
    /// command. `None` is `*`, the global setting. Otto keeps it: the
    /// override is written to the config, as the settings app's choice is.
    OutputBackground {
        output: Option<String>,
        background: BackgroundArg,
    },
    /// `background <file> [<mode>] [<#colour>]`, `background <#colour>
    /// solid_color` and `background reset` — Otto's own: the focused
    /// workspace's wallpaper, over its output's.
    WorkspaceBackground(BackgroundArg),
    /// `output <name>|* power on|off|toggle` (and sway's older spelling,
    /// `dpms`) — sway's command: a display powered off stays off until
    /// powered on again. `None` is `*`, every display.
    OutputPower {
        output: Option<String>,
        power: PowerArg,
    },
}

/// What `output … power` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerArg {
    On,
    Off,
    Toggle,
}

/// What a wallpaper command sets.
#[derive(Debug, Clone, PartialEq)]
pub enum BackgroundArg {
    /// An image, optionally with how it fills the screen and the colour
    /// around it. A mode or colour left out keeps what is set.
    Image {
        path: String,
        mode: Option<otto_kit::wallpaper::Mode>,
        color: Option<String>,
    },
    /// No image, just the colour's gradient.
    Solid(String),
    /// Drop the override, back to what is set below it.
    Reset,
}

/// i3's `[app_id="…" title="…"]`, the window matcher that prefixes a command.
///
/// `app_id` and `title` are a case-insensitive substring test, not i3's
/// regex: it covers what a person means by "focus Chrome" without pulling in
/// a regex engine. `con_id` and `pid` are exact, for a script that has read
/// the window out of `GetTree`. An empty criteria matches nothing, so
/// `[] focus` cannot focus at random.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Criteria {
    /// Wayland `app_id`, or an X11 window's class.
    pub app_id: Option<String>,
    /// The window title.
    pub title: Option<String>,
    /// The window's `id` in the tree.
    pub con_id: Option<u64>,
    /// The process that owns the window.
    pub pid: Option<u32>,
}

/// What a [`Criteria`] can test a window on.
#[derive(Debug, Clone, Copy)]
pub struct WindowFacts<'a> {
    pub app_id: &'a str,
    pub title: &'a str,
    pub con_id: u64,
    pub pid: Option<u32>,
}

impl Criteria {
    /// Whether this matches `window`. Every field that is set must match; a
    /// criteria with no fields matches nothing.
    pub fn matches(&self, window: &WindowFacts<'_>) -> bool {
        if *self == Criteria::default() {
            return false;
        }
        let holds = |want: &Option<String>, have: &str| match want {
            None => true,
            Some(want) => have.to_lowercase().contains(&want.to_lowercase()),
        };
        holds(&self.app_id, window.app_id)
            && holds(&self.title, window.title)
            && self.con_id.is_none_or(|id| id == window.con_id)
            && self.pid.is_none_or(|pid| Some(pid) == window.pid)
    }
}

/// A command that could not be parsed, or that Otto does not implement yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Byte offset into the whole command string of the token at fault.
    pub offset: usize,
    /// The message, in the shape `swaymsg` prints.
    pub message: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ParseError {}

/// Parse a whole `;`-separated command string.
///
/// An empty string, or one holding only separators and whitespace, parses to
/// no commands rather than to an error — that is what `swaymsg ''` does.
pub fn parse(text: &str) -> Result<Vec<Command>, ParseError> {
    let mut out = Vec::new();
    for (offset, segment) in split_commands(text) {
        let (criteria, rest, rest_offset) = split_criteria(segment, offset)?;
        let tokens = tokenize(rest, rest_offset);
        if tokens.is_empty() {
            if criteria.is_some() {
                return Err(unsupported(offset, "a criteria with no command"));
            }
            continue;
        }
        // Only `focus`, `minimize` and `quit` read a criteria so far, and
        // bare `focus` is not a command on its own, so this is settled before
        // `parse_one` sees it. Anything else would look as if it had been
        // aimed at the matching window while acting on the focused one, so it
        // is refused rather than quietly misfiring.
        if let Some(criteria) = criteria {
            match tokens.as_slice() {
                [(_, "focus")] => out.push(Command::FocusWindow(criteria)),
                [(_, "minimize")] => out.push(Command::Minimize(Some(criteria))),
                [(_, "quit")] => out.push(Command::Quit(Some(criteria))),
                _ => {
                    let what = tokens
                        .iter()
                        .map(|(_, word)| *word)
                        .collect::<Vec<_>>()
                        .join(" ");
                    return Err(unsupported(offset, &format!("a criteria with `{what}`")));
                }
            }
            continue;
        }
        out.push(parse_one(&mut Cursor::new(
            text,
            &tokens,
            rest_offset + rest.len(),
        ))?);
    }
    Ok(out)
}

/// Split a leading `[app_id="…" title="…"]` off a segment, returning it with
/// the rest of the segment and where that rest starts.
fn split_criteria(
    segment: &str,
    offset: usize,
) -> Result<(Option<Criteria>, &str, usize), ParseError> {
    let lead = segment.len() - segment.trim_start().len();
    let trimmed = &segment[lead..];
    if !trimmed.starts_with('[') {
        return Ok((None, segment, offset));
    }
    let Some(end) = trimmed.find(']') else {
        return Err(unsupported(offset + lead, "a criteria with no closing `]`"));
    };
    let mut criteria = Criteria::default();
    for (key, value) in criteria_pairs(&trimmed[1..end]) {
        let at = offset + lead;
        let field = match key {
            // `class` and `instance` are what an X11 window answers to; both
            // land on the same place a Wayland `app_id` does.
            "app_id" | "class" | "instance" => &mut criteria.app_id,
            "title" | "name" => &mut criteria.title,
            "con_id" => {
                criteria.con_id = Some(criteria_number(key, &value, at)?);
                continue;
            }
            "pid" => {
                criteria.pid = Some(criteria_number(key, &value, at)?);
                continue;
            }
            other => {
                return Err(unsupported(
                    offset + lead,
                    &format!("the criteria `{other}`"),
                ))
            }
        };
        *field = Some(value);
    }
    let rest = &trimmed[end + 1..];
    Ok((Some(criteria), rest, offset + lead + end + 1))
}

/// The number a `con_id` or `pid` criteria holds.
fn criteria_number<T: std::str::FromStr>(
    key: &str,
    value: &str,
    offset: usize,
) -> Result<T, ParseError> {
    value.parse().map_err(|_| ParseError {
        offset,
        message: format!("Invalid {key} '{value}': expected a number"),
    })
}

/// `key="value"` pairs inside a criteria, quotes optional, spaces allowed
/// inside quotes. A pair with no `=` is skipped rather than failing: i3 reads
/// a bare word as a title match, which nothing here relies on.
fn criteria_pairs(inner: &str) -> Vec<(&str, String)> {
    let mut out = Vec::new();
    let mut rest = inner.trim();
    while !rest.is_empty() {
        let Some(eq) = rest.find('=') else { break };
        let key = rest[..eq].trim();
        let after = rest[eq + 1..].trim_start();
        let (value, next) = if let Some(body) = after.strip_prefix('"') {
            match body.find('"') {
                Some(close) => (body[..close].to_owned(), &body[close + 1..]),
                None => (body.to_owned(), ""),
            }
        } else {
            let end = after.find(char::is_whitespace).unwrap_or(after.len());
            (after[..end].to_owned(), &after[end..])
        };
        if !key.is_empty() {
            out.push((key, value));
        }
        rest = next.trim_start();
    }
    out
}

/// Split on `;`, keeping each segment's byte offset in the original string.
/// A `;` inside double quotes — a path, a window title — does not split.
/// Single quotes do not protect one: they are apostrophes as often as not.
fn split_commands(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut quoted = false;
    for (i, ch) in text.char_indices() {
        if ch == '"' {
            quoted = !quoted;
        } else if ch == ';' && !quoted {
            out.push((start, &text[start..i]));
            start = i + ch.len_utf8();
        }
    }
    out.push((start, &text[start..]));
    out
}

/// One whitespace-separated word, and where it starts in the whole string.
type Token<'a> = (usize, &'a str);

fn tokenize(segment: &str, base: usize) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut word_start: Option<usize> = None;
    for (i, ch) in segment.char_indices() {
        if ch.is_whitespace() {
            if let Some(start) = word_start.take() {
                out.push((base + start, &segment[start..i]));
            }
        } else if word_start.is_none() {
            word_start = Some(i);
        }
    }
    if let Some(start) = word_start {
        out.push((base + start, &segment[start..]));
    }
    out
}

/// A read cursor over one command's tokens.
struct Cursor<'a> {
    /// The whole command string the token offsets are into.
    text: &'a str,
    tokens: &'a [Token<'a>],
    at: usize,
    /// Offset just past the command, used when an argument is missing.
    end: usize,
}

impl<'a> Cursor<'a> {
    fn new(text: &'a str, tokens: &'a [Token<'a>], end: usize) -> Self {
        Cursor {
            text,
            tokens,
            at: 0,
            end,
        }
    }

    /// The next word, without consuming it.
    fn peek(&self) -> Option<&'a str> {
        self.tokens.get(self.at).map(|(_, word)| *word)
    }

    /// Consume the next word.
    fn next(&mut self) -> Option<Token<'a>> {
        let token = self.tokens.get(self.at).copied();
        if token.is_some() {
            self.at += 1;
        }
        token
    }

    /// Where the token at `at` starts, or the end of the command when there
    /// is none left — so "you forgot an argument" points past the last word
    /// rather than at it.
    fn offset(&self) -> usize {
        self.tokens
            .get(self.at)
            .map(|(offset, _)| *offset)
            .unwrap_or(self.end)
    }

    fn is_done(&self) -> bool {
        self.at >= self.tokens.len()
    }

    /// Consume everything left as one string, words separated by single
    /// spaces. A workspace name is the rest of the command in i3 too, so it
    /// may hold spaces without quoting; a quoted name loses its quotes.
    fn take_rest(&mut self) -> String {
        let words: Vec<&str> = std::iter::from_fn(|| self.next().map(|(_, word)| word)).collect();
        unquote(&words.join(" ")).to_string()
    }

    /// The command's own text from `first` to the end of `last`, both
    /// tokens of this cursor: the words with the spacing between them as
    /// written, which a path needs and a joined list of words loses.
    fn span(&self, first: Token<'a>, last: Token<'a>) -> &'a str {
        &self.text[first.0..last.0 + last.1.len()]
    }
}

/// `text` without one pair of surrounding quotes, double or single.
fn unquote(text: &str) -> &str {
    for quote in ['"', '\''] {
        if text.len() >= 2 && text.starts_with(quote) && text.ends_with(quote) {
            return &text[1..text.len() - 1];
        }
    }
    text
}

/// `Unknown/invalid command 'x'` — the shape `swaymsg` prints.
fn unknown(offset: usize, word: &str) -> ParseError {
    ParseError {
        offset,
        message: format!("Unknown/invalid command '{word}'"),
    }
}

/// `Invalid focus command (expected …)` — the shape `swaymsg` prints for a
/// command it knows with an argument it does not.
fn invalid(offset: usize, command: &str, expected: &str) -> ParseError {
    ParseError {
        offset,
        message: format!("Invalid {command} command (expected {expected})"),
    }
}

/// Parsed fine, but Otto has not built it yet. Distinct from a typo, and said
/// so, because silently ignoring it would leave a script believing it worked.
fn unsupported(offset: usize, what: &str) -> ParseError {
    ParseError {
        offset,
        message: format!("Otto does not support '{what}' yet"),
    }
}

fn parse_one(cursor: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let (offset, word) = cursor.next().expect("a command has at least one token");
    let command = match word {
        "focus" => parse_focus(cursor)?,
        "move" => parse_move(cursor)?,
        "workspace" => parse_workspace(cursor)?,
        "split" => Command::Split(parse_split_arg(cursor)?),
        "layout" => parse_layout(cursor)?,
        "resize" => parse_resize(cursor)?,
        "floating" => Command::Floating(parse_toggle(cursor, "floating")?),
        "fullscreen" => parse_fullscreen(cursor, offset)?,
        "kill" => Command::Kill,
        "minimize" => Command::Minimize(None),
        "quit" => Command::Quit(None),
        "exit" => Command::Exit,
        "logout" => Command::Logout,
        "tiling" => Command::Tiling(parse_toggle(cursor, "tiling")?),
        "expose" => Command::Expose(parse_expose_arg(cursor)?),
        "gaps" => parse_gaps(cursor)?,
        "rename" => parse_rename(cursor)?,
        "input" => parse_input(cursor)?,
        "output" => parse_output(cursor)?,
        "background" => Command::WorkspaceBackground(parse_background(cursor, "background")?),
        other => return Err(unknown(offset, other)),
    };
    if !cursor.is_done() {
        let (offset, extra) = cursor.next().expect("not done");
        return Err(unknown(offset, extra));
    }
    Ok(command)
}

fn join(command: &str, arg: &str) -> String {
    if arg.is_empty() {
        command.to_string()
    } else {
        format!("{command} {arg}")
    }
}

fn direction(word: &str) -> Option<Direction> {
    match word {
        "left" => Some(Direction::Left),
        "right" => Some(Direction::Right),
        "up" => Some(Direction::Up),
        "down" => Some(Direction::Down),
        _ => None,
    }
}

fn parse_focus(cursor: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let offset = cursor.offset();
    let Some((_, word)) = cursor.next() else {
        return Err(invalid(
            offset,
            "focus",
            "left|right|up|down|parent|child|mode_toggle",
        ));
    };
    if let Some(dir) = direction(word) {
        return Ok(Command::Focus(dir));
    }
    match word {
        "parent" => Ok(Command::FocusParent),
        "child" => Ok(Command::FocusChild),
        // i3's second focus axis: the floating layer.
        "mode_toggle" => Ok(Command::FocusMode(None)),
        "floating" => Ok(Command::FocusMode(Some(Layer::Floating))),
        "tiling" => Ok(Command::FocusMode(Some(Layer::Tiled))),
        _ => Err(invalid(
            offset,
            "focus",
            "left|right|up|down|parent|child|mode_toggle",
        )),
    }
}

fn parse_move(cursor: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let offset = cursor.offset();
    let Some((_, word)) = cursor.next() else {
        return Err(invalid(
            offset,
            "move",
            "left|right|up|down, or 'container to workspace <n>'",
        ));
    };
    if let Some(dir) = direction(word) {
        return Ok(Command::Move(dir));
    }
    // `move container to workspace 3`, and i3's shorter spellings of it.
    let mut expect_to = matches!(word, "container" | "window");
    if word == "to" {
        expect_to = false;
    } else if !expect_to {
        return Err(invalid(
            offset,
            "move",
            "left|right|up|down, or 'container to workspace <n>'",
        ));
    }
    if expect_to {
        let to_offset = cursor.offset();
        match cursor.next() {
            Some((_, "to")) => {}
            _ => return Err(invalid(to_offset, "move", "'to workspace <n>'")),
        }
    }
    let ws_offset = cursor.offset();
    match cursor.next() {
        Some((_, "workspace")) => {}
        Some((offset, "output")) => return Err(unsupported(offset, "move … to output")),
        _ => return Err(invalid(ws_offset, "move", "'to workspace <n>'")),
    }
    // i3 allows `workspace number 3`; the word is noise here.
    if cursor.peek() == Some("number") {
        cursor.next();
    }
    let n_offset = cursor.offset();
    let Some((_, n)) = cursor.next() else {
        return Err(invalid(n_offset, "move", "a workspace number"));
    };
    match n.parse::<usize>() {
        Ok(n) if n >= 1 => Ok(Command::MoveToWorkspace(n)),
        _ => Err(invalid(n_offset, "move", "a workspace number from 1")),
    }
}

fn parse_workspace(cursor: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let offset = cursor.offset();
    if cursor.peek() == Some("number") {
        cursor.next();
    }
    let Some((word_offset, word)) = cursor.next() else {
        return Err(invalid(offset, "workspace", "<n>|next|prev"));
    };
    match word {
        "next" => Ok(Command::Workspace(WorkspaceTarget::Next)),
        "prev" | "previous" => Ok(Command::Workspace(WorkspaceTarget::Prev)),
        "back_and_forth" | "next_on_output" | "prev_on_output" => {
            Err(unsupported(word_offset, &join("workspace", word)))
        }
        other => match other.parse::<usize>() {
            Ok(n) if n >= 1 => Ok(Command::Workspace(WorkspaceTarget::Number(n))),
            // A named workspace is a later branch: Otto's workspaces are
            // named per output, and `workspace <name>` would have to create
            // one before it could switch to it.
            _ => Err(invalid(word_offset, "workspace", "<n>|next|prev")),
        },
    }
}

/// `input <identifier> xkb_switch_layout <n>|next|prev`.
///
/// sway configures every input device through `input`; the layout switch is
/// the only part of it Otto takes, because the rest lives in the config.
fn parse_input(cursor: &mut Cursor<'_>) -> Result<Command, ParseError> {
    const EXPECTED: &str = "'type:keyboard xkb_switch_layout <n>|next|prev'";
    let offset = cursor.offset();
    match cursor.next() {
        Some((_, "type:keyboard" | "otto:keyboard" | "*")) => {}
        _ => return Err(invalid(offset, "input", EXPECTED)),
    }
    let offset = cursor.offset();
    match cursor.next() {
        Some((_, "xkb_switch_layout")) => {}
        Some((offset, other)) => return Err(unsupported(offset, &join("input", other))),
        None => return Err(invalid(offset, "input", EXPECTED)),
    }
    let offset = cursor.offset();
    let target = match cursor.next() {
        Some((_, "next")) => LayoutTarget::Next,
        Some((_, "prev" | "previous")) => LayoutTarget::Prev,
        Some((_, word)) => match word.parse::<usize>() {
            Ok(index) => LayoutTarget::Index(index),
            Err(_) => return Err(invalid(offset, "xkb_switch_layout", "<n>|next|prev")),
        },
        None => return Err(invalid(offset, "xkb_switch_layout", "<n>|next|prev")),
    };
    Ok(Command::SwitchLayout(target))
}

/// `output <name>|* bg|background …` and `output <name>|* power …`. sway's
/// other output subcommands — mode, scale, position — are the displays
/// configuration's in Otto.
fn parse_output(cursor: &mut Cursor<'_>) -> Result<Command, ParseError> {
    const EXPECTED: &str =
        "'<name>|* bg <file> [<mode>] [<#colour>]' or '<name>|* power on|off|toggle'";
    let offset = cursor.offset();
    let output = match cursor.next() {
        Some((_, "*")) => None,
        Some((_, name)) => Some(name.to_string()),
        None => return Err(invalid(offset, "output", EXPECTED)),
    };
    let offset = cursor.offset();
    match cursor.next() {
        Some((_, "bg" | "background")) => {}
        Some((_, "power" | "dpms")) => {
            const POWER: &str = "'on', 'off' or 'toggle'";
            let offset = cursor.offset();
            let power = match cursor.next() {
                Some((_, "on")) => PowerArg::On,
                Some((_, "off")) => PowerArg::Off,
                Some((_, "toggle")) => PowerArg::Toggle,
                _ => return Err(invalid(offset, "output power", POWER)),
            };
            return Ok(Command::OutputPower { output, power });
        }
        Some((offset, other)) => return Err(unsupported(offset, &join("output", other))),
        None => return Err(invalid(offset, "output", EXPECTED)),
    }
    Ok(Command::OutputBackground {
        output,
        background: parse_background(cursor, "output bg")?,
    })
}

/// A colour as the config writes one: `#` and hex digits.
fn is_hex_colour(word: &str) -> bool {
    word.starts_with('#') && otto_kit::color::parse_hex(word).is_some()
}

/// `<file> [<mode>] [<#colour>]`, `<#colour> solid_color` or `reset`.
///
/// Read from the end, so a path may hold spaces without quoting, as a
/// workspace name may: the colour is the last word if it is one, the mode
/// the word before it if it is one, and the path everything else.
fn parse_background(cursor: &mut Cursor<'_>, command: &str) -> Result<BackgroundArg, ParseError> {
    const EXPECTED: &str =
        "'<file> [fill|fit|stretch|center|tile] [<#colour>]', '<#colour> solid_color' or 'reset'";
    let start = cursor.offset();
    let mut words: Vec<Token<'_>> = std::iter::from_fn(|| cursor.next()).collect();
    match words.as_slice() {
        [] => return Err(invalid(start, command, EXPECTED)),
        [(_, "reset")] => return Ok(BackgroundArg::Reset),
        [(offset, colour), (_, "solid_color")] => {
            return if is_hex_colour(colour) {
                Ok(BackgroundArg::Solid(colour.to_string()))
            } else {
                Err(invalid(
                    *offset,
                    command,
                    "a '#RRGGBB' colour before solid_color",
                ))
            };
        }
        _ => {}
    }
    let color = match words.last() {
        Some((_, word)) if is_hex_colour(word) => words.pop().map(|(_, word)| word.to_string()),
        _ => None,
    };
    let mode = match words.last() {
        Some((_, word)) => match otto_kit::wallpaper::Mode::parse(word) {
            Some(mode) if words.len() > 1 => {
                words.pop();
                Some(mode)
            }
            _ => None,
        },
        None => None,
    };
    let (Some(&first), Some(&last)) = (words.first(), words.last()) else {
        return Err(invalid(start, command, EXPECTED));
    };
    let path = unquote(cursor.span(first, last)).to_string();
    if path.is_empty() {
        return Err(invalid(start, command, EXPECTED));
    }
    Ok(BackgroundArg::Image { path, mode, color })
}

/// `rename workspace to <name>`, and `rename workspace <n> to <name>` for a
/// workspace that is not the focused one.
///
/// i3 names the workspace to rename (`rename workspace old to new`), because
/// there a name is the address. Otto addresses a workspace by number, and a
/// number is what goes here.
fn parse_rename(cursor: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let offset = cursor.offset();
    match cursor.next() {
        Some((_, "workspace")) => {}
        _ => return Err(invalid(offset, "rename", "'workspace [<n>] to <name>'")),
    }
    // i3 allows `workspace number 3`; the word is noise here too.
    if cursor.peek() == Some("number") {
        cursor.next();
    }
    let mut number = None;
    if let Some(word) = cursor.peek() {
        if word != "to" {
            let n_offset = cursor.offset();
            cursor.next();
            match word.parse::<usize>() {
                Ok(n) if n >= 1 => number = Some(n),
                _ => {
                    return Err(invalid(
                        n_offset,
                        "rename workspace",
                        "a workspace number from 1, or 'to'",
                    ))
                }
            }
        }
    }
    let to_offset = cursor.offset();
    match cursor.next() {
        Some((_, "to")) => {}
        _ => return Err(invalid(to_offset, "rename workspace", "'to <name>'")),
    }
    let name_offset = cursor.offset();
    let name = cursor.take_rest();
    if name.is_empty() {
        return Err(invalid(name_offset, "rename workspace", "a name"));
    }
    Ok(Command::RenameWorkspace { number, name })
}

fn parse_split_arg(cursor: &mut Cursor<'_>) -> Result<AxisArg, ParseError> {
    let offset = cursor.offset();
    let Some((_, word)) = cursor.next() else {
        return Err(invalid(offset, "split", "h|v|toggle"));
    };
    match word {
        "h" | "horizontal" => Ok(AxisArg::Axis(Axis::Row)),
        "v" | "vertical" => Ok(AxisArg::Axis(Axis::Column)),
        "t" | "toggle" => Ok(AxisArg::Toggle),
        "none" => Err(unsupported(offset, "split none")),
        _ => Err(invalid(offset, "split", "h|v|toggle")),
    }
}

fn parse_layout(cursor: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let offset = cursor.offset();
    let Some((_, word)) = cursor.next() else {
        return Err(invalid(offset, "layout", "splith|splitv|toggle split"));
    };
    match word {
        "splith" => Ok(Command::Layout(AxisArg::Axis(Axis::Row))),
        "splitv" => Ok(Command::Layout(AxisArg::Axis(Axis::Column))),
        // A tabbed or stacked container is drawn, not just laid out; until
        // the title strip exists, saying no is the honest answer.
        "tabbed" | "stacking" | "stacked" | "default" => {
            Err(unsupported(offset, &join("layout", word)))
        }
        "toggle" => match cursor.peek() {
            None | Some("split") => {
                cursor.next();
                Ok(Command::Layout(AxisArg::Toggle))
            }
            Some(_) => {
                let (offset, word) = cursor.next().expect("peeked");
                Err(unsupported(offset, &format!("layout toggle {word}")))
            }
        },
        _ => Err(invalid(offset, "layout", "splith|splitv|toggle split")),
    }
}

fn parse_resize(cursor: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let offset = cursor.offset();
    let Some((_, word)) = cursor.next() else {
        return Err(invalid(
            offset,
            "resize",
            "grow|shrink width|height <n> px|ppt",
        ));
    };
    let grow = match word {
        "grow" => true,
        "shrink" => false,
        "set" => return Err(unsupported(offset, "resize set")),
        _ => {
            return Err(invalid(
                offset,
                "resize",
                "grow|shrink width|height <n> px|ppt",
            ))
        }
    };
    let axis_offset = cursor.offset();
    let axis = match cursor.next() {
        Some((_, "width")) => Axis::Row,
        Some((_, "height")) => Axis::Column,
        _ => return Err(invalid(axis_offset, "resize", "width|height")),
    };
    let amount = parse_amount(cursor, "resize")?;
    // i3's `or <n> ppt` fallback: the second figure only matters to a tiler
    // that resizes floating windows in pixels and tiled ones in points.
    // Otto's tree is fractions throughout, so it is accepted and dropped.
    if cursor.peek() == Some("or") {
        cursor.next();
        parse_amount(cursor, "resize")?;
    }
    Ok(Command::Resize { axis, grow, amount })
}

fn parse_amount(cursor: &mut Cursor<'_>, command: &str) -> Result<Amount, ParseError> {
    let offset = cursor.offset();
    let Some((_, n)) = cursor.next() else {
        return Err(invalid(offset, command, "an amount"));
    };
    let Ok(value) = n.parse::<f32>() else {
        return Err(invalid(offset, command, "an amount"));
    };
    match cursor.peek() {
        Some("ppt") => {
            cursor.next();
            Ok(Amount::Ppt(value))
        }
        Some("px") => {
            cursor.next();
            Ok(Amount::Px(value as i32))
        }
        // i3 defaults a bare figure to ppt for a tiled window, which is the
        // only kind the tree holds.
        _ => Ok(Amount::Ppt(value)),
    }
}

fn parse_fullscreen(cursor: &mut Cursor<'_>, offset: usize) -> Result<Command, ParseError> {
    match cursor.peek() {
        None | Some("toggle") => {
            cursor.next();
            Ok(Command::Fullscreen)
        }
        Some("global") => Err(unsupported(cursor.offset(), "fullscreen global")),
        Some(_) => {
            let (word_offset, word) = cursor.next().expect("peeked");
            let _ = offset;
            Err(invalid(
                word_offset,
                "fullscreen",
                &format!("toggle, not '{word}'"),
            ))
        }
    }
}

fn parse_toggle(cursor: &mut Cursor<'_>, command: &str) -> Result<Toggle, ParseError> {
    let offset = cursor.offset();
    match cursor.peek() {
        None | Some("toggle") => {
            cursor.next();
            Ok(Toggle::Toggle)
        }
        Some("enable") | Some("on") => {
            cursor.next();
            Ok(Toggle::Enable)
        }
        Some("disable") | Some("off") => {
            cursor.next();
            Ok(Toggle::Disable)
        }
        Some(_) => Err(invalid(offset, command, "toggle|enable|disable")),
    }
}

/// `expose [show|hide|toggle]`. Exposé is something you show or hide rather
/// than something you enable, so it takes its own words; `on` and `off` are
/// read too, for a script that spells the other toggles that way.
fn parse_expose_arg(cursor: &mut Cursor<'_>) -> Result<Toggle, ParseError> {
    let offset = cursor.offset();
    match cursor.peek() {
        None | Some("toggle") => {
            cursor.next();
            Ok(Toggle::Toggle)
        }
        Some("show") | Some("on") => {
            cursor.next();
            Ok(Toggle::Enable)
        }
        Some("hide") | Some("off") => {
            cursor.next();
            Ok(Toggle::Disable)
        }
        Some(_) => Err(invalid(offset, "expose", "show|hide|toggle")),
    }
}

fn parse_gaps(cursor: &mut Cursor<'_>) -> Result<Command, ParseError> {
    let offset = cursor.offset();
    let scope = match cursor.next() {
        Some((_, "inner")) => GapScope::Inner,
        Some((_, "outer")) => GapScope::Outer,
        Some((offset, "horizontal"))
        | Some((offset, "vertical"))
        | Some((offset, "top"))
        | Some((offset, "bottom"))
        | Some((offset, "left"))
        | Some((offset, "right")) => return Err(unsupported(offset, "per-edge gaps")),
        _ => return Err(invalid(offset, "gaps", "inner|outer <n> [current|all]")),
    };
    // sway writes the reach before the amount (`gaps inner all set 10`) and
    // Otto's own shape puts it after (`gaps inner 10 all`). Both read, and
    // the last word wins; `set` is noise either way.
    let mut target = GapTarget::Current;
    if let Some(read) = gap_target(cursor.peek()) {
        cursor.next();
        target = read;
    }
    if cursor.peek() == Some("set") {
        cursor.next();
    }
    let n_offset = cursor.offset();
    let Some((_, n)) = cursor.next() else {
        return Err(invalid(n_offset, "gaps", "inner|outer <n> [current|all]"));
    };
    let Ok(amount) = n.parse::<i32>() else {
        return Err(invalid(n_offset, "gaps", "a gap in logical pixels"));
    };
    if amount < 0 {
        return Err(invalid(n_offset, "gaps", "a gap in logical pixels"));
    }
    let trailing_offset = cursor.offset();
    if let Some(word) = cursor.peek() {
        match gap_target(Some(word)) {
            Some(read) => {
                cursor.next();
                target = read;
            }
            None => return Err(invalid(trailing_offset, "gaps", "current|all")),
        }
    }
    Ok(Command::Gaps {
        scope,
        target,
        amount,
    })
}

fn gap_target(word: Option<&str>) -> Option<GapTarget> {
    match word {
        Some("current") => Some(GapTarget::Current),
        Some("all") => Some(GapTarget::All),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(text: &str) -> Command {
        let mut commands = parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(commands.len(), 1, "{text} is one command");
        commands.pop().unwrap()
    }

    fn error(text: &str) -> ParseError {
        parse(text).expect_err(text)
    }

    #[test]
    fn the_keyboard_layout_switch_reads_like_sway() {
        assert_eq!(
            one("input type:keyboard xkb_switch_layout next"),
            Command::SwitchLayout(LayoutTarget::Next)
        );
        assert_eq!(
            one("input * xkb_switch_layout prev"),
            Command::SwitchLayout(LayoutTarget::Prev)
        );
        assert_eq!(
            one("input otto:keyboard xkb_switch_layout 1"),
            Command::SwitchLayout(LayoutTarget::Index(1))
        );
        assert!(error("input type:keyboard xkb_switch_layout sideways")
            .message
            .contains("expected"));
        assert!(error("input type:pointer xkb_switch_layout 0")
            .message
            .contains("expected"));
        assert!(error("input type:keyboard repeat_rate 30")
            .message
            .contains("does not support"));
    }

    fn image(
        path: &str,
        mode: Option<otto_kit::wallpaper::Mode>,
        color: Option<&str>,
    ) -> BackgroundArg {
        BackgroundArg::Image {
            path: path.to_string(),
            mode,
            color: color.map(str::to_string),
        }
    }

    /// sway's display power command ports unchanged, `dpms` included.
    #[test]
    fn output_power_reads_like_sway() {
        assert_eq!(
            one("output * power off"),
            Command::OutputPower {
                output: None,
                power: PowerArg::Off,
            }
        );
        assert_eq!(
            one("output eDP-1 power toggle"),
            Command::OutputPower {
                output: Some("eDP-1".into()),
                power: PowerArg::Toggle,
            }
        );
        assert_eq!(
            one("output DP-1 dpms on"),
            Command::OutputPower {
                output: Some("DP-1".into()),
                power: PowerArg::On,
            }
        );
        assert!(error("output * power").message.contains("expected"));
        assert!(error("output * power dim").message.contains("expected"));
    }

    /// sway's wallpaper command ports unchanged.
    #[test]
    fn output_bg_reads_like_sway() {
        use otto_kit::wallpaper::Mode;
        assert_eq!(
            one("output HDMI-A-1 bg /home/me/wall.png fill"),
            Command::OutputBackground {
                output: Some("HDMI-A-1".into()),
                background: image("/home/me/wall.png", Some(Mode::Fill), None),
            }
        );
        assert_eq!(
            one("output * background ~/a b.jpg center #102E95"),
            Command::OutputBackground {
                output: None,
                background: image("~/a b.jpg", Some(Mode::Center), Some("#102E95")),
            }
        );
        assert_eq!(
            one("output DP-1 bg #000 solid_color"),
            Command::OutputBackground {
                output: Some("DP-1".into()),
                background: BackgroundArg::Solid("#000".into()),
            }
        );
        assert_eq!(
            one("output DP-1 bg reset"),
            Command::OutputBackground {
                output: Some("DP-1".into()),
                background: BackgroundArg::Reset,
            }
        );
        assert!(error("output DP-1 scale 2")
            .message
            .contains("does not support"));
        assert!(error("output DP-1 bg").message.contains("expected"));
        assert!(error("output DP-1 bg red solid_color")
            .message
            .contains("colour"));
    }

    /// The workspace's own wallpaper: a mode and a colour are optional, and
    /// a quoted path loses its quotes.
    #[test]
    fn background_sets_the_focused_workspace() {
        use otto_kit::wallpaper::Mode;
        assert_eq!(
            one("background /a.png"),
            Command::WorkspaceBackground(image("/a.png", None, None))
        );
        assert_eq!(
            one("background \"/My Pictures/x.png\" tile"),
            Command::WorkspaceBackground(image("/My Pictures/x.png", Some(Mode::Tile), None))
        );
        assert_eq!(
            one("background /a.png #fff"),
            Command::WorkspaceBackground(image("/a.png", None, Some("#fff")))
        );
        // The path keeps its spacing, and a quoted `;` does not end the
        // command.
        assert_eq!(
            one("background /My  Pictures/a\tb.png fit"),
            Command::WorkspaceBackground(image("/My  Pictures/a\tb.png", Some(Mode::Fit), None))
        );
        assert_eq!(
            one("background \"/odd;name.png\""),
            Command::WorkspaceBackground(image("/odd;name.png", None, None))
        );
        // A path that happens to be a mode's name is a path.
        assert_eq!(
            one("background fit"),
            Command::WorkspaceBackground(image("fit", None, None))
        );
        assert_eq!(
            one("background reset"),
            Command::WorkspaceBackground(BackgroundArg::Reset)
        );
    }

    fn rename(number: Option<usize>, name: &str) -> Command {
        Command::RenameWorkspace {
            number,
            name: name.to_string(),
        }
    }

    #[test]
    fn rename_names_the_focused_workspace() {
        assert_eq!(one("rename workspace to Music"), rename(None, "Music"));
    }

    #[test]
    fn rename_takes_a_workspace_number() {
        assert_eq!(one("rename workspace 3 to Code"), rename(Some(3), "Code"));
        // i3's `number` filler word, as `workspace number 3` takes it.
        assert_eq!(
            one("rename workspace number 3 to Code"),
            rename(Some(3), "Code")
        );
    }

    #[test]
    fn a_workspace_name_is_the_rest_of_the_command() {
        assert_eq!(
            one("rename workspace to Deep Work"),
            rename(None, "Deep Work")
        );
        // Quoting it is how an i3 user writes it, and the quotes are not
        // part of the name.
        assert_eq!(
            one("rename workspace to \"Deep Work\""),
            rename(None, "Deep Work")
        );
        // A name is one command's worth: `;` still separates commands.
        assert_eq!(
            parse("rename workspace to Music; workspace 2").unwrap(),
            vec![
                rename(None, "Music"),
                Command::Workspace(WorkspaceTarget::Number(2))
            ]
        );
    }

    #[test]
    fn expose_shows_hides_and_toggles() {
        assert_eq!(one("expose"), Command::Expose(Toggle::Toggle));
        assert_eq!(one("expose toggle"), Command::Expose(Toggle::Toggle));
        assert_eq!(one("expose show"), Command::Expose(Toggle::Enable));
        assert_eq!(one("expose hide"), Command::Expose(Toggle::Disable));
        // Spelled the way the other toggles are, for a script that mixes them.
        assert_eq!(one("expose on"), Command::Expose(Toggle::Enable));
        assert_eq!(one("expose off"), Command::Expose(Toggle::Disable));
        assert!(error("expose please").message.contains("show|hide|toggle"));
    }

    #[test]
    fn rename_needs_a_workspace_a_destination_and_a_name() {
        assert!(error("rename").message.contains("expected"));
        assert!(error("rename output to Left").message.contains("expected"));
        assert!(error("rename workspace Music").message.contains("expected"));
        assert!(error("rename workspace to").message.contains("a name"));
        assert!(error("rename workspace 0 to Music")
            .message
            .contains("from 1"));
    }

    #[test]
    fn focus_takes_the_four_directions() {
        assert_eq!(one("focus left"), Command::Focus(Direction::Left));
        assert_eq!(one("focus right"), Command::Focus(Direction::Right));
        assert_eq!(one("focus up"), Command::Focus(Direction::Up));
        assert_eq!(one("focus down"), Command::Focus(Direction::Down));
    }

    #[test]
    fn focus_walks_the_tree() {
        assert_eq!(one("focus parent"), Command::FocusParent);
        assert_eq!(one("focus child"), Command::FocusChild);
    }

    #[test]
    fn move_takes_directions_and_a_workspace() {
        assert_eq!(one("move left"), Command::Move(Direction::Left));
        assert_eq!(
            one("move container to workspace 2"),
            Command::MoveToWorkspace(2)
        );
        assert_eq!(one("move to workspace 3"), Command::MoveToWorkspace(3));
        assert_eq!(
            one("move window to workspace number 4"),
            Command::MoveToWorkspace(4)
        );
    }

    #[test]
    fn workspace_takes_a_number_or_a_direction() {
        assert_eq!(
            one("workspace 3"),
            Command::Workspace(WorkspaceTarget::Number(3))
        );
        assert_eq!(
            one("workspace number 3"),
            Command::Workspace(WorkspaceTarget::Number(3))
        );
        assert_eq!(
            one("workspace next"),
            Command::Workspace(WorkspaceTarget::Next)
        );
        assert_eq!(
            one("workspace prev"),
            Command::Workspace(WorkspaceTarget::Prev)
        );
    }

    #[test]
    fn split_and_layout_carry_an_axis() {
        assert_eq!(one("split h"), Command::Split(AxisArg::Axis(Axis::Row)));
        assert_eq!(one("split v"), Command::Split(AxisArg::Axis(Axis::Column)));
        assert_eq!(one("split toggle"), Command::Split(AxisArg::Toggle));
        assert_eq!(
            one("layout splith"),
            Command::Layout(AxisArg::Axis(Axis::Row))
        );
        assert_eq!(
            one("layout splitv"),
            Command::Layout(AxisArg::Axis(Axis::Column))
        );
        assert_eq!(one("layout toggle split"), Command::Layout(AxisArg::Toggle));
        assert_eq!(one("layout toggle"), Command::Layout(AxisArg::Toggle));
    }

    #[test]
    fn resize_reads_both_units() {
        assert_eq!(
            one("resize grow width 10 ppt"),
            Command::Resize {
                axis: Axis::Row,
                grow: true,
                amount: Amount::Ppt(10.0)
            }
        );
        assert_eq!(
            one("resize shrink height 40 px"),
            Command::Resize {
                axis: Axis::Column,
                grow: false,
                amount: Amount::Px(40)
            }
        );
        // A bare figure is ppt, as it is for a tiled window in i3.
        assert_eq!(
            one("resize grow width 5"),
            Command::Resize {
                axis: Axis::Row,
                grow: true,
                amount: Amount::Ppt(5.0)
            }
        );
    }

    #[test]
    fn the_or_ppt_fallback_is_accepted_and_dropped() {
        assert_eq!(
            one("resize grow width 10 px or 5 ppt"),
            Command::Resize {
                axis: Axis::Row,
                grow: true,
                amount: Amount::Px(10)
            }
        );
    }

    #[test]
    fn the_standalone_commands_parse() {
        assert_eq!(one("kill"), Command::Kill);
        assert_eq!(one("minimize"), Command::Minimize(None));
        assert_eq!(one("quit"), Command::Quit(None));
        let by_id = Criteria {
            con_id: Some(7),
            ..Criteria::default()
        };
        assert_eq!(
            one("[con_id=7] minimize"),
            Command::Minimize(Some(by_id.clone()))
        );
        assert_eq!(one("[con_id=7] quit"), Command::Quit(Some(by_id)));
        assert_eq!(one("exit"), Command::Exit);
        assert_eq!(one("logout"), Command::Logout);
        assert_eq!(one("fullscreen"), Command::Fullscreen);
        assert_eq!(one("fullscreen toggle"), Command::Fullscreen);
        assert_eq!(one("tiling toggle"), Command::Tiling(Toggle::Toggle));
        assert_eq!(one("tiling enable"), Command::Tiling(Toggle::Enable));
        assert_eq!(one("tiling disable"), Command::Tiling(Toggle::Disable));
        assert_eq!(one("tiling"), Command::Tiling(Toggle::Toggle));
    }

    #[test]
    fn gaps_reaches_this_workspace_unless_told_otherwise() {
        // The bare form is sway's: this workspace only.
        assert_eq!(
            one("gaps inner 12"),
            Command::Gaps {
                scope: GapScope::Inner,
                target: GapTarget::Current,
                amount: 12
            }
        );
        assert_eq!(
            one("gaps inner 12 current"),
            Command::Gaps {
                scope: GapScope::Inner,
                target: GapTarget::Current,
                amount: 12
            }
        );
        assert_eq!(
            one("gaps outer 4 all"),
            Command::Gaps {
                scope: GapScope::Outer,
                target: GapTarget::All,
                amount: 4
            }
        );
        // sway's own word order reads the same.
        assert_eq!(
            one("gaps outer all set 4"),
            Command::Gaps {
                scope: GapScope::Outer,
                target: GapTarget::All,
                amount: 4
            }
        );
    }

    #[test]
    fn a_semicolon_separates_commands() {
        assert_eq!(
            parse("focus left; move right ; split v").unwrap(),
            vec![
                Command::Focus(Direction::Left),
                Command::Move(Direction::Right),
                Command::Split(AxisArg::Axis(Axis::Column)),
            ]
        );
    }

    #[test]
    fn empty_input_is_no_commands() {
        assert!(parse("").unwrap().is_empty());
        assert!(parse("  ;  ; ").unwrap().is_empty());
    }

    // ── Errors ───────────────────────────────────────────────────────────

    #[test]
    fn an_unknown_command_points_at_its_first_word() {
        let error = error("focus left; frobnicate");
        assert_eq!(error.offset, 12);
        assert_eq!(error.message, "Unknown/invalid command 'frobnicate'");
    }

    #[test]
    fn a_bad_argument_points_at_the_argument() {
        let error = error("focus sideways");
        assert_eq!(error.offset, 6);
        assert_eq!(
            error.message,
            "Invalid focus command (expected left|right|up|down|parent|child|mode_toggle)"
        );
    }

    #[test]
    fn a_missing_argument_points_past_the_command() {
        assert_eq!(error("focus").offset, 5, "just past `focus`");
        assert_eq!(error("resize grow width").offset, 17);
    }

    #[test]
    fn trailing_junk_is_an_error_at_the_junk() {
        let error = error("focus left up");
        assert_eq!(error.offset, 11);
        assert_eq!(error.message, "Unknown/invalid command 'up'");
    }

    #[test]
    fn a_criteria_focuses_the_window_it_names() {
        assert_eq!(
            parse(r#"[app_id="firefox"] focus"#).unwrap(),
            vec![Command::FocusWindow(Criteria {
                app_id: Some("firefox".into()),
                ..Criteria::default()
            })]
        );
    }

    #[test]
    fn a_criteria_reads_titles_spaces_quotes_and_x11_class() {
        let only = |text: &str| match parse(text).unwrap().remove(0) {
            Command::FocusWindow(criteria) => criteria,
            other => panic!("{other:?}"),
        };
        assert_eq!(
            only(r#"[title="Two Words"] focus"#).title.unwrap(),
            "Two Words"
        );
        // `class` is the X11 spelling and lands where app_id does.
        assert_eq!(only(r#"[class="Emacs"] focus"#).app_id.unwrap(), "Emacs");
        // Quotes are optional, and both fields may be given at once.
        let both = only(r#"[app_id=foot title="build"] focus"#);
        assert_eq!(both.app_id.unwrap(), "foot");
        assert_eq!(both.title.unwrap(), "build");
        // A criteria rides through `;` like any other command.
        assert_eq!(
            parse(r#"workspace 2; [app_id="foot"] focus"#)
                .unwrap()
                .len(),
            2
        );
    }

    fn window<'a>(app_id: &'a str, title: &'a str) -> WindowFacts<'a> {
        WindowFacts {
            app_id,
            title,
            con_id: 7,
            pid: Some(4242),
        }
    }

    #[test]
    fn matching_is_case_insensitive_substring_and_never_matches_nothing() {
        let chrome = Criteria {
            app_id: Some("chrome".into()),
            ..Criteria::default()
        };
        assert!(chrome.matches(&window("google-chrome", "anything")));
        assert!(chrome.matches(&window("Google-Chrome", "")));
        assert!(!chrome.matches(&window("firefox", "chrome is in the title")));
        // Both fields set means both must hold.
        let narrow = Criteria {
            app_id: Some("foot".into()),
            title: Some("build".into()),
            ..Criteria::default()
        };
        assert!(narrow.matches(&window("foot", "build — make")));
        assert!(!narrow.matches(&window("foot", "editing")));
        // An empty criteria must not focus something at random.
        assert!(!Criteria::default().matches(&window("foot", "anything")));
    }

    #[test]
    fn con_id_and_pid_pick_one_window_exactly() {
        let only = |text: &str| match parse(text).unwrap().remove(0) {
            Command::FocusWindow(criteria) => criteria,
            other => panic!("{other:?}"),
        };
        let by_id = only("[con_id=7] focus");
        assert!(by_id.matches(&window("foot", "")));
        assert!(!by_id.matches(&WindowFacts {
            con_id: 70,
            ..window("foot", "")
        }));
        let by_pid = only(r#"[pid="4242"] focus"#);
        assert!(by_pid.matches(&window("foot", "")));
        assert!(!by_pid.matches(&WindowFacts {
            pid: Some(42),
            ..window("foot", "")
        }));
        // A window whose process is unknown matches no pid.
        assert!(!by_pid.matches(&WindowFacts {
            pid: None,
            ..window("foot", "")
        }));
        assert!(error("[con_id=seven] focus")
            .message
            .contains("expected a number"));
    }

    #[test]
    fn a_criteria_on_anything_but_focus_is_refused() {
        for text in [r#"[app_id="foot"] kill"#, r#"[app_id="foot"] move left"#] {
            let error = error(text);
            assert!(
                error.message.contains("does not support"),
                "{text}: {}",
                error.message
            );
        }
        assert!(error(r#"[app_id="foot"]"#)
            .message
            .contains("does not support"));
        assert!(error(r#"[app_id="foot" focus"#)
            .message
            .contains("does not support"));
    }

    #[test]
    fn the_unsupported_commands_say_so() {
        for (text, offset) in [
            ("layout tabbed", 7),
            ("layout stacking", 7),
            ("resize set width 30 ppt", 7),
        ] {
            let error = error(text);
            assert_eq!(error.offset, offset, "{text}");
            assert!(
                error.message.contains("does not support"),
                "{text}: {}",
                error.message
            );
        }
    }

    #[test]
    fn floating_takes_the_three_state_argument() {
        assert_eq!(one("floating toggle"), Command::Floating(Toggle::Toggle));
        assert_eq!(one("floating"), Command::Floating(Toggle::Toggle));
        assert_eq!(one("floating enable"), Command::Floating(Toggle::Enable));
        assert_eq!(one("floating disable"), Command::Floating(Toggle::Disable));
        assert_eq!(one("floating on"), Command::Floating(Toggle::Enable));
        assert_eq!(one("floating off"), Command::Floating(Toggle::Disable));
        let error = error("floating sideways");
        assert_eq!(error.offset, 9);
        assert!(error.message.contains("toggle|enable|disable"));
    }

    #[test]
    fn focus_crosses_between_the_layers() {
        assert_eq!(one("focus mode_toggle"), Command::FocusMode(None));
        assert_eq!(
            one("focus floating"),
            Command::FocusMode(Some(Layer::Floating))
        );
        assert_eq!(one("focus tiling"), Command::FocusMode(Some(Layer::Tiled)));
    }

    #[test]
    fn an_offset_is_a_byte_index_into_the_whole_string() {
        let error = error("split v; layout tabbed");
        assert_eq!(&"split v; layout tabbed"[error.offset..], "tabbed");
    }
}
