//! Every otto-kit control in one live window, in the file browser's chrome.
//!
//! A sheet for judging the kit by eye: contrast, alignment and depth, control
//! by control, in light and dark. The window has the shape of `otto-files`: a
//! full-height frosted sidebar with the window controls and a source list, a
//! tall header with a back/forward pair, a title, a subtitle and trailing
//! header buttons, and an opaque content sheet. The sheet carries the
//! controls in two columns:
//!
//! - buttons in every variant and state, and push buttons
//! - sliders: plain, with a readout, stepped, and disabled
//! - toggles, which animate their flip
//! - segmented controls, normal and locked
//! - pop-up buttons that open their menus, on the value and below the field
//! - a text field, selectable text, and a scrolling list with its scrollbar
//!
//! A right-click on the sheet opens a context menu, the header's trailing
//! button opens another, and Ctrl+P or Super+P opens a command palette like
//! the one in Files. Everything responds: hover, press, drag, type, select.
//!
//! The theme follows the desktop's color scheme over the portal and changes
//! live. Without a portal answer, `OTTO_COLOR_SCHEME=light` or `=dark` picks
//! one.
//!
//! Geometry lives in the `*_rect` / `*_at` helpers so drawing and hit-testing
//! read the same numbers, which is the otto-kit convention.
//!
//! ```sh
//! cargo run -p otto-kit --example kitchen_sink
//! OTTO_COLOR_SCHEME=light cargo run -p otto-kit --example kitchen_sink
//! ```

// Rust guideline compliant 2026-02-21

use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use otto_kit::components::button::{Button, ButtonState, ButtonVariant};
use otto_kit::components::context_menu::ContextMenu;
use otto_kit::components::dropdown::field::{self as dropdown_field, Placement};
use otto_kit::components::floating_card::{self, Frost};
use otto_kit::components::item_list::item::{self as item_list, Item, Origin};
use otto_kit::components::more_button;
use otto_kit::components::nav_pair::{self, NavPair};
use otto_kit::components::push_button::{self, PushButton};
use otto_kit::components::segmented::{self, Segment, SegmentedInteraction};
use otto_kit::components::selectable_text::{TextRun, TextSelection};
use otto_kit::components::source_list::{self, SourceListItem, SourceListLayout};
use otto_kit::components::text_input::key_for;
use otto_kit::components::titlebar::{WindowControl, WindowControls};
use otto_kit::components::window::resize;
use otto_kit::events::{
    KeyEvent, KeyState, Keysym, PointerEvent, PointerEventKind, WindowConfigure, BTN_LEFT,
    BTN_RIGHT,
};
use otto_kit::prelude::*;
use otto_kit::{backdrop, clipboard, cmd_held, corners};
use skia_safe::{Contains, PaintStyle, Point, RRect};
use smithay_client_toolkit::shell::xdg::{XdgPositioner, XdgSurface};
use wayland_client::protocol::wl_surface;
use wayland_protocols::xdg::shell::client::xdg_positioner;

// ---------------------------------------------------------------------------
// Window and chrome
// ---------------------------------------------------------------------------

const WINDOW_W: f32 = 1100.0;
const WINDOW_H: f32 = 760.0;
const CORNER: f32 = 12.0;

/// Full-height sidebar; the header sits beside it, not above it.
const SIDEBAR_W: f32 = 232.0;
const HEADER_H: f32 = 74.0;
const CONTENT_PAD: f32 = 20.0;
const CONTROLS_INSET: f32 = 18.0;
/// Slack around the window controls that still counts as hovering them.
const CONTROLS_HOVER_SLACK: f32 = 4.0;

/// Optical centers of the header's lines and controls, within `HEADER_H`.
const TITLE_CY: f32 = 25.0;
const SUBTITLE_CY: f32 = 51.0;
const CONTROL_CY: f32 = 27.0;
/// The trailing controls sit a little lower, level with the title's body.
const TRAILING_CY: f32 = 30.0;

/// The sidebar's "Places" caption and the first row under it.
const PLACES_X: f32 = 20.0;
const PLACES_CY: f32 = 54.0;
const LIST_TOP: f32 = 72.0;

const NAV_BTN_H: f32 = nav_pair::HEIGHT;
const TITLE_GAP: f32 = 10.0;

/// The view switcher and the "more" capsule at the header's trailing end.
const SWITCHER_SEG_W: f32 = 38.0;
const SWITCHER_H: f32 = 26.0;
const CAPSULE_W: f32 = 36.0;
const TRAILING_GAP: f32 = 8.0;

// ---------------------------------------------------------------------------
// The sheet
// ---------------------------------------------------------------------------

const COLUMN_W: f32 = 380.0;
const COLUMN_GAP: f32 = 40.0;
const CONTENT_TOP: f32 = HEADER_H + CONTENT_PAD;
const COLUMN_A_X: f32 = SIDEBAR_W + CONTENT_PAD;
const COLUMN_B_X: f32 = COLUMN_A_X + COLUMN_W + COLUMN_GAP;
/// The band a group's caption sits in, above its first row.
const CAPTION_H: f32 = 24.0;
const ROW_PITCH: f32 = 36.0;
const GROUP_GAP: f32 = 20.0;
/// The leading column a row's label sits in, before its control.
const LABEL_W: f32 = 96.0;

const BUTTONS_TOP: f32 = CONTENT_TOP;
const BUTTON_ROWS: usize = 3;
const SLIDERS_TOP: f32 = group_after(BUTTONS_TOP, BUTTON_ROWS);
const TOGGLES_TOP: f32 = group_after(SLIDERS_TOP, SLIDERS.len());

const SEGMENTED_TOP: f32 = CONTENT_TOP;
const SEGMENTED_ROWS: usize = 2;
const DROPDOWNS_TOP: f32 = group_after(SEGMENTED_TOP, SEGMENTED_ROWS);
const FIELD_TOP: f32 = group_after(DROPDOWNS_TOP, DROPDOWNS.len());
const SELECTABLE_TOP: f32 = group_after(FIELD_TOP, 1);
const SELECTABLE_LINE_H: f32 = 22.0;
const SCROLL_TOP: f32 =
    SELECTABLE_TOP + CAPTION_H + SELECTABLE_LINE_H * SELECTABLE_LINES.len() as f32 + GROUP_GAP;
const SCROLL_BOX_H: f32 = 160.0;
const SCROLL_RADIUS: f32 = 8.0;
const SCROLL_ROWS: usize = 40;
const SCROLL_ROW_H: f32 = 28.0;
const SCROLL_TEXT_INSET: f32 = 12.0;

/// Small enough to fit both columns and the scrolling list, no smaller.
const MIN_W: f32 = COLUMN_B_X + COLUMN_W + CONTENT_PAD;
const MIN_H: f32 = SCROLL_TOP + CAPTION_H + SCROLL_BOX_H + CONTENT_PAD;

const BUTTON_W: f32 = 70.0;
const BUTTON_H: f32 = 28.0;
const BUTTON_GAP: f32 = 7.5;
const PUSH_GAP: f32 = 10.0;
const SLIDER_H: f32 = 24.0;
const DROPDOWN_W: f32 = 200.0;
const FIELD_H: f32 = 28.0;

/// The top of the group whose first row follows `rows` rows starting at `top`.
const fn group_after(top: f32, rows: usize) -> f32 {
    top + CAPTION_H + rows as f32 * ROW_PITCH + GROUP_GAP
}

/// The optical center of row `index` in the group starting at `top`.
fn row_cy(top: f32, index: usize) -> f32 {
    top + CAPTION_H + ROW_PITCH * index as f32 + ROW_PITCH / 2.0
}

const PLACES: [&str; 6] = [
    "Overview",
    "Documents",
    "Downloads",
    "Pictures",
    "Music",
    "Projects",
];

const BUTTON_VARIANTS: [(&str, ButtonVariant); 5] = [
    ("Primary", ButtonVariant::Primary),
    ("Secondary", ButtonVariant::Secondary),
    ("Outline", ButtonVariant::Outline),
    ("Ghost", ButtonVariant::Ghost),
    ("Danger", ButtonVariant::Danger),
];

/// Push buttons: label, role, pill shape, enabled.
const PUSH_BUTTONS: [(&str, push_button::Role, bool, bool); 4] = [
    ("Cancel", push_button::Role::Normal, false, true),
    ("Save", push_button::Role::Default, false, true),
    ("Pill", push_button::Role::Normal, true, true),
    ("Disabled", push_button::Role::Normal, false, false),
];

/// How a slider shows its value beside the track.
#[derive(Clone, Copy)]
enum Readout {
    None,
    Percent,
    Whole,
}

struct SliderSpec {
    label: &'static str,
    min: f32,
    max: f32,
    step: Option<f32>,
    initial: f32,
    readout: Readout,
    enabled: bool,
}

const SLIDERS: [SliderSpec; 4] = [
    SliderSpec {
        label: "Volume",
        min: 0.0,
        max: 1.0,
        step: None,
        initial: 0.25,
        readout: Readout::None,
        enabled: true,
    },
    SliderSpec {
        label: "Brightness",
        min: 0.0,
        max: 1.0,
        step: None,
        initial: 0.6,
        readout: Readout::Percent,
        enabled: true,
    },
    SliderSpec {
        label: "Steps",
        min: 0.0,
        max: 10.0,
        step: Some(1.0),
        initial: 4.0,
        readout: Readout::Whole,
        enabled: true,
    },
    SliderSpec {
        label: "Disabled",
        min: 0.0,
        max: 1.0,
        step: None,
        initial: 0.4,
        readout: Readout::None,
        enabled: false,
    },
];

/// Toggles: label, initial value, enabled.
const TOGGLES: [(&str, bool, bool); 3] = [
    ("Wi-Fi", true, true),
    ("Bluetooth", false, true),
    ("Airplane Mode", false, false),
];
const WIFI: usize = 0;
const BLUETOOTH: usize = 1;

const PERIODS: [&str; 4] = ["Day", "Week", "Month", "Year"];
const LOCKED_PERIOD: usize = 1;

struct DropdownSpec {
    label: &'static str,
    options: &'static [&'static str],
    placement: Placement,
}

const DROPDOWNS: [DropdownSpec; 2] = [
    DropdownSpec {
        label: "Sort by",
        options: &["Name", "Kind", "Date Modified", "Size"],
        placement: Placement::OnValue,
    },
    DropdownSpec {
        label: "Group by",
        options: &["None", "Day", "Month", "Year"],
        placement: Placement::Below,
    },
];

const SELECTABLE_LINES: [&str; 3] = [
    "Drag across these lines to select them.",
    "A double-click picks a word, Ctrl+C copies.",
    "The selection runs on from one line to the next.",
];

/// Draws a stand-in glyph centered on a point, for when Solar is missing.
type GlyphFallback = fn(&Canvas, Point, Color);

const SWITCHER_GLYPHS: [(&str, GlyphFallback); 3] = [
    ("otto-view-list-symbolic", draw_list_glyph),
    ("otto-view-grid-symbolic", draw_grid_glyph),
    ("otto-view-columns-symbolic", draw_columns_glyph),
];

// ---------------------------------------------------------------------------
// Command palette
// ---------------------------------------------------------------------------

const PALETTE_W: f32 = 560.0;
const PALETTE_MIN_W: f32 = 240.0;
const PALETTE_MARGIN: f32 = 48.0;
const PALETTE_RIGHT_INSET: f32 = 12.0;
const PALETTE_TOP: f32 = HEADER_H - 30.0;
const PALETTE_FIELD_H: f32 = 46.0;
const PALETTE_FIELD_INSET: f32 = 14.0;
const PALETTE_ROW_H: f32 = 28.0;
const PALETTE_PAD: f32 = 8.0;
const PALETTE_ROW_RADIUS: f32 = 7.0;
const PALETTE_TEXT_INSET: f32 = 8.0;
const PALETTE_MAX_ROWS: usize = 9;
const PALETTE_CARD_RADIUS: f32 = 14.0;
/// The highlighted row's quieter text: white, a little dimmed.
const PALETTE_DIM_ON_ACCENT: Color = Color::from_argb(0xC8, 0xFF, 0xFF, 0xFF);

// ---------------------------------------------------------------------------
// Timing
// ---------------------------------------------------------------------------

/// The loop's pace while something animates: a toggle flip, a fling.
const ANIMATION_TICK: Duration = Duration::from_millis(16);
/// The loop's pace while only a caret blinks.
const CARET_TICK: Duration = Duration::from_millis(100);
const DOUBLE_CLICK: Duration = Duration::from_millis(400);
const CLICK_SLOP: f32 = 4.0;

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// Everything the menus and the palette can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    GoTo(usize),
    Back,
    Forward,
    ToggleWifi,
    ToggleBluetooth,
    ResetSliders,
    ClearText,
    ScrollToTop,
    OpenPalette,
    Quit,
}

impl Command {
    /// The action id a menu item carries for this command.
    fn id(self) -> String {
        match self {
            Self::GoTo(index) => format!("goto:{index}"),
            Self::Back => "back".into(),
            Self::Forward => "forward".into(),
            Self::ToggleWifi => "toggle-wifi".into(),
            Self::ToggleBluetooth => "toggle-bluetooth".into(),
            Self::ResetSliders => "reset-sliders".into(),
            Self::ClearText => "clear-text".into(),
            Self::ScrollToTop => "scroll-to-top".into(),
            Self::OpenPalette => "palette".into(),
            Self::Quit => "quit".into(),
        }
    }

    fn from_id(id: &str) -> Option<Self> {
        if let Some(index) = id.strip_prefix("goto:") {
            return index.parse().ok().map(Self::GoTo);
        }
        Some(match id {
            "back" => Self::Back,
            "forward" => Self::Forward,
            "toggle-wifi" => Self::ToggleWifi,
            "toggle-bluetooth" => Self::ToggleBluetooth,
            "reset-sliders" => Self::ResetSliders,
            "clear-text" => Self::ClearText,
            "scroll-to-top" => Self::ScrollToTop,
            "palette" => Self::OpenPalette,
            "quit" => Self::Quit,
            _ => return None,
        })
    }
}

/// One row of the palette: what it says, the group it belongs to, and what
/// it does.
struct PaletteCommand {
    title: String,
    detail: &'static str,
    command: Command,
}

fn palette_commands() -> Vec<PaletteCommand> {
    let places = PLACES
        .iter()
        .enumerate()
        .map(|(index, place)| PaletteCommand {
            title: format!("Go to {place}"),
            detail: "Places",
            command: Command::GoTo(index),
        });
    let others = [
        ("Go Back", "Navigation", Command::Back),
        ("Go Forward", "Navigation", Command::Forward),
        ("Toggle Wi-Fi", "Toggles", Command::ToggleWifi),
        ("Toggle Bluetooth", "Toggles", Command::ToggleBluetooth),
        ("Reset Sliders", "Sliders", Command::ResetSliders),
        ("Clear Text Field", "Text", Command::ClearText),
        ("Scroll List to Top", "Scrolling", Command::ScrollToTop),
    ]
    .into_iter()
    .map(|(title, detail, command)| PaletteCommand {
        title: title.into(),
        detail,
        command,
    });
    places.chain(others).collect()
}

/// The palette's commands as rankable items: matched on the title, and on
/// the group name too.
fn palette_items(commands: &[PaletteCommand]) -> Vec<Item> {
    commands
        .iter()
        .enumerate()
        .map(|(index, command)| Item {
            title: command.title.clone(),
            subtitle: None,
            icon: None,
            activity: None,
            checked: None,
            search_terms: vec![command.detail.to_lowercase()],
            pill: None,
            heading: false,
            origin: Origin { source: 0, index },
        })
        .collect()
}

/// The palette while it is up: its field, and the commands matching it.
struct Palette {
    field: TextInput,
    matches: Vec<usize>,
    highlighted: usize,
}

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

use nav_pair::NavSide as Nav;

/// Anything the pointer can be over that answers to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Control(WindowControl),
    Place(usize),
    Nav(Nav),
    Switcher(usize),
    More,
    Button(usize),
    Push(usize),
    Slider(usize),
    Toggle(usize),
    Period(usize),
    Dropdown(usize),
    Field,
    Text,
    Scroll,
}

/// What a pointer event leaves to do once the state lock is released: menus
/// call back into the state from their own surfaces, so they open outside it.
enum After {
    Nothing,
    Control(WindowControl),
    OpenMore(u32),
    OpenDropdown(usize, u32),
    OpenContext(f32, f32, u32),
}

/// Counts presses landing close together in time and place.
#[derive(Default)]
struct ClickCount {
    last: Option<(Instant, f32, f32)>,
    count: u32,
}

impl ClickCount {
    fn press(&mut self, x: f32, y: f32, now: Instant) -> u32 {
        let repeat = self.last.is_some_and(|(at, lx, ly)| {
            now.duration_since(at) < DOUBLE_CLICK
                && (x - lx).abs() < CLICK_SLOP
                && (y - ly).abs() < CLICK_SLOP
        });
        self.count = if repeat { self.count + 1 } else { 1 };
        self.last = Some((now, x, y));
        self.count
    }
}

struct Ui {
    size: (f32, f32),
    activated: bool,
    mods: Modifiers,
    places: Vec<SourceListItem>,
    history: Vec<usize>,
    cursor: usize,
    hover: Option<Target>,
    pressed: Option<Target>,
    controls_hovered: bool,
    status: Option<String>,
    view_mode: usize,
    period: usize,
    sliders: [f32; SLIDERS.len()],
    slider_drag: SliderDrag,
    toggles: [bool; TOGGLES.len()],
    flips: [Option<toggle::Flip>; TOGGLES.len()],
    dropdowns: [usize; DROPDOWNS.len()],
    dropdown_open: [bool; DROPDOWNS.len()],
    more_open: bool,
    field: TextInput,
    field_caret: bool,
    selection: TextSelection,
    scroll: ScrollView,
    commands: Vec<PaletteCommand>,
    items: Vec<Item>,
    palette: Option<Palette>,
    clicks: ClickCount,
    last_tick: Instant,
}

impl Ui {
    fn new() -> Self {
        let theme = AppContext::current_theme();
        let mut scroll = ScrollView::new(scroll_rect());
        scroll.set_content_length(SCROLL_ROWS as f32 * SCROLL_ROW_H);
        let commands = palette_commands();
        let items = palette_items(&commands);
        Self {
            size: (WINDOW_W, WINDOW_H),
            activated: true,
            mods: Modifiers::default(),
            places: PLACES.into_iter().map(SourceListItem::new).collect(),
            history: vec![0],
            cursor: 0,
            hover: None,
            pressed: None,
            controls_hovered: false,
            status: None,
            view_mode: 0,
            period: 1,
            sliders: SLIDERS.map(|s| s.initial),
            slider_drag: SliderDrag::default(),
            toggles: TOGGLES.map(|(_, on, _)| on),
            flips: [None; TOGGLES.len()],
            dropdowns: [0; DROPDOWNS.len()],
            dropdown_open: [false; DROPDOWNS.len()],
            more_open: false,
            field: new_field(&theme),
            field_caret: false,
            selection: TextSelection::new(),
            scroll,
            commands,
            items,
            palette: None,
            clicks: ClickCount::default(),
            last_tick: Instant::now(),
        }
    }

    fn current_place(&self) -> usize {
        self.history[self.cursor]
    }

    fn can_go(&self, nav: Nav) -> bool {
        match nav {
            Nav::Back => self.cursor > 0,
            Nav::Forward => self.cursor + 1 < self.history.len(),
        }
    }

    /// Select place `index`, as a visit: what was forward of here is dropped.
    fn visit(&mut self, index: usize) {
        if index == self.current_place() {
            return;
        }
        self.history.truncate(self.cursor + 1);
        self.history.push(index);
        self.cursor += 1;
    }

    fn go(&mut self, nav: Nav) {
        if !self.can_go(nav) {
            return;
        }
        match nav {
            Nav::Back => self.cursor -= 1,
            Nav::Forward => self.cursor += 1,
        }
    }

    fn toggle_fraction(&self, index: usize) -> f32 {
        self.flips[index].as_ref().map_or_else(
            || toggle::knob_fraction_for(self.toggles[index]),
            toggle::Flip::fraction,
        )
    }

    fn flip(&mut self, index: usize) {
        let current = self.toggle_fraction(index);
        self.toggles[index] = !self.toggles[index];
        self.flips[index] = Some(toggle::Flip::start(current, self.toggles[index]));
    }

    fn run(&mut self, command: Command) {
        match command {
            Command::GoTo(index) => self.visit(index),
            Command::Back => self.go(Nav::Back),
            Command::Forward => self.go(Nav::Forward),
            Command::ToggleWifi => self.flip(WIFI),
            Command::ToggleBluetooth => self.flip(BLUETOOTH),
            Command::ResetSliders => self.sliders = SLIDERS.map(|s| s.initial),
            Command::ClearText => self.field.set_value(""),
            Command::ScrollToTop => {
                self.scroll.scroll_to(0.0);
                self.scroll.flash_scrollbar();
            }
            Command::OpenPalette => self.open_palette(),
            Command::Quit => std::process::exit(0),
        }
    }

    fn open_palette(&mut self) {
        let theme = AppContext::current_theme();
        let card = palette_card_rect(self.size.0, 0);
        let field_rect = palette_field_rect(card);
        let mut field = TextInput::new("", palette_field_style(&theme))
            .with_size(field_rect.width(), field_rect.height());
        field.state = TextInputState::new("").with_placeholder("Type a command");
        field.state.set_focused(true);
        self.field.state.set_focused(false);
        self.selection.clear();
        let mut palette = Palette {
            field,
            matches: Vec::new(),
            highlighted: 0,
        };
        refilter(&mut palette, &self.items);
        self.palette = Some(palette);
    }

    /// Run the palette's row `row` and put the palette away.
    fn run_palette_row(&mut self, row: usize) {
        let Some(palette) = self.palette.take() else {
            return;
        };
        if let Some(&index) = palette.matches.get(row) {
            let command = self.commands[index].command;
            self.status = Some(format!(
                "Ran \u{201C}{}\u{201D}",
                self.commands[index].title
            ));
            self.run(command);
        }
    }

    /// Give every themed piece of state the current theme.
    fn restyle(&mut self, theme: &Theme) {
        self.field.style = TextInputStyle::with_theme(theme.clone());
        if let Some(palette) = self.palette.as_mut() {
            palette.field.style = palette_field_style(theme);
        }
    }

    /// Advance animations. Returns whether anything on screen changed.
    fn tick(&mut self) -> bool {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;
        let mut changed = false;
        for flip in &mut self.flips {
            if let Some(running) = flip {
                changed = true;
                if !running.is_running() {
                    *flip = None;
                }
            }
        }
        if self.scroll.is_animating() {
            self.scroll.tick();
            changed = true;
        }
        self.field.tick(dt);
        let caret = self.field.state.focused() && self.field.caret_visible();
        changed |= caret != self.field_caret;
        self.field_caret = caret;
        if let Some(palette) = self.palette.as_mut() {
            palette.field.tick(dt);
            changed = true;
        }
        changed
    }

    fn is_animating(&self) -> bool {
        self.flips.iter().any(Option::is_some) || self.scroll.is_animating()
    }

    fn wants_caret_tick(&self) -> bool {
        self.field.state.focused() || self.palette.is_some()
    }
}

fn new_field(theme: &Theme) -> TextInput {
    let rect = field_rect();
    let mut field = TextInput::new("", TextInputStyle::with_theme(theme.clone()))
        .with_size(rect.width(), rect.height());
    field.state = TextInputState::new("").with_placeholder("Type something");
    field
}

/// The palette's field: no box and no ring, set large, as in Files.
fn palette_field_style(theme: &Theme) -> TextInputStyle {
    let mut style = TextInputStyle::with_theme(theme.clone());
    style.background = Color::TRANSPARENT;
    style.focus_ring_width = 0.0;
    style.horizontal_padding = 0.0;
    style.text_style = styles::TITLE_3;
    style
}

fn refilter(palette: &mut Palette, items: &[Item]) {
    palette.matches = item_list::rank(items, palette.field.value())
        .into_iter()
        .take(PALETTE_MAX_ROWS)
        .map(|m| m.index)
        .collect();
    palette.highlighted = 0;
}

// ---------------------------------------------------------------------------
// Geometry
// ---------------------------------------------------------------------------

fn window_controls() -> WindowControls {
    WindowControls::new().at(CONTROLS_INSET, CONTROLS_INSET)
}

fn list_layout(count: usize) -> SourceListLayout {
    SourceListLayout::compute(count, 0.0, LIST_TOP, SIDEBAR_W)
}

fn content_viewport(width: f32, height: f32) -> Rect {
    Rect::from_ltrb(SIDEBAR_W, HEADER_H, width, height)
}

fn nav_group_rect() -> Rect {
    Rect::from_xywh(
        SIDEBAR_W + CONTENT_PAD,
        CONTROL_CY - nav_pair::HEIGHT / 2.0,
        nav_pair::WIDTH,
        nav_pair::HEIGHT,
    )
}

fn nav_rect(nav: Nav) -> Rect {
    nav_pair::side_rect(nav_group_rect(), nav)
}

fn title_x() -> f32 {
    nav_group_rect().right + TITLE_GAP
}

fn more_rect(width: f32) -> Rect {
    Rect::from_xywh(
        width - CONTENT_PAD - CAPSULE_W,
        TRAILING_CY - NAV_BTN_H / 2.0,
        CAPSULE_W,
        NAV_BTN_H,
    )
}

fn switcher_rect(width: f32) -> Rect {
    let w = SWITCHER_SEG_W * SWITCHER_GLYPHS.len() as f32;
    Rect::from_xywh(
        more_rect(width).left - TRAILING_GAP - w,
        TRAILING_CY - SWITCHER_H / 2.0,
        w,
        SWITCHER_H,
    )
}

fn button_rect(row: usize, index: usize) -> Rect {
    Rect::from_xywh(
        COLUMN_A_X + index as f32 * (BUTTON_W + BUTTON_GAP),
        row_cy(BUTTONS_TOP, row) - BUTTON_H / 2.0,
        BUTTON_W,
        BUTTON_H,
    )
}

fn push_rect(index: usize) -> Rect {
    let left = PUSH_BUTTONS[..index]
        .iter()
        .map(|(label, ..)| push_button::width(label) + PUSH_GAP)
        .sum::<f32>();
    Rect::from_xywh(
        COLUMN_A_X + left,
        row_cy(BUTTONS_TOP, 2) - push_button::HEIGHT / 2.0,
        push_button::width(PUSH_BUTTONS[index].0),
        push_button::HEIGHT,
    )
}

fn slider_rect(index: usize) -> Rect {
    Rect::from_xywh(
        COLUMN_A_X + LABEL_W,
        row_cy(SLIDERS_TOP, index) - SLIDER_H / 2.0,
        COLUMN_W - LABEL_W,
        SLIDER_H,
    )
}

fn toggle_rect(index: usize) -> Rect {
    Rect::from_xywh(
        COLUMN_A_X + COLUMN_W - TOGGLE_WIDTH,
        row_cy(TOGGLES_TOP, index) - TOGGLE_HEIGHT / 2.0,
        TOGGLE_WIDTH,
        TOGGLE_HEIGHT,
    )
}

fn segmented_rect(row: usize) -> Rect {
    Rect::from_xywh(
        COLUMN_B_X + LABEL_W,
        row_cy(SEGMENTED_TOP, row) - segmented::HEIGHT / 2.0,
        COLUMN_W - LABEL_W,
        segmented::HEIGHT,
    )
}

fn dropdown_rect(index: usize) -> Rect {
    Rect::from_xywh(
        COLUMN_B_X + LABEL_W,
        row_cy(DROPDOWNS_TOP, index) - dropdown_field::HEIGHT / 2.0,
        DROPDOWN_W,
        dropdown_field::HEIGHT,
    )
}

fn field_rect() -> Rect {
    Rect::from_xywh(
        COLUMN_B_X + LABEL_W,
        row_cy(FIELD_TOP, 0) - FIELD_H / 2.0,
        COLUMN_W - LABEL_W,
        FIELD_H,
    )
}

fn text_runs(theme: &Theme) -> Vec<TextRun> {
    let colors = [
        theme.text_primary,
        theme.text_secondary,
        theme.text_tertiary,
    ];
    SELECTABLE_LINES
        .iter()
        .zip(colors)
        .enumerate()
        .map(|(i, (line, color))| {
            let cy = SELECTABLE_TOP + CAPTION_H + SELECTABLE_LINE_H * (i as f32 + 0.5);
            TextRun::at(*line, styles::BODY, color, COLUMN_B_X, cy)
        })
        .collect()
}

fn scroll_rect() -> Rect {
    Rect::from_xywh(COLUMN_B_X, SCROLL_TOP + CAPTION_H, COLUMN_W, SCROLL_BOX_H)
}

/// The palette's card for a window `width` wide with `rows` result rows.
fn palette_card_rect(width: f32, rows: usize) -> Rect {
    let w = PALETTE_W.min(width - PALETTE_MARGIN).max(PALETTE_MIN_W);
    let list_h = if rows == 0 {
        0.0
    } else {
        PALETTE_PAD * 2.0 + rows as f32 * PALETTE_ROW_H
    };
    Rect::from_xywh(
        (width - w - PALETTE_RIGHT_INSET).round(),
        PALETTE_TOP,
        w,
        PALETTE_FIELD_H + list_h,
    )
}

/// How many rows the palette shows: its matches, or one for the empty state.
fn palette_rows(palette: &Palette) -> usize {
    palette.matches.len().max(1)
}

fn palette_field_rect(card: Rect) -> Rect {
    Rect::from_xywh(
        card.left + PALETTE_FIELD_INSET,
        card.top,
        card.width() - PALETTE_FIELD_INSET * 2.0,
        PALETTE_FIELD_H,
    )
}

fn palette_row_rect(card: Rect, row: usize) -> Rect {
    Rect::from_xywh(
        card.left + PALETTE_PAD,
        card.top + PALETTE_FIELD_H + PALETTE_PAD + row as f32 * PALETTE_ROW_H,
        card.width() - PALETTE_PAD * 2.0,
        PALETTE_ROW_H,
    )
}

fn palette_row_at(palette: &Palette, card: Rect, x: f32, y: f32) -> Option<usize> {
    (0..palette.matches.len()).find(|&row| palette_row_rect(card, row).contains(Point::new(x, y)))
}

/// What the pointer is over at `(x, y)`, the one hit-test drawing and input
/// both read.
fn target_at(ui: &Ui, x: f32, y: f32) -> Option<Target> {
    let point = Point::new(x, y);
    let width = ui.size.0;
    if let Some(control) = window_controls().control_at(x, y) {
        return Some(Target::Control(control));
    }
    if x < SIDEBAR_W {
        return list_layout(ui.places.len())
            .item_at(x, y)
            .map(Target::Place);
    }
    if let Some(nav) = [Nav::Back, Nav::Forward]
        .into_iter()
        .find(|nav| nav_rect(*nav).contains(point))
    {
        return ui.can_go(nav).then_some(Target::Nav(nav));
    }
    if let Some(segment) = segmented::segment_at(switcher_rect(width), SWITCHER_GLYPHS.len(), x, y)
    {
        return Some(Target::Switcher(segment));
    }
    if more_rect(width).contains(point) {
        return Some(Target::More);
    }
    if let Some(i) = (0..BUTTON_VARIANTS.len()).find(|&i| button_rect(0, i).contains(point)) {
        return Some(Target::Button(i));
    }
    if let Some(i) =
        (0..PUSH_BUTTONS.len()).find(|&i| PUSH_BUTTONS[i].3 && push_rect(i).contains(point))
    {
        return Some(Target::Push(i));
    }
    if let Some(i) = (0..SLIDERS.len()).find(|&i| {
        let rect = slider_rect(i);
        SLIDERS[i].enabled
            && (slider::hit_test_track(rect, x, y)
                || slider::hit_test_knob(rect, ui.sliders[i], SLIDERS[i].min, SLIDERS[i].max, x, y))
    }) {
        return Some(Target::Slider(i));
    }
    if let Some(i) =
        (0..TOGGLES.len()).find(|&i| TOGGLES[i].2 && toggle::hit_test(toggle_rect(i), x, y))
    {
        return Some(Target::Toggle(i));
    }
    if let Some(segment) = segmented::segment_at(segmented_rect(0), PERIODS.len(), x, y) {
        return Some(Target::Period(segment));
    }
    if let Some(i) =
        (0..DROPDOWNS.len()).find(|&i| dropdown_field::hit_test(dropdown_rect(i), x, y))
    {
        return Some(Target::Dropdown(i));
    }
    if field_rect().contains(point) {
        return Some(Target::Field);
    }
    if TextSelection::is_over_text(&text_runs(&AppContext::current_theme()), x, y) {
        return Some(Target::Text);
    }
    if scroll_rect().contains(point) {
        return Some(Target::Scroll);
    }
    None
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

fn panel_material(theme: &Theme) -> Color {
    if theme.is_dark() {
        Color::from_argb(0xF2, 0x1C, 0x1C, 0x1E)
    } else {
        Color::from_argb(0xF2, 0xFF, 0xFF, 0xFF)
    }
}

fn content_ground(theme: &Theme) -> Color {
    if theme.is_dark() {
        Color::from_argb(0xFF, 0x1C, 0x1C, 0x1E)
    } else {
        Color::WHITE
    }
}

fn fill(color: Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    paint
}

fn stroke(color: Color, width: f32) -> Paint {
    let mut paint = fill(color);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(width);
    paint
}

fn draw(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    // The sidebar's frost is the compositor's layer under this buffer, so the
    // buffer is cleared, not filled, and only the header and the sheet get a
    // ground of their own.
    canvas.clear(Color::TRANSPARENT);
    draw_grounds(canvas, ui, theme);
    draw_sidebar(canvas, ui, theme);
    draw_header(canvas, ui, theme);
    draw_buttons(canvas, ui, theme);
    draw_sliders(canvas, ui, theme);
    draw_toggles(canvas, ui, theme);
    draw_segmented(canvas, ui, theme);
    draw_dropdowns(canvas, ui, theme);
    draw_field(canvas, ui, theme);
    draw_selectable(canvas, ui, theme);
    draw_scroll(canvas, ui, theme);
    if let Some(palette) = &ui.palette {
        draw_palette(canvas, ui, palette, theme);
    }
}

fn draw_grounds(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    let (width, height) = ui.size;
    if !backdrop::blur_available() {
        // No frost to tint: the sidebar takes a solid shade a step off the
        // sheet, so it still reads as a sidebar.
        let mut solid = theme.clone();
        solid.with_solid_materials(theme.is_dark());
        canvas.draw_rect(
            Rect::from_ltrb(0.0, 0.0, SIDEBAR_W, height),
            &fill(solid.material_sidebar),
        );
    }
    canvas.draw_rect(
        Rect::from_ltrb(SIDEBAR_W, 0.0, width, HEADER_H),
        &fill(panel_material(theme)),
    );
    canvas.draw_rect(
        content_viewport(width, height),
        &fill(content_ground(theme)),
    );
    source_list::draw_trailing_edge(canvas, SIDEBAR_W, 0.0, height, theme);
    let hairline = stroke(theme.fill_tertiary, Theme::HAIRLINE_WIDTH);
    canvas.draw_line(
        Point::new(SIDEBAR_W, HEADER_H - 0.5),
        Point::new(width, HEADER_H - 0.5),
        &hairline,
    );
}

fn draw_sidebar(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    let pressed = match ui.pressed {
        Some(Target::Control(control)) => Some(control),
        _ => None,
    };
    window_controls()
        .with_active(ui.activated)
        .with_hovered(ui.controls_hovered)
        .with_pressed(pressed)
        .with_dark(theme.is_dark())
        .render(canvas);

    Label::new("Places")
        .with_style(styles::SUBHEADLINE)
        .with_color(if ui.activated {
            theme.text_secondary
        } else {
            theme.text_tertiary
        })
        .centered_on(PLACES_X, PLACES_CY)
        .render(canvas);

    let layout = list_layout(ui.places.len());
    source_list::draw(
        canvas,
        &layout,
        &ui.places,
        Some(ui.current_place()),
        theme,
        |canvas, _index, _slot, rect, tint| draw_folder_glyph(canvas, rect, tint),
    );
}

/// A folder, drawn so the example needs no icon theme.
fn draw_folder_glyph(canvas: &Canvas, rect: Rect, tint: Color) {
    let paint = fill(tint);
    let body = Rect::from_ltrb(
        rect.left + 1.0,
        rect.top + 5.0,
        rect.right - 1.0,
        rect.bottom - 3.0,
    );
    canvas.draw_rrect(RRect::new_rect_xy(body, 3.0, 3.0), &paint);
    let tab = Rect::from_xywh(rect.left + 1.0, rect.top + 2.0, 7.0, 4.0);
    canvas.draw_rrect(RRect::new_rect_xy(tab, 1.5, 1.5), &paint);
}

fn draw_header(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    let width = ui.size.0;
    draw_nav(canvas, ui, theme);

    Label::new(&ui.places[ui.current_place()].label)
        .with_style(styles::TITLE_1_EMPHASIZED)
        .with_color(theme.text_primary)
        .centered_on(title_x(), TITLE_CY)
        .render(canvas);
    Label::new(
        ui.status
            .as_deref()
            .unwrap_or("Every kit control on one sheet"),
    )
    .with_style(styles::SUBHEADLINE)
    .with_color(theme.text_secondary)
    .centered_on(SIDEBAR_W + CONTENT_PAD, SUBTITLE_CY)
    .render(canvas);

    let segments: Vec<Segment<'_>> = SWITCHER_GLYPHS
        .iter()
        .map(|(name, fallback)| Segment::Glyph {
            name,
            fallback: Some(*fallback),
        })
        .collect();
    segmented::draw(
        canvas,
        switcher_rect(width),
        &segments,
        Some(ui.view_mode),
        SegmentedInteraction::Normal,
        theme,
    );
    draw_more(canvas, ui, theme);
}

fn draw_nav(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    let pressed = match ui.pressed {
        Some(Target::Nav(nav)) => Some(nav),
        _ => None,
    };
    let pair = NavPair {
        can_go_back: ui.can_go(Nav::Back),
        can_go_forward: ui.can_go(Nav::Forward),
        pressed,
    };
    nav_pair::draw(canvas, nav_group_rect(), pair, theme);
}

fn draw_more(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    let lit = ui.more_open || matches!(ui.hover.or(ui.pressed), Some(Target::More));
    more_button::draw(canvas, more_rect(ui.size.0), lit, theme);
}

fn draw_caption(canvas: &Canvas, x: f32, top: f32, text: &str, theme: &Theme) {
    Label::new(text)
        .with_style(styles::FOOTNOTE_EMPHASIZED)
        .with_color(theme.text_secondary)
        .centered_on(x, top + CAPTION_H / 2.0)
        .render(canvas);
}

fn draw_row_label(canvas: &Canvas, x: f32, cy: f32, text: &str, theme: &Theme) {
    Label::new(text)
        .with_style(styles::BODY)
        .with_color(theme.text_primary)
        .centered_on(x, cy)
        .render(canvas);
}

fn draw_buttons(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    draw_caption(canvas, COLUMN_A_X, BUTTONS_TOP, "Buttons", theme);
    for (row, disabled) in [(0, false), (1, true)] {
        for (i, (label, variant)) in BUTTON_VARIANTS.iter().enumerate() {
            let state = if disabled {
                ButtonState::Disabled
            } else if ui.pressed == Some(Target::Button(i)) {
                ButtonState::Pressed
            } else if ui.hover == Some(Target::Button(i)) {
                ButtonState::Hovered
            } else {
                ButtonState::Normal
            };
            let rect = button_rect(row, i);
            Button::new(*label)
                .with_variant(*variant)
                .with_state(state)
                .with_size(rect.width(), rect.height())
                .at(rect.left, rect.top)
                .render(canvas);
        }
    }
    for (i, (label, role, pill, enabled)) in PUSH_BUTTONS.iter().enumerate() {
        let button = PushButton::new(*role)
            .pressed(ui.pressed == Some(Target::Push(i)))
            .enabled(*enabled)
            .pill(*pill);
        push_button::draw(canvas, push_rect(i), label, button, theme);
    }
}

fn draw_sliders(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    draw_caption(canvas, COLUMN_A_X, SLIDERS_TOP, "Sliders", theme);
    for (i, spec) in SLIDERS.iter().enumerate() {
        draw_row_label(
            canvas,
            COLUMN_A_X,
            row_cy(SLIDERS_TOP, i),
            spec.label,
            theme,
        );
        let value = ui.sliders[i];
        let readout = match spec.readout {
            Readout::None => None,
            Readout::Percent => Some(format!("{:.0}%", value * 100.0)),
            Readout::Whole => Some(format!("{value:.0}")),
        };
        let interaction = if !spec.enabled {
            SliderInteraction::Disabled
        } else if ui.pressed == Some(Target::Slider(i)) {
            SliderInteraction::Pressed
        } else if ui.hover == Some(Target::Slider(i)) {
            SliderInteraction::Hovered
        } else {
            SliderInteraction::Normal
        };
        slider::draw(
            canvas,
            slider_rect(i),
            value,
            spec.min,
            spec.max,
            readout.as_deref(),
            interaction,
            theme,
        );
    }
}

fn draw_toggles(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    draw_caption(canvas, COLUMN_A_X, TOGGLES_TOP, "Toggles", theme);
    for (i, (label, _, enabled)) in TOGGLES.iter().enumerate() {
        draw_row_label(canvas, COLUMN_A_X, row_cy(TOGGLES_TOP, i), label, theme);
        let interaction = if !enabled {
            ToggleInteraction::Disabled
        } else if ui.pressed == Some(Target::Toggle(i)) {
            ToggleInteraction::Pressed
        } else if ui.hover == Some(Target::Toggle(i)) {
            ToggleInteraction::Hovered
        } else {
            ToggleInteraction::Normal
        };
        toggle::draw(
            canvas,
            toggle_rect(i),
            ui.toggle_fraction(i),
            interaction,
            theme,
        );
    }
}

fn draw_segmented(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    draw_caption(
        canvas,
        COLUMN_B_X,
        SEGMENTED_TOP,
        "Segmented controls",
        theme,
    );
    let segments: Vec<Segment<'_>> = PERIODS.iter().map(|p| Segment::Text(p)).collect();
    let rows = [
        ("Period", ui.period, SegmentedInteraction::Normal),
        ("Locked", LOCKED_PERIOD, SegmentedInteraction::Locked),
    ];
    for (row, (label, selected, interaction)) in rows.into_iter().enumerate() {
        draw_row_label(canvas, COLUMN_B_X, row_cy(SEGMENTED_TOP, row), label, theme);
        segmented::draw(
            canvas,
            segmented_rect(row),
            &segments,
            Some(selected),
            interaction,
            theme,
        );
    }
}

fn draw_dropdowns(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    draw_caption(canvas, COLUMN_B_X, DROPDOWNS_TOP, "Pop-up buttons", theme);
    for (i, spec) in DROPDOWNS.iter().enumerate() {
        draw_row_label(
            canvas,
            COLUMN_B_X,
            row_cy(DROPDOWNS_TOP, i),
            spec.label,
            theme,
        );
        let interaction = if ui.dropdown_open[i] {
            DropdownInteraction::Open
        } else if ui.pressed == Some(Target::Dropdown(i)) {
            DropdownInteraction::Pressed
        } else if ui.hover == Some(Target::Dropdown(i)) {
            DropdownInteraction::Hovered
        } else {
            DropdownInteraction::Normal
        };
        dropdown_field::draw_placed(
            canvas,
            dropdown_rect(i),
            spec.options[ui.dropdowns[i]],
            interaction,
            spec.placement,
            theme,
        );
    }
}

fn draw_field(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    draw_caption(canvas, COLUMN_B_X, FIELD_TOP, "Text field", theme);
    draw_row_label(canvas, COLUMN_B_X, row_cy(FIELD_TOP, 0), "Name", theme);
    let rect = field_rect();
    canvas.save();
    canvas.translate((rect.left, rect.top));
    ui.field.render_at(canvas, rect.width(), rect.height());
    canvas.restore();
}

fn draw_selectable(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    draw_caption(canvas, COLUMN_B_X, SELECTABLE_TOP, "Selectable text", theme);
    let runs = text_runs(theme);
    ui.selection
        .draw_highlight(canvas, &runs, theme.material_selection_focused);
    for run in &runs {
        run.draw(canvas);
    }
}

fn draw_scroll(canvas: &Canvas, ui: &Ui, theme: &Theme) {
    draw_caption(canvas, COLUMN_B_X, SCROLL_TOP, "Scrolling", theme);
    let rect = scroll_rect();
    let shape = RRect::new_rect_xy(rect, SCROLL_RADIUS, SCROLL_RADIUS);
    canvas.save();
    canvas.clip_rrect(shape, None, true);
    ui.scroll.render(canvas, theme, |canvas, band| {
        let first = (band.top.max(0.0) / SCROLL_ROW_H).floor() as usize;
        let last = ((band.bottom.max(0.0) / SCROLL_ROW_H).ceil() as usize).min(SCROLL_ROWS);
        for i in first..last {
            let row = Rect::from_xywh(0.0, i as f32 * SCROLL_ROW_H, rect.width(), SCROLL_ROW_H);
            if i % 2 == 1 {
                canvas.draw_rect(row, &fill(theme.fill_quaternary));
            }
            Label::new(format!("Row {}", i + 1))
                .with_style(styles::BODY)
                .with_color(theme.text_primary)
                .centered_on(SCROLL_TEXT_INSET, row.center_y())
                .render(canvas);
        }
    });
    canvas.restore();
    canvas.draw_rrect(
        RRect::new_rect_xy(
            rect.with_inset((0.5, 0.5)),
            SCROLL_RADIUS - 0.5,
            SCROLL_RADIUS - 0.5,
        ),
        &stroke(theme.fill_tertiary, Theme::HAIRLINE_WIDTH),
    );
}

fn draw_palette(canvas: &Canvas, ui: &Ui, palette: &Palette, theme: &Theme) {
    let card = palette_card_rect(ui.size.0, palette_rows(palette));
    let radius = corners::radius(PALETTE_CARD_RADIUS);

    floating_card::draw(canvas, card, radius, Frost::Canvas, theme);

    let field = palette_field_rect(card);
    canvas.save();
    canvas.translate((field.left, field.top));
    palette
        .field
        .render_at(canvas, field.width(), field.height());
    canvas.restore();

    canvas.draw_line(
        Point::new(card.left, card.top + PALETTE_FIELD_H - 0.5),
        Point::new(card.right, card.top + PALETTE_FIELD_H - 0.5),
        &stroke(theme.fill_tertiary, Theme::HAIRLINE_WIDTH),
    );

    if palette.matches.is_empty() {
        let row = palette_row_rect(card, 0);
        Label::new("No commands match")
            .with_style(styles::BODY)
            .with_color(theme.text_secondary)
            .centered_on(row.left + PALETTE_TEXT_INSET, row.center_y())
            .render(canvas);
        return;
    }
    for (row, &index) in palette.matches.iter().enumerate() {
        let rect = palette_row_rect(card, row);
        let lit = row == palette.highlighted;
        if lit {
            canvas.draw_rrect(
                RRect::new_rect_xy(rect, PALETTE_ROW_RADIUS, PALETTE_ROW_RADIUS),
                &fill(theme.accent),
            );
        }
        let command = &ui.commands[index];
        let (title_color, detail_color) = if lit {
            (Color::WHITE, PALETTE_DIM_ON_ACCENT)
        } else {
            (theme.text_primary, theme.text_tertiary)
        };
        Label::new(&command.title)
            .with_style(styles::BODY)
            .with_color(title_color)
            .centered_on(rect.left + PALETTE_TEXT_INSET, rect.center_y())
            .render(canvas);
        let detail_w = styles::FOOTNOTE.font().measure_str(command.detail, None).0;
        Label::new(command.detail)
            .with_style(styles::FOOTNOTE)
            .with_color(detail_color)
            .centered_on(
                rect.right - PALETTE_TEXT_INSET - detail_w,
                rect.center_y() + 1.0,
            )
            .render(canvas);
    }
}

/// Three rows: the list view's glyph.
fn draw_list_glyph(canvas: &Canvas, c: Point, color: Color) {
    let paint = fill(color);
    for r in 0..3 {
        let y = c.y - 4.0 + r as f32 * 4.0;
        canvas.draw_rrect(
            RRect::new_rect_xy(Rect::from_xywh(c.x - 7.0, y - 1.0, 14.0, 2.0), 1.0, 1.0),
            &paint,
        );
    }
}

/// A 2x2 block of squares: the icon grid's glyph.
fn draw_grid_glyph(canvas: &Canvas, c: Point, color: Color) {
    let paint = fill(color);
    for r in 0..2 {
        for col in 0..2 {
            let tile = Rect::from_xywh(
                c.x - 6.0 + col as f32 * 7.0,
                c.y - 6.0 + r as f32 * 7.0,
                5.0,
                5.0,
            );
            canvas.draw_rrect(RRect::new_rect_xy(tile, 1.2, 1.2), &paint);
        }
    }
}

/// Three vertical bars: the columns view's glyph.
fn draw_columns_glyph(canvas: &Canvas, c: Point, color: Color) {
    let paint = fill(color);
    for col in 0..3 {
        let x = c.x - 7.5 + col as f32 * 5.5;
        canvas.draw_rrect(
            RRect::new_rect_xy(Rect::from_xywh(x, c.y - 5.0, 4.0, 10.0), 1.0, 1.0),
            &paint,
        );
    }
}

// ---------------------------------------------------------------------------
// Pointer
// ---------------------------------------------------------------------------

impl Ui {
    fn pointer(&mut self, window: &Window, event: &PointerEvent) -> After {
        let (x, y) = (event.position.0 as f32, event.position.1 as f32);
        match event.kind {
            PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => {
                self.motion(x, y);
                After::Nothing
            }
            PointerEventKind::Leave { .. } => {
                self.hover = None;
                self.controls_hovered = false;
                self.scroll.on_pointer_leave();
                After::Nothing
            }
            PointerEventKind::Press { button, serial, .. } if button == BTN_LEFT => {
                self.press(window, x, y, serial)
            }
            PointerEventKind::Press { button, serial, .. } if button == BTN_RIGHT => {
                let (width, height) = self.size;
                if self.palette.is_none()
                    && content_viewport(width, height).contains(Point::new(x, y))
                {
                    After::OpenContext(x, y, serial)
                } else {
                    After::Nothing
                }
            }
            PointerEventKind::Release { button, .. } if button == BTN_LEFT => self.release(x, y),
            PointerEventKind::Axis { vertical, .. } => {
                if scroll_rect().contains(Point::new(x, y)) {
                    let delta = vertical.absolute as f32;
                    if vertical.discrete != 0 {
                        self.scroll.on_wheel_discrete(delta);
                    } else if delta != 0.0 {
                        self.scroll.on_wheel(delta);
                    }
                    if vertical.stop {
                        self.scroll.on_wheel_end();
                    }
                }
                After::Nothing
            }
            _ => After::Nothing,
        }
    }

    fn motion(&mut self, x: f32, y: f32) {
        if let Some(palette) = self.palette.as_mut() {
            let card = palette_card_rect(self.size.0, palette_rows(palette));
            if let Some(row) = palette_row_at(palette, card, x, y) {
                palette.highlighted = row;
            }
            if palette.field.state.focused() && self.pressed == Some(Target::Field) {
                palette
                    .field
                    .on_pointer_drag(x - palette_field_rect(card).left);
            }
            return;
        }
        match self.pressed {
            Some(Target::Slider(i)) => {
                let spec = &SLIDERS[i];
                if let SliderResponse::Changed(value) = self.slider_drag.on_pointer_drag(
                    slider_rect(i),
                    spec.min,
                    spec.max,
                    spec.step,
                    self.sliders[i],
                    x,
                ) {
                    self.sliders[i] = value;
                }
            }
            Some(Target::Field) => self.field.on_pointer_drag(x - field_rect().left),
            Some(Target::Text) => {
                self.selection
                    .drag(&text_runs(&AppContext::current_theme()), x, y);
            }
            Some(Target::Scroll) => {
                self.scroll.on_pointer_drag(x, y);
            }
            _ => {}
        }
        let hover = target_at(self, x, y);
        if hover == Some(Target::Scroll) && self.hover != hover {
            self.scroll.flash_scrollbar();
        }
        self.hover = hover;
        self.scroll.on_pointer_move(x, y);
        self.controls_hovered = window_controls()
            .bounds()
            .with_outset((CONTROLS_HOVER_SLACK, CONTROLS_HOVER_SLACK))
            .contains(Point::new(x, y));
    }

    fn press(&mut self, window: &Window, x: f32, y: f32, serial: u32) -> After {
        let clicks = self.clicks.press(x, y, Instant::now());
        if self.palette.is_some() {
            self.press_palette(x, y, clicks);
            return After::Nothing;
        }
        let (width, height) = self.size;
        if let Some(edge) = resize::edge_at(Rect::from_wh(width, height), x, y) {
            if let Some(seat) = AppContext::seat_state().seats().next() {
                window.start_resize(&seat, serial, edge);
            }
            return After::Nothing;
        }

        let target = target_at(self, x, y);
        self.pressed = target;
        if target != Some(Target::Field) && self.field.state.focused() {
            self.field.state.set_focused(false);
        }
        if target != Some(Target::Text) {
            self.selection.clear();
        }
        match target {
            Some(Target::Place(index)) => self.visit(index),
            Some(Target::Switcher(index)) => self.view_mode = index,
            Some(Target::Period(index)) => self.period = index,
            Some(Target::More) => return After::OpenMore(serial),
            Some(Target::Dropdown(index)) => return After::OpenDropdown(index, serial),
            Some(Target::Slider(i)) => {
                let spec = &SLIDERS[i];
                if let SliderResponse::Changed(value) = self.slider_drag.on_pointer_down(
                    slider_rect(i),
                    spec.min,
                    spec.max,
                    spec.step,
                    self.sliders[i],
                    x,
                    y,
                ) {
                    self.sliders[i] = value;
                }
            }
            Some(Target::Field) => {
                self.field.state.set_focused(true);
                self.field
                    .on_pointer_down(x - field_rect().left, clicks, self.mods.shift);
            }
            Some(Target::Text) => {
                self.selection.press(
                    &text_runs(&AppContext::current_theme()),
                    x,
                    y,
                    Instant::now(),
                );
            }
            Some(Target::Scroll) => {
                self.scroll.on_pointer_down(x, y);
            }
            Some(_) => {}
            None => {
                // Bare chrome moves the window; a double-click there zooms it.
                if y < HEADER_H || (x < SIDEBAR_W && y < LIST_TOP) {
                    if let Some(seat) = AppContext::seat_state().seats().next() {
                        window.titlebar_press(&seat, serial, x, y);
                    }
                }
            }
        }
        After::Nothing
    }

    fn press_palette(&mut self, x: f32, y: f32, clicks: u32) {
        let Some(palette) = self.palette.as_mut() else {
            return;
        };
        let card = palette_card_rect(self.size.0, palette_rows(palette));
        if !card.contains(Point::new(x, y)) {
            // A click outside puts the palette away and does nothing else.
            self.palette = None;
            return;
        }
        if let Some(row) = palette_row_at(palette, card, x, y) {
            self.run_palette_row(row);
            return;
        }
        let field = palette_field_rect(card);
        if field.contains(Point::new(x, y)) {
            self.pressed = Some(Target::Field);
            palette
                .field
                .on_pointer_down(x - field.left, clicks, self.mods.shift);
        }
    }

    fn release(&mut self, x: f32, y: f32) -> After {
        let pressed = self.pressed.take();
        self.slider_drag.on_pointer_up();
        self.field.on_pointer_up();
        if let Some(palette) = self.palette.as_mut() {
            palette.field.on_pointer_up();
        }
        self.selection.release();
        self.scroll.on_pointer_up();
        if pressed.is_none() || pressed != target_at(self, x, y) {
            return After::Nothing;
        }
        match pressed {
            Some(Target::Control(control)) => return After::Control(control),
            Some(Target::Nav(nav)) => self.go(nav),
            Some(Target::Toggle(i)) => self.flip(i),
            Some(Target::Button(i)) => {
                self.status = Some(format!("Clicked {}", BUTTON_VARIANTS[i].0));
            }
            Some(Target::Push(i)) => {
                self.status = Some(format!("Clicked {}", PUSH_BUTTONS[i].0));
            }
            _ => {}
        }
        After::Nothing
    }
}

// ---------------------------------------------------------------------------
// Keyboard
// ---------------------------------------------------------------------------

/// Feed a key to `field`, answering paste and copy from the clipboard, which
/// the field itself has no access to.
fn field_key(
    field: &mut TextInput,
    event: &KeyEvent,
    mods: Modifiers,
    serial: u32,
) -> TextInputResponse {
    let key_mods = KeyMods::from(mods);
    if cmd_held(mods) && matches!(event.keysym, Keysym::v | Keysym::V) {
        return match clipboard::text() {
            Some(text) => field.on_key(TextInputKey::Paste(text), key_mods),
            None => TextInputResponse::Ignored,
        };
    }
    let Some((key, key_mods)) = key_for(event.keysym, event.utf8.as_deref(), key_mods) else {
        return TextInputResponse::Ignored;
    };
    let response = field.on_key(key, key_mods);
    if let TextInputResponse::Clipboard(text) = &response {
        clipboard::set_text(text, serial);
    }
    response
}

impl Ui {
    fn key(&mut self, event: &KeyEvent, serial: u32) {
        if cmd_held(self.mods) && matches!(event.keysym, Keysym::p | Keysym::P) {
            if self.palette.take().is_none() {
                self.open_palette();
            }
            return;
        }
        if self.palette.is_some() {
            self.palette_key(event, serial);
            return;
        }
        if self.field.state.focused() {
            let response = field_key(&mut self.field, event, self.mods, serial);
            if matches!(
                response,
                TextInputResponse::Commit | TextInputResponse::Cancel
            ) {
                self.field.state.set_focused(false);
            }
            return;
        }
        if cmd_held(self.mods) && matches!(event.keysym, Keysym::c | Keysym::C) {
            if let Some(text) = self
                .selection
                .selected_text(&text_runs(&AppContext::current_theme()))
            {
                clipboard::set_text(&text, serial);
                self.status = Some("Copied the selection".into());
            }
        } else if event.keysym == Keysym::Escape {
            self.selection.clear();
        }
    }

    fn palette_key(&mut self, event: &KeyEvent, serial: u32) {
        let Some(palette) = self.palette.as_mut() else {
            return;
        };
        match event.keysym {
            Keysym::Escape => self.palette = None,
            Keysym::Up => palette.highlighted = palette.highlighted.saturating_sub(1),
            Keysym::Down => {
                if palette.highlighted + 1 < palette.matches.len() {
                    palette.highlighted += 1;
                }
            }
            Keysym::Return | Keysym::KP_Enter => {
                let row = palette.highlighted;
                self.run_palette_row(row);
            }
            _ => {
                let response = field_key(&mut palette.field, event, self.mods, serial);
                if matches!(response, TextInputResponse::Changed) {
                    refilter(palette, &self.items);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Menus
// ---------------------------------------------------------------------------

/// The pop-up menus. They live on this thread only, so they stay out of the
/// shared state; each is built once, when the app is ready.
struct Menus {
    context: ContextMenu,
    more: ContextMenu,
    dropdowns: [DropdownMenu; DROPDOWNS.len()],
}

fn context_items(ui: &Ui) -> Vec<MenuItem> {
    let clear = MenuItem::action("Clear Text Field").with_action_id(Command::ClearText.id());
    let places = PLACES
        .iter()
        .enumerate()
        .map(|(index, place)| {
            MenuItem::action(*place)
                .with_checked(index == ui.current_place())
                .with_action_id(Command::GoTo(index).id())
        })
        .collect();
    vec![
        MenuItem::action("Reset Sliders").with_action_id(Command::ResetSliders.id()),
        if ui.field.value().is_empty() {
            clear.disabled()
        } else {
            clear
        },
        MenuItem::action("Scroll List to Top").with_action_id(Command::ScrollToTop.id()),
        MenuItem::separator(),
        MenuItem::action("Wi-Fi")
            .with_checked(ui.toggles[WIFI])
            .with_action_id(Command::ToggleWifi.id()),
        MenuItem::action("Bluetooth")
            .with_checked(ui.toggles[BLUETOOTH])
            .with_action_id(Command::ToggleBluetooth.id()),
        MenuItem::separator(),
        MenuItem::submenu("Go To", places),
        MenuItem::separator(),
        MenuItem::action("Command Palette")
            .with_shortcut("Ctrl+P")
            .with_action_id(Command::OpenPalette.id()),
    ]
}

fn more_items(ui: &Ui) -> Vec<MenuItem> {
    let nav = |label: &str, nav: Nav, command: Command| {
        let item = MenuItem::action(label).with_action_id(command.id());
        if ui.can_go(nav) {
            item
        } else {
            item.disabled()
        }
    };
    vec![
        MenuItem::header("Kitchen Sink"),
        MenuItem::action("Command Palette")
            .with_shortcut("Ctrl+P")
            .with_action_id(Command::OpenPalette.id()),
        MenuItem::separator(),
        nav("Go Back", Nav::Back, Command::Back),
        nav("Go Forward", Nav::Forward, Command::Forward),
        MenuItem::separator(),
        MenuItem::action("Quit").with_action_id(Command::Quit.id()),
    ]
}

/// Show `menu` with `items`, hanging from `anchor` at its `edge`.
fn show_menu(
    window: &Window,
    menu: &ContextMenu,
    items: Vec<MenuItem>,
    anchor: (Rect, xdg_positioner::Anchor),
    serial: u32,
) {
    let Some(parent) = window
        .surface()
        .map(|s| s.xdg_window().xdg_surface().clone())
    else {
        return;
    };
    let Ok(positioner) = XdgPositioner::new(AppContext::xdg_shell_state()) else {
        return;
    };
    menu.state().borrow_mut().set_items(items);
    menu.clone()
        .with_style(ContextMenuStyle::default().with_theme(AppContext::current_theme()));
    let (rect, edge) = anchor;
    let (menu_w, menu_h) = menu.get_size_at_depth(0);
    positioner.set_size(menu_w as i32, menu_h as i32);
    positioner.set_anchor_rect(
        rect.left as i32,
        rect.top as i32,
        rect.width().max(1.0) as i32,
        rect.height().max(1.0) as i32,
    );
    positioner.set_anchor(edge);
    positioner.set_gravity(xdg_positioner::Gravity::BottomRight);
    positioner.set_constraint_adjustment(
        xdg_positioner::ConstraintAdjustment::SlideX
            | xdg_positioner::ConstraintAdjustment::SlideY
            | xdg_positioner::ConstraintAdjustment::FlipX
            | xdg_positioner::ConstraintAdjustment::FlipY,
    );
    menu.show(&parent, &positioner, serial);
}

fn open_dropdown(
    window: &Window,
    menus: &Menus,
    state: &Arc<Mutex<Ui>>,
    index: usize,
    serial: u32,
) {
    let Some(parent) = window
        .surface()
        .map(|s| s.xdg_window().xdg_surface().clone())
    else {
        return;
    };
    let options: Vec<String> = DROPDOWNS[index]
        .options
        .iter()
        .map(|o| (*o).to_owned())
        .collect();
    let selected = state.lock().unwrap().dropdowns[index];
    let on_select = {
        let state = Arc::clone(state);
        let window = window.clone();
        move |choice: usize| {
            let mut ui = state.lock().unwrap();
            ui.dropdowns[index] = choice;
            ui.dropdown_open[index] = false;
            window.request_frame();
        }
    };
    let on_dismiss = {
        let state = Arc::clone(state);
        let window = window.clone();
        move || {
            state.lock().unwrap().dropdown_open[index] = false;
            window.request_frame();
        }
    };
    let opened = menus.dropdowns[index].open(
        &parent,
        dropdown_rect(index),
        serial,
        &options,
        Some(selected),
        on_select,
        on_dismiss,
    );
    state.lock().unwrap().dropdown_open[index] = opened;
}

fn after(after: After, window: &Window, menus: &Menus, state: &Arc<Mutex<Ui>>) {
    match after {
        After::Nothing => {}
        After::Control(WindowControl::Close) => std::process::exit(0),
        After::Control(WindowControl::Minimize) => window.minimize(),
        After::Control(WindowControl::Zoom) => window.toggle_maximized(),
        After::OpenMore(serial) => {
            let (items, rect) = {
                let mut ui = state.lock().unwrap();
                ui.more_open = true;
                (more_items(&ui), more_rect(ui.size.0))
            };
            show_menu(
                window,
                &menus.more,
                items,
                (rect, xdg_positioner::Anchor::BottomLeft),
                serial,
            );
        }
        After::OpenDropdown(index, serial) => open_dropdown(window, menus, state, index, serial),
        After::OpenContext(x, y, serial) => {
            let items = context_items(&state.lock().unwrap());
            show_menu(
                window,
                &menus.context,
                items,
                (
                    Rect::from_xywh(x, y, 1.0, 1.0),
                    xdg_positioner::Anchor::TopLeft,
                ),
                serial,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

struct KitchenSink {
    window: Option<Window>,
    state: Arc<Mutex<Ui>>,
    menus: Option<Rc<Menus>>,
}

impl KitchenSink {
    fn redraw(&self) {
        if let Some(window) = &self.window {
            window.request_frame();
        }
    }

    /// A menu callback: run the command its item carries, then repaint.
    fn on_menu_item(window: &Window, state: &Arc<Mutex<Ui>>) -> impl Fn(&str) + Clone + 'static {
        let state = Arc::clone(state);
        let window = window.clone();
        move |id: &str| {
            if let Some(command) = Command::from_id(id) {
                let mut ui = state.lock().unwrap();
                ui.more_open = false;
                ui.run(command);
            }
            window.request_frame();
        }
    }

    fn build_menus(window: &Window, state: &Arc<Mutex<Ui>>) -> Menus {
        let style = || ContextMenuStyle::default().with_theme(AppContext::current_theme());
        let more_closed = {
            let state = Arc::clone(state);
            let window = window.clone();
            move || {
                state.lock().unwrap().more_open = false;
                window.request_frame();
            }
        };
        Menus {
            context: ContextMenu::new(Vec::new())
                .with_style(style())
                .on_item_click(Self::on_menu_item(window, state)),
            more: ContextMenu::new(Vec::new())
                .with_style(style())
                .on_item_click(Self::on_menu_item(window, state))
                .on_close(more_closed),
            dropdowns: DROPDOWNS
                .each_ref()
                .map(|spec| DropdownMenu::new().with_placement(spec.placement)),
        }
    }

    fn install_pointer(window: &Window, state: &Arc<Mutex<Ui>>, menus: &Rc<Menus>) {
        let state = Arc::clone(state);
        let menus = Rc::clone(menus);
        let window_for_events = window.clone();
        window.on_pointer_event(move |events| {
            for event in events {
                let next = state.lock().unwrap().pointer(&window_for_events, event);
                after(next, &window_for_events, &menus, &state);
            }
            window_for_events.request_frame();
        });
    }
}

/// Put the sidebar's material on the compositor's layer for the window's
/// surface: the frost and its tint are the compositor's, and the layer keeps
/// the color it was last given, so this runs again on every theme change.
fn apply_material(window: &Window) {
    window.set_material(AppContext::current_theme().material_sidebar);
}

impl App for KitchenSink {
    fn on_app_ready(&mut self, _ctx: &AppContext) -> Result<(), Box<dyn std::error::Error>> {
        let mut window = Window::new("Kitchen Sink", WINDOW_W as i32, WINDOW_H as i32)?;
        window.set_min_size(MIN_W as u32, MIN_H as u32);
        // An opaque backing color would cover the frost before the first draw.
        window.set_background(Color::TRANSPARENT);
        window.set_frame_corner_radius(CORNER);
        apply_material(&window);
        window.set_background_blur(backdrop::blur_available());

        let state = Arc::clone(&self.state);
        window.on_draw(move |canvas| {
            let ui = state.lock().unwrap();
            draw(canvas, &ui, &AppContext::current_theme());
        });

        let menus = Rc::new(Self::build_menus(&window, &self.state));
        Self::install_pointer(&window, &self.state, &menus);
        AppContext::register_window(window.clone());
        self.menus = Some(menus);
        self.window = Some(window);
        Ok(())
    }

    fn on_configure(&mut self, _ctx: &AppContext, configure: WindowConfigure, _serial: u32) {
        {
            let mut ui = self.state.lock().unwrap();
            if let (Some(w), Some(h)) = (configure.new_size.0, configure.new_size.1) {
                ui.size = (w.get() as f32, h.get() as f32);
            }
            ui.activated = configure.is_activated();
            let card = palette_card_rect(ui.size.0, 0);
            let field = palette_field_rect(card);
            if let Some(palette) = ui.palette.as_mut() {
                palette.field.set_size(field.width(), field.height());
            }
        }
        self.redraw();
    }

    fn on_modifiers(&mut self, _ctx: &AppContext, modifiers: Modifiers) {
        self.state.lock().unwrap().mods = modifiers;
    }

    fn on_key_event(
        &mut self,
        _ctx: &AppContext,
        event: &KeyEvent,
        key_state: KeyState,
        serial: u32,
    ) {
        // An open pop-up button's menu has the keyboard while it is up.
        if let Some(menus) = &self.menus {
            if let Some(index) = menus.dropdowns.iter().position(DropdownMenu::is_open) {
                menus.dropdowns[index].handle_key_event(event, key_state);
                if !menus.dropdowns[index].is_open() {
                    self.state.lock().unwrap().dropdown_open[index] = false;
                }
                self.redraw();
                return;
            }
        }
        if key_state != KeyState::Pressed {
            return;
        }
        self.state.lock().unwrap().key(event, serial);
        self.redraw();
    }

    fn on_keyboard_leave(&mut self, _ctx: &AppContext, _surface: &wl_surface::WlSurface) {
        self.state.lock().unwrap().mods = Modifiers::default();
    }

    fn on_theme_changed(&mut self, _ctx: &AppContext) {
        self.state
            .lock()
            .unwrap()
            .restyle(&AppContext::current_theme());
        if let Some(window) = &self.window {
            apply_material(window);
        }
        self.redraw();
    }

    fn on_update(&mut self, _ctx: &AppContext) {
        if self.state.lock().unwrap().tick() {
            self.redraw();
        }
    }

    fn idle_timeout(&self) -> Option<Duration> {
        let ui = self.state.lock().unwrap();
        if ui.is_animating() {
            Some(ANIMATION_TICK)
        } else if ui.wants_caret_tick() {
            Some(CARET_TICK)
        } else {
            None
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tokio::runtime::Runtime::new()?.block_on(async {
        AppRunner::new(KitchenSink {
            window: None,
            state: Arc::new(Mutex::new(Ui::new())),
            menus: None,
        })
        .run()
    })
}
