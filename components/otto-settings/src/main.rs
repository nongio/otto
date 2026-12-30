//! Settings app for Otto — see `specs/settings-app.md`.
//!
//! Values come from `org.otto.Settings` through `settings_client.rs`, and a
//! control that carries a setting's identifier applies its change there. The
//! layout of every pane lives in `model.rs`, which also holds the rows no
//! setting serves — the Displays pane is mostly those, on purpose. With no
//! compositor answering, the panes draw placeholders and changes are not
//! saved, which is enough to judge the layout in place.
//!
//! ```sh
//! cargo run -p otto-settings                       # open the window
//! cargo run -p otto-settings -- --pane dock        # open on a pane
//! cargo run -p otto-settings -- --setting dock.size  # open on a setting
//! cargo run -p otto-settings -- --png out.png      # offscreen render instead
//! cargo run -p otto-settings -- --png out.png Dock --search size  # with a search
//! ```

mod discovery;
mod glyphs;
mod model;
mod panes;
mod preview;
mod pulse;
mod settings_client;
mod sheet;
mod shortcut_actions;
mod sidebar_search;
mod stepped;
mod system_wide;
mod theme_preview;
mod view;
mod wallpaper_preview;
mod widgets;
mod xkb_registry;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use otto_kit::accessibility::{node_id as a11y_node, A11yTree, Action, ActionRequest, Role};
use otto_kit::clipboard;
use otto_kit::components::color_picker::{ColorPickerPopup, Swatch};
use otto_kit::components::dropdown::DropdownMenu;
use otto_kit::components::grouped_table;
use otto_kit::components::item_list::rows::RowIcons;
use otto_kit::components::scroll::{Axis, ScrollContent, ScrollPane};
use otto_kit::components::selection_list::SelectionListHit;
use otto_kit::components::text_input::{self, KeyMods, TextInput, TextInputKey, TextInputResponse};
use otto_kit::components::titlebar::{WindowControl, WindowControlsState};
use otto_kit::components::window::resize;
use otto_kit::prelude::*;
use otto_kit::protocols::otto_surface_style_v1;
use otto_kit::skia::Contains;
use otto_kit::CursorShape;
use panes::keyboard::{ShortcutButton, ShortcutHit};
use panes::{agents, displays, keyboard};
use sheet::SheetHit;
use smithay_client_toolkit::reexports::client::protocol::{wl_keyboard, wl_surface};
use smithay_client_toolkit::reexports::client::Proxy;
use smithay_client_toolkit::seat::keyboard::KeyEvent;
use smithay_client_toolkit::seat::pointer::{AxisScroll, PointerEventKind};
use smithay_client_toolkit::shell::xdg::XdgSurface;
use view::{Settings, WINDOW_H, WINDOW_W};

struct SettingsApp {
    window: Option<Window>,
    /// The Change Password sheet's surface while the sheet is up, and the
    /// window size it was last drawn at. See [`sheet`].
    sheet: Option<(otto_kit::surfaces::SubsurfaceSurface, (f32, f32))>,
    /// The shortcuts table's lines while its sheet is up: a scroll pane of
    /// their own over the sheet, scrolling as the pane does. Shared with the
    /// pointer handlers, which feed it the wheel and the pointer.
    sheet_rows: Rc<RefCell<Option<ScrollPane>>>,
    /// The lines still have a scroll in hand, so the loop keeps turning.
    sheet_rows_busy: bool,
    /// Moves with each caret blink and keystroke in one of the lines'
    /// fields, which the lines' text alone does not show.
    sheet_rows_tick: u64,
    /// The title band's shadow over the pane, and the width it was drawn at.
    /// See [`SettingsApp::sync_title_shade`].
    title_shade: Option<(otto_kit::surfaces::SubsurfaceSurface, f32)>,
    /// Shared with the draw and pointer callbacks, which outlive this struct's
    /// borrow of itself.
    selected: Arc<Mutex<usize>>,
    /// The pane's scroll position and the surfaces it is drawn into, so the
    /// compositor does the scrolling. Lives here rather than inside `Settings`
    /// because `Settings` is rebuilt fresh every frame, while the scroll
    /// offset — like `selected` — has to survive across frames. `None` until
    /// the window exists to parent it to.
    pane: Rc<RefCell<Option<ScrollPane>>>,
    /// Set when something other than the scroll changed what the pane should
    /// look like, so the next update repaints its band. See
    /// [`SettingsApp::sync_pane`].
    pane_dirty: Arc<Mutex<bool>>,
    /// Moves each time the pane's content changes, which is what tells the
    /// pane to repaint its band rather than only move it.
    pane_revision: u64,
    /// The pane still has a scroll in hand — a step on its way to the screen,
    /// or motion left to run — so the update loop has to keep turning.
    pane_busy: bool,
    /// Identifier of the slider currently being dragged, if any.
    dragging: Arc<Mutex<Option<String>>>,
    /// What the keyboard was on last pass, so a focus that *moved* can be
    /// scrolled to without fighting the user's own scrolling afterwards.
    last_focus: Option<FocusId>,
    /// Switches whose knob is mid-flip, keyed by setting id. A switch is in
    /// here only while it is moving: the value itself changed on the press,
    /// this is the travel between the two ends. See [`toggle::Flip`].
    toggle_flips: Arc<Mutex<HashMap<&'static str, toggle::Flip>>>,
    /// One menu per pop-up button, built once at startup and reused.
    ///
    /// `ContextMenu::new` registers a pointer callback that can never be
    /// unregistered, and building one inside a pointer handler deadlocks on
    /// `AppContext`'s callback list — so these are constructed eagerly, before
    /// any event can arrive. See `otto_kit::components::dropdown::menu`.
    dropdowns: Rc<HashMap<&'static str, DropdownMenu>>,
    /// Identifier of the dropdown whose menu is up, so its field draws open.
    open_dropdown: Arc<Mutex<Option<&'static str>>>,
    /// One picker per colour well, built once at startup for the same reason
    /// the dropdown menus are.
    pickers: Rc<HashMap<&'static str, ColorPickerPopup>>,
    /// Identifier of the well whose picker is up.
    open_picker: Arc<Mutex<Option<&'static str>>>,
    /// The surface's current size, from the last configure.
    ///
    /// The draw closure has to be `Send`, and `Window` is not, so the size
    /// travels through here rather than being read off the window inside it.
    size: Arc<Mutex<(f32, f32)>>,
    /// Hover and press state of the traffic lights, shared between the window's
    /// pointer handler and its draw closure.
    controls: Arc<Mutex<WindowControlsState>>,
    /// The text row that currently has the keyboard, if any. `None` means no
    /// field is being edited and key presses are nobody's.
    editing: Arc<Mutex<Option<Editing>>>,
    /// The button being held down, if any. A button acts on release, so the
    /// press has to be remembered in between — and drawn, which is the whole
    /// point of remembering it.
    pressed: Arc<Mutex<Option<view::Pressed>>>,
    /// The file row whose preview the pointer is over, if any. The preview
    /// only shows its remove button while it is hovered, so the pane has to
    /// know where the pointer is even when nothing is being pressed.
    hovered_preview: Arc<Mutex<Option<&'static str>>>,
    /// Modifier state, kept from `on_modifiers` so a key press can be read
    /// with the modifiers that were down when it arrived.
    modifiers: Arc<Mutex<KeyMods>>,
    /// Whether the compositor is frosting the surface *right now*.
    ///
    /// Not the same as having asked for a frost: the window drops the blur
    /// while it is unfocused, and the chrome has to follow — the materials are
    /// translucent, and with nothing frosted behind them they would leave the
    /// desktop showing sharp through the sidebar. Shared with the draw
    /// closure, which is why it is an atomic rather than a plain flag.
    frosted: Arc<std::sync::atomic::AtomicBool>,
    /// Whether this is the focused window.
    ///
    /// Activation arrives on a configure, and everything the chrome draws in
    /// the accent — the selected sidebar row, the switches, the traffic
    /// lights — steps back with it. Kept apart from `frosted` because a
    /// window with no blur at all still has to draw its background state.
    /// Shared with the draw closure, hence the atomic.
    active: Arc<std::sync::atomic::AtomicBool>,
    /// The sidebar's search field and the matches it has found. Shared with
    /// the pointer handlers and the window's draw closure. See
    /// [`sidebar_search`].
    search: Arc<Mutex<sidebar_search::Search>>,
    /// The search's revision the window last drew its field at, so a change
    /// to the field repaints the window and nothing else does.
    search_drawn: u64,
    /// The surface the list of matches is drawn on while it is down, and what
    /// it was last drawn for: the window's size, the search's revision, and
    /// the scheme and activation the colours came from.
    search_panel: Option<(otto_kit::surfaces::SubsurfaceSurface, PanelDrawn)>,
    /// Icons the list's rows decode. The settings list draws its panes'
    /// glyphs instead, so this stays empty, but the row painter asks for it.
    search_icons: RowIcons,
    /// The row a search just went to, and when: it is lit in the accent and
    /// fades out. See [`flash_strength`].
    flash: Option<(&'static str, std::time::Instant)>,
}

/// What the list of matches was last drawn for: the window's size, the
/// search's revision, and whether the scheme was dark and the window active.
type PanelDrawn = ((f32, f32), u64, bool, bool);

/// A text field with the keyboard: what it edits, and the live editor.
///
/// The value being typed lives here, not in the model — the model holds the
/// last *committed* value, which is what a cancelled edit falls back to.
struct Editing {
    target: EditTarget,
    input: TextInput,
}

/// What a field being typed into writes back to when it is committed.
///
/// One editor serves both because everything else about them is identical —
/// the caret, the blink, the key translation, the commit-on-click-elsewhere.
/// Only the destination differs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum EditTarget {
    /// A row bound to `org.otto.Settings`, written back through `apply`.
    Setting(&'static str),
    /// The shortcuts table's search field, whose text filters the table
    /// as it is typed.
    ShortcutSearch,
    /// A row the compositor does not serve, keyed by its label: the Displays
    /// pane's position fields, which write back to `panes::displays`'s own
    /// store. Labels are unique within a pane, which is as far as an editing
    /// session ever reaches.
    Unbound(&'static str),
}

impl EditTarget {
    /// Which target a settings row edits: its identifier where it has one, and
    /// its label where it does not.
    fn for_row(id: Option<&'static str>, label: &'static str) -> Self {
        match id {
            Some(id) => Self::Setting(id),
            None => Self::Unbound(label),
        }
    }
}

/// The modifiers a recorded combination is written with.
fn held_modifiers(modifiers: Modifiers) -> otto_kit::key_combo::Modifiers {
    otto_kit::key_combo::Modifiers {
        ctrl: modifiers.ctrl,
        alt: modifiers.alt,
        shift: modifiers.shift,
        logo: modifiers.logo,
    }
}

/// Every setting in the app that a colour well edits.
fn color_ids() -> Vec<&'static str> {
    let mut ids = Vec::new();
    for pane in model::panes() {
        for group in pane.groups {
            for row in group.rows {
                if let (Some(id), model::Control::Color(_)) = (row.id, &row.control) {
                    ids.push(id);
                }
            }
        }
    }
    ids
}

/// The presets a colour well offers.
///
/// A setting the compositor lists choices for — `accent_color` names its
/// palette — offers those as its swatches, so the named colours that follow
/// the light and dark schemes are one click away. Everything else gets a
/// general palette.
fn swatches_for(id: &str) -> Vec<Swatch> {
    if let Some(desc) = settings_client::describe(id) {
        if !desc.choices.is_empty() {
            return desc
                .choices
                .iter()
                .filter_map(|name| named_color(name).map(|c| Swatch::new(name.clone(), c)))
                .collect();
        }
    }

    // The same named colours, from otto-kit's palette: a second list here
    // would drift from the accents everything else draws.
    otto_kit::theme::ACCENT_NAMES
        .iter()
        .filter_map(|name| named_color(name).map(|c| Swatch::new(capitalized(name), c)))
        .collect()
}

/// `blue` as a swatch's label reads it: `Blue`.
fn capitalized(name: &str) -> String {
    let mut chars = name.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// A palette name the compositor serves has to map to something drawable.
fn named_color(name: &str) -> Option<Color> {
    model::named_argb(name).map(Color::from)
}

/// Take every pop-up menu down at once, one fading out included: a pop-up
/// made while another is still up is not on the topmost one, which Otto
/// refuses with a protocol error that ends the app.
fn close_menus_now(
    dropdowns: &HashMap<&'static str, DropdownMenu>,
    open_dropdown: &Arc<Mutex<Option<&'static str>>>,
) {
    for menu in dropdowns.values().filter(|menu| menu.is_open()) {
        menu.close_now();
    }
    *open_dropdown.lock().unwrap() = None;
}

/// Close every colour picker, for the same reason. A picker closed by its
/// caller does not report it, so the open one is forgotten here.
fn close_pickers(
    pickers: &HashMap<&'static str, ColorPickerPopup>,
    open_picker: &Arc<Mutex<Option<&'static str>>>,
) {
    for picker in pickers.values().filter(|picker| picker.is_open()) {
        picker.close();
    }
    *open_picker.lock().unwrap() = None;
}

/// Open a colour well's picker.
///
/// What a change sends depends on the setting. A `color` setting takes hex,
/// but prefers a listed name when the colour is exactly one of them, so the
/// accent keeps following the light and dark palettes rather than freezing at
/// whichever scheme was current when it was picked. A setting that is a plain
/// enumeration takes the name and nothing else — hex would be refused with
/// `OutOfRange` — so a colour it cannot name is ignored rather than sent.
fn open_picker_for(
    pickers: &HashMap<&'static str, ColorPickerPopup>,
    open_picker: &Arc<Mutex<Option<&'static str>>>,
    pane_dirty: &Arc<Mutex<bool>>,
    window: &Window,
    hit: view::ColorHit,
    serial: u32,
    dark: bool,
) {
    let Some(picker) = pickers.get(hit.id) else {
        return;
    };
    // Clicking the well again closes the picker, rather than doing nothing
    // because a popup is already up.
    if picker.is_open() {
        picker.close();
        *open_picker.lock().unwrap() = None;
        mark_pane_dirty(pane_dirty);
        window.request_frame();
        return;
    }
    let Some(parent) = window
        .surface()
        .map(|s| s.xdg_window().xdg_surface().clone())
    else {
        return;
    };

    let id = hit.id;
    let desc = settings_client::describe(id);
    // Whether a colour outside `choices` can be sent at all.
    let names_only = desc
        .as_ref()
        .map(|d| !d.choices.is_empty() && d.kind != settings_client::Kind::Color)
        .unwrap_or(false);

    let changed_window = window.clone();
    let changed_dirty = pane_dirty.clone();
    let closed_open = open_picker.clone();
    let closed_dirty = pane_dirty.clone();
    let closed_window = window.clone();

    *open_picker.lock().unwrap() = Some(id);

    picker.open(
        &parent,
        hit.rect,
        serial,
        hit.current,
        if dark { Theme::dark() } else { Theme::light() },
        move |color| {
            let named = swatch_name_for(id, color);
            let value = match named {
                Some(name) => settings_client::Value::Text(name),
                // Dragging in HSV cannot name a colour. A setting that only
                // accepts names has nothing to send; every other one takes the
                // colour itself.
                None if names_only => return,
                None => settings_client::Value::Text(format!(
                    "#{:02X}{:02X}{:02X}",
                    color.r(),
                    color.g(),
                    color.b()
                )),
            };
            apply(id, value);
            mark_pane_dirty(&changed_dirty);
            changed_window.request_frame();
        },
        move || {
            *closed_open.lock().unwrap() = None;
            mark_pane_dirty(&closed_dirty);
            closed_window.request_frame();
        },
    );
}

/// The schema choice whose swatch is exactly `color`, for settings that take
/// a name rather than a value.
///
/// Only a setting that enumerates its palette can be sent a name: everything
/// else — the dock's icon tint, say — reads its value as a hex literal, and
/// would parse "Blue" as a failure and paint the fallback dark.
fn swatch_name_for(id: &str, color: Color) -> Option<String> {
    let desc = settings_client::describe(id)?;
    if desc.choices.is_empty() {
        return None;
    }
    swatches_for(id)
        .into_iter()
        .find(|s| s.color == color)
        .map(|s| s.name)
}

/// Every setting in the app that a pop-up button edits.
///
/// Walked once at startup: the menus have to exist before the first pointer
/// event, and rebuilding them per frame is not an option.
fn select_ids() -> Vec<&'static str> {
    let mut ids = Vec::new();
    for pane in model::panes() {
        for group in pane.groups {
            for row in group.rows {
                if let (Some(id), model::Control::Select(_)) = (row.id, &row.control) {
                    ids.push(id);
                }
            }
        }
    }
    // The menu a list box's "+" opens: no row carries it, so the walk above
    // does not find it.
    ids.push(panes::startup::ADD_MENU_ID);
    // The shortcuts form's pop-up of Otto's actions, one shared by every
    // form that opens: no row carries it either.
    ids.push(keyboard::ACTION_MENU_ID);
    // The Displays pane's resolution and refresh pop-ups. They already come
    // back from the walk above — the rows carry an `id` — but only while the
    // pane has a display to show, and a session that gains its first output
    // later would find no menu made. Adding them unconditionally costs two
    // entries; `HashMap` collapses the duplicates.
    ids.extend_from_slice(displays::slot_ids());
    // The keyboard layout, variant and switch pop-ups, for every layout the
    // pane can hold: one added at runtime has to find its menus made.
    ids.extend(panes::keyboard_layouts::slot_ids());
    // The Agents pane's pop-ups, for every agent it can hold: one added at
    // runtime has to find its menus already made.
    ids.extend(agents::slot_ids());
    // The Privacy pane's Ask / Allow / Don't Allow pop-ups, one per row it
    // can hold.
    ids.extend_from_slice(panes::privacy::slot_ids());
    // The Notifications pane's per-app pop-ups, one per row it can hold.
    ids.extend_from_slice(panes::notifications::slot_ids());
    // The Sound pane's device pop-ups, whose rows only appear once the sound
    // server has answered.
    ids.extend(panes::sound::slot_ids());
    // The Network pane's pop-ups, whose rows only appear once NetworkManager
    // has answered.
    ids.extend_from_slice(panes::network::slot_ids());
    ids
}

/// The view model for the pane on screen right now.
///
/// Rebuilt on demand rather than cached: it reads current values out of the
/// settings store, so a `Set` that just landed is reflected immediately.
fn current_settings(
    selected: &Arc<Mutex<usize>>,
    size: &Arc<Mutex<(f32, f32)>>,
    toggle_flips: &Arc<Mutex<HashMap<&'static str, toggle::Flip>>>,
    editing: &Arc<Mutex<Option<Editing>>>,
    pressed: &Arc<Mutex<Option<view::Pressed>>>,
    hovered_preview: &Arc<Mutex<Option<&'static str>>>,
) -> Settings {
    let (w, h) = *size.lock().unwrap();
    let flips = toggle_flips
        .lock()
        .unwrap()
        .iter()
        .map(|(id, flip)| (*id, flip.fraction()))
        .collect();
    Settings::new(
        *selected.lock().unwrap(),
        current_color_scheme() == ColorScheme::Dark,
    )
    .with_size(w, h)
    .with_toggle_flips(flips)
    .with_pressed(*pressed.lock().unwrap())
    .with_hovered_preview(*hovered_preview.lock().unwrap())
    .with_editing(
        editing
            .lock()
            .unwrap()
            .as_ref()
            .map(|edit| (edit.target, edit.input.clone())),
    )
}

/// The pane viewport for the surface's current size, clamped exactly the way
/// [`Settings::with_size`] clamps it so hit-testing and drawing agree on where
/// the pane is.
fn viewport_for(size: &Arc<Mutex<(f32, f32)>>) -> Rect {
    let (w, h) = *size.lock().unwrap();
    view::pane_viewport(w.max(view::MIN_W), h.max(view::MIN_H))
}

/// Ask for the pane's band to be repainted on the next update.
///
/// The pane's surfaces repaint only when a scroll runs out of painted content.
/// Anything else that changes what a row looks like — a value applied, a menu
/// opening, the window resizing — has to say so explicitly, or the band keeps
/// showing what it was painted with.
fn mark_pane_dirty(dirty: &Arc<Mutex<bool>>) {
    *dirty.lock().unwrap() = true;
}

/// Whether a point in window coordinates is over the pane.
///
/// The pane's surfaces pass the pointer through, so every event lands on the
/// window; this is what divides a press between the chrome's handler and the
/// pane's.
fn in_pane(size: &Arc<Mutex<(f32, f32)>>, x: f32, y: f32) -> bool {
    let viewport = viewport_for(size);
    x >= viewport.left && x < viewport.right && y >= viewport.top && y < viewport.bottom
}

/// The pane's scroll offset, or the top before the pane exists.
fn pane_offset(pane: &RefCell<Option<ScrollPane>>) -> f32 {
    pane.borrow().as_ref().map_or(0.0, ScrollPane::offset)
}

/// Feed one axis event to the pane: a wheel anywhere over the window scrolls
/// it, as it did when the window was a single surface.
fn handle_wheel(pane: &RefCell<Option<ScrollPane>>, vertical: &AxisScroll) {
    if let Some(pane) = pane.borrow_mut().as_mut() {
        // A notched wheel reports discrete steps and should move exactly one
        // step per click; a touchpad reports a continuous stream, which is
        // what momentum and rubber banding are for. Fingers off the touchpad
        // turn whatever the gesture was carrying into a fling.
        pane.wheel(
            vertical.absolute as f32,
            vertical.discrete != 0,
            vertical.stop,
        );
    }
}

/// Feed one axis event to the shortcuts table's lines, when its sheet is up
/// and the pointer is over them, as the pane takes one. Returns whether it
/// was theirs.
fn sheet_wheel(
    rows: &RefCell<Option<ScrollPane>>,
    (width, height): (f32, f32),
    x: f32,
    y: f32,
    vertical: &AxisScroll,
) -> bool {
    let over = current_sheet()
        .and_then(|view| sheet::table_layout(width, height, &view))
        .is_some_and(|layout| layout.detail.contains(otto_kit::skia::Point::new(x, y)));
    if over {
        handle_wheel(rows, vertical);
    }
    over
}

/// What the pane shows: the selected pane's rows, as `Settings` lays them out.
struct PaneContent<'a> {
    settings: &'a Settings,
    revision: u64,
}

impl ScrollContent for PaneContent<'_> {
    fn length(&self, _cross: f32) -> f32 {
        // Re-measured every time rather than cached: it is cheap, and it keeps
        // the scroll range correct if the pane's content changes shape (a row
        // gaining a detail line, say) without the window resizing.
        self.settings.pane_content_height()
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn paint(&self, canvas: &otto_kit::skia::Canvas, band: Rect) {
        self.settings.render_content(canvas, band);
    }
}

/// The shortcuts table's lines, as the scroll pane over its sheet paints
/// them.
struct SheetRows<'a> {
    view: &'a panes::account::SheetView,
    size: (f32, f32),
    dark: bool,
    field: Option<(&'static str, &'a TextInput)>,
    revision: u64,
}

impl ScrollContent for SheetRows<'_> {
    fn length(&self, _cross: f32) -> f32 {
        sheet::table_content_length(self.view)
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn paint(&self, canvas: &otto_kit::skia::Canvas, band: Rect) {
        let live = otto_kit::components::grouped_table::Live {
            search: None,
            field: self.field,
        };
        sheet::paint_table_lines(
            canvas,
            self.size.0,
            self.size.1,
            self.dark,
            self.view,
            live,
            band,
        );
    }
}

/// What the shortcuts table's lines show, boiled down to a number that moves
/// when it does: the lines themselves, the scheme, and `tick` for a field's
/// caret.
fn sheet_rows_revision(view: &panes::account::SheetView, dark: bool, tick: u64) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    if let Some(table) = view.table.as_ref() {
        format!("{:?}", table.table.lines).hash(&mut hasher);
    }
    dark.hash(&mut hasher);
    tick.hash(&mut hasher);
    hasher.finish()
}

/// The serial of the last pointer press or key press, for a button that
/// claims the clipboard: the compositor only lets an input event do that.
static INPUT_SERIAL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn note_input_serial(serial: u32) {
    INPUT_SERIAL.store(serial, std::sync::atomic::Ordering::Relaxed);
}

pub fn input_serial() -> u32 {
    INPUT_SERIAL.load(std::sync::atomic::Ordering::Relaxed)
}

/// The serial of a press, which the compositor requires to open a popup.
fn event_serial(kind: &PointerEventKind) -> u32 {
    match kind {
        PointerEventKind::Press { serial, .. } => *serial,
        _ => 0,
    }
}

/// Open a pop-up button's menu.
///
/// Six settings are `enum` in the served schema and carry their `choices`
/// with them. Everything else a pop-up button edits — fonts, cursor/icon/
/// sound themes, the lock and greeter commands — is `string`, because its
/// valid set depends on what is installed on this machine rather than
/// anything the compositor's schema can declare; those fall back to
/// [`discovery`]. A setting with neither — or a compositor that is not
/// serving a schema at all — gets no menu rather than an empty one.
fn open_menu(
    dropdowns: &HashMap<&'static str, DropdownMenu>,
    open_dropdown: &Arc<Mutex<Option<&'static str>>>,
    pane_dirty: &Arc<Mutex<bool>>,
    window: &Window,
    select: view::SelectHit,
    serial: u32,
    // Opened from the keyboard, so the highlight starts on the value the
    // button is showing rather than nowhere: the first arrow press then moves
    // from there. A pointer-opened menu highlights nothing until the pointer
    // is over a row, which is what a highlight means to someone using one.
    from_keyboard: bool,
) {
    // A press on a field whose menu is up closes it, and any other menu
    // still up goes before this one opens: both are the kit dropdown's
    // rules, kept by `DropdownMenu::open`.
    let Some(menu) = dropdowns.get(select.id) else {
        return;
    };
    let Some(parent) = window
        .surface()
        .map(|s| s.xdg_window().xdg_surface().clone())
    else {
        return;
    };

    // The new-shortcut sheet's action pop-up offers the builtin actions
    // `panes::keyboard` lists, and what is picked goes back to the sheet
    // rather than onto the bus. A display's mode pop-ups are answered by the pane from the compositor's
    // own probe rather than from the settings schema, which serves no
    // per-output mode. Checked before the schema so a future setting of the
    // same name could not quietly take the row over.
    // The Agents pane's pop-ups edit `agents.toml`, which the pane holds
    // itself, so they are answered the same way.
    let display_slot =
        displays::menu_choices(select.id).or_else(|| agents::menu_choices(select.id));
    let choices: Vec<discovery::Choice> =
        if let Some(choices) = panes::privacy::menu_choices(select.id) {
            choices
        } else if let Some(choices) = panes::notifications::menu_choices(select.id) {
            choices
        } else if let Some(choices) = panes::account::menu_choices(select.id) {
            choices
        } else if let Some(choices) = panes::sound::menu_choices(select.id) {
            choices
        } else if let Some(choices) = panes::network::menu_choices(select.id) {
            choices
        } else if let Some(choices) = panes::keyboard_layouts::menu_choices(select.id) {
            choices
        } else if let Some(choices) = panes::desk::menu_choices(select.id) {
            choices
        } else if let Some(choices) = panes::startup::menu_choices(select.id) {
            choices
        } else if let Some(choices) = panes::dictation::menu_choices(select.id) {
            choices
        } else if let Some(choices) = panes::top_bar::menu_choices(select.id, &select.current) {
            choices
        } else if let Some(values) = display_slot {
            values
                .into_iter()
                .map(|value| discovery::Choice {
                    label: value.clone(),
                    value,
                })
                .collect()
        } else {
            let Some(desc) = settings_client::describe(select.id) else {
                return;
            };
            if !desc.choices.is_empty() {
                desc.choices
                    .iter()
                    .filter(|c| !desc.unavailable_choices.contains(c))
                    .map(|c| discovery::Choice {
                        label: desc.display(c),
                        value: c.clone(),
                    })
                    .collect()
            } else {
                match discovery::choices_for(select.id, &select.current) {
                    Some(choices) => choices,
                    None => return,
                }
            }
        };
    let labels: Vec<String> = choices.iter().map(|c| c.label.clone()).collect();
    if labels.is_empty() {
        return;
    }

    let selected = choices.iter().position(|c| c.value == select.current);
    let id = select.id;

    let chosen_open = open_dropdown.clone();
    let chosen_dirty = pane_dirty.clone();
    let chosen_window = window.clone();
    // The menu shows `label`s but applies `value`s — they differ only for
    // the synthetic "Automatic" entry a discovered dropdown may add.
    let values: Vec<String> = choices.into_iter().map(|c| c.value).collect();

    let dismissed_open = open_dropdown.clone();
    let dismissed_dirty = pane_dirty.clone();
    let dismissed_window = window.clone();

    let opened = menu.open(
        &parent,
        select.rect,
        serial,
        &labels,
        selected,
        move |index| {
            if let Some(value) = values.get(index) {
                if panes::privacy::choose(id, value)
                    || panes::notifications::choose(id, value)
                    || panes::account::choose(id, value)
                    || panes::sound::choose(id, value)
                    || panes::network::choose(id, value)
                    || panes::keyboard_layouts::choose(id, value)
                    || panes::desk::choose(id, value)
                    || panes::startup::choose(id, value)
                    || panes::dictation::choose(id, value)
                {
                } else if displays::menu_choices(id).is_some() {
                    displays::choose(id, value);
                } else if agents::owns(id) {
                    agents::choose(id, value);
                } else {
                    // Typed the way the schema declares the setting, not the
                    // way the menu happens to hold it: `locales` is a list,
                    // and a plain string was refused on its type, so the
                    // language would silently never change.
                    apply(id, settings_client::text_for(id, value));
                }
            }
            *chosen_open.lock().unwrap() = None;
            mark_pane_dirty(&chosen_dirty);
            chosen_window.request_frame();
        },
        move || {
            // Only if it is still this menu that is open.
            let mut open = dismissed_open.lock().unwrap();
            if *open == Some(id) {
                *open = None;
            }
            drop(open);
            mark_pane_dirty(&dismissed_dirty);
            dismissed_window.request_frame();
        },
    );
    if opened {
        *open_dropdown.lock().unwrap() = Some(id);
        if from_keyboard {
            menu.highlight(selected);
        }
    } else {
        *open_dropdown.lock().unwrap() = None;
    }
    mark_pane_dirty(pane_dirty);
    window.request_frame();
}

/// Open the shortcuts form's pop-up of Otto's actions under `rect`, its
/// button in window coordinates. The one menu made at startup serves every
/// form; what is picked goes to the form that is open.
fn open_action_menu(
    dropdowns: &HashMap<&'static str, DropdownMenu>,
    pane_dirty: &Arc<Mutex<bool>>,
    window: &Window,
    rect: Rect,
    serial: u32,
) {
    let Some(menu) = dropdowns.get(keyboard::ACTION_MENU_ID) else {
        return;
    };
    let Some(parent) = window
        .surface()
        .map(|s| s.xdg_window().xdg_surface().clone())
    else {
        return;
    };
    let picked_dirty = pane_dirty.clone();
    let picked_window = window.clone();
    let dismissed_dirty = pane_dirty.clone();
    let dismissed_window = window.clone();
    let opened = menu.open_items(
        &parent,
        rect,
        serial,
        keyboard::action_menu(),
        move |name| {
            keyboard::pick_action(name);
            mark_pane_dirty(&picked_dirty);
            picked_window.request_frame();
        },
        move || {
            keyboard::set_action_menu_open(false);
            mark_pane_dirty(&dismissed_dirty);
            dismissed_window.request_frame();
        },
    );
    keyboard::set_action_menu_open(opened);
    mark_pane_dirty(pane_dirty);
    window.request_frame();
}

/// Whether the pointer is still on the button it went down on.
///
/// Re-run against the *current* pane rather than remembered as a rectangle:
/// the pane can have been rebuilt between the press and the release — a
/// shortcut line removed, a display selected — and a stale rectangle would
/// fire whatever moved into its place.
fn released_on(settings: &Settings, held: view::Pressed, x: f32, y: f32, offset: f32) -> bool {
    match held {
        view::Pressed::Button { row, button } => settings
            .button_hit(x, y, offset)
            .is_some_and(|hit| hit.row == row && hit.button == button),
        view::Pressed::Choose(id) => settings.file_hit(x, y, offset) == Some(id),
        view::Pressed::RemoveFile(id) => settings
            .preview_hit(x, y, offset)
            .is_some_and(|preview| preview.remove && preview.id == id),
        view::Pressed::RemoveRow(id) => settings.row_remove_hit(x, y, offset) == Some(id),
        view::Pressed::User(hit) => settings.users_hit(x, y, offset) == Some(hit),
        view::Pressed::List { row, hit } => settings
            .list_box_hit(x, y, offset)
            .is_some_and(|press| press.row == row && press.hit == hit),
    }
}

/// Do what a button does, once it has been both pressed and released on.
///
/// `editing` is for the one button that opens a field: an agent's Rename.
fn activate(held: view::Pressed, editing: &Arc<Mutex<Option<Editing>>>, selected: usize) {
    match held {
        // Push buttons belong to the pane that drew them, and a row label is
        // unique within one, so both are offered the press and only the owner
        // acts.
        view::Pressed::Button { row, button } => {
            panes::displays::press(row, button);
            panes::general::press(row, button);
            panes::account::press(row, button);
            // Change Password… opened the sheet: the keyboard goes straight
            // to its first field.
            if panes::account::take_sheet_opened() {
                focus_sheet_field(editing, (0.0, 0.0), 0);
            }
            panes::agents::press(row, button);
            panes::search::press(row, button);
            panes::desk::press(row, button);
            panes::dictation::press(row, button);
            panes::keyboard_layouts::press(row, button);
            keyboard::press_row(row, button);
            panes::network::press(row, button);
            system_wide::press(row, button, model::panes().get(selected));
            if let Some((id, name)) = agents::take_rename() {
                start_edit(
                    editing,
                    EditTarget::Setting(id),
                    name,
                    f32::MAX,
                    widgets::TEXT_W,
                    current_color_scheme() == ColorScheme::Dark,
                );
            }
        }
        view::Pressed::Choose(id) => open_file_picker(id),
        // An empty path is what "no file" is in the schema, so clearing the
        // setting is an ordinary `Set` rather than a reset: a reset would put
        // back whatever the defaults carry, which for a wallpaper may well be
        // another image.
        view::Pressed::RemoveFile(id) => apply(id, settings_client::Value::Text(String::new())),
        // The users list's + and −: their sheets take the keyboard straight
        // away, as Change Password…'s does.
        view::Pressed::User(hit) => {
            panes::account::activate(hit);
            if panes::account::take_sheet_opened() {
                focus_sheet_field(editing, (0.0, 0.0), 0);
            }
        }
        view::Pressed::List { row, hit } => panes::startup::list_activate(row, hit),
        view::Pressed::RemoveRow(id) => {
            // A setting's own row: its value overrides the system-wide one.
            if settings_client::overridden_system_value(id).is_some() {
                reset_to_system(id);
                return;
            }
            panes::keyboard_layouts::remove(id);
            panes::search::remove(id);
            panes::privacy::remove(id);
            panes::notifications::remove(id);
            panes::network::remove(id);
        }
    }
}

/// Hold a key capture while a shortcut recorder is listening, and only then.
///
/// `surface` is the window's: it is what the compositor stops answering its
/// own shortcuts for.
fn sync_key_capture(surface: &wl_surface::WlSurface) {
    match (
        keyboard::recording().is_some(),
        otto_kit::key_capture::is_capturing(),
    ) {
        (true, false) => otto_kit::key_capture::start(surface),
        (false, true) => otto_kit::key_capture::stop(),
        _ => {}
    }
}

/// Stop a shortcut recorder listening, and give the keys back.
///
/// Returns whether one was listening, so a caller can skip a repaint.
fn stop_recording() -> bool {
    let was = keyboard::stop_recording();
    otto_kit::key_capture::stop();
    was
}

/// Push one change to the compositor, reporting a refusal rather than letting
/// the UI show a value that was never accepted.
///
/// A system-only setting (the greeter's) is saved for everyone, which waits on
/// an administrator's password; see [`system_wide::apply_system_only`].
fn apply(id: &str, value: settings_client::Value) {
    // The account picture goes to AccountsService, not to a setting.
    if panes::account::apply(id, &value) {
        return;
    }
    // The Network pane's switches belong to NetworkManager.
    if panes::network::apply(id, &value) {
        return;
    }
    // The Sound pane's devices, volumes and mutes belong to the sound server.
    if panes::sound::apply(id, &value) {
        return;
    }
    // The desk's icon size is in files.toml, not a setting.
    if panes::desk::apply(id, &value) {
        return;
    }
    // Dictation keeps its settings in dictation.toml and its login switch
    // in the autostart folder.
    if panes::dictation::apply(id, &value) {
        return;
    }
    // What starts at login is `[[exec_once]]`, which no setting carries.
    if panes::startup::apply(id, &value) {
        return;
    }
    if settings_client::is_system_only(id) {
        system_wide::apply_system_only(id, value);
        return;
    }
    report(id, settings_client::set(id, value));
}

/// A press or drag on a control. Applied at once, except a drag on a
/// system-wide setting, which is only shown until release: one drag is one
/// password prompt rather than one per stop crossed.
fn apply_or_preview(id: &str, value: settings_client::Value, dragging: bool) {
    if dragging && settings_client::is_system_only(id) {
        settings_client::preview(id, value);
        settings_client::request_redraw();
    } else {
        apply(id, value);
    }
}

/// Drop the user's own value for `id`, so the system-wide one applies again.
fn reset_to_system(id: &'static str) {
    let spawned = std::thread::Builder::new()
        .name("reset".into())
        .spawn(move || {
            report(id, settings_client::reset(id));
            settings_client::request_redraw();
        });
    if let Err(err) = spawned {
        eprintln!("{id}: could not start the reset ({err})");
    }
}

fn report(id: &str, outcome: settings_client::SetOutcome) {
    match outcome {
        settings_client::SetOutcome::Applied => {}
        settings_client::SetOutcome::PendingRestart => {
            println!("{id}: saved, takes effect after a restart");
        }
        settings_client::SetOutcome::Failed(why) => {
            eprintln!("{id}: {why}");
        }
    }
}

/// Open the portal's file picker for `id`, on a thread of its own, and apply
/// whatever comes back.
///
/// The call blocks for as long as the dialog is up — minutes, if the user
/// browses — so it cannot happen on the main thread: drawing and input both
/// run there. The thread only ever touches the settings store (which is
/// `RwLock`-guarded) and then wakes the main loop, which is the same
/// arrangement `settings_client::spawn_change_listener` uses and is
/// documented as safe from any thread.
fn open_file_picker(id: &'static str) {
    use otto_kit::portal_file_chooser::{Outcome, Request, Rule};

    // Both file rows — the wallpaper and the account picture — take an
    // image, so the filter is written here rather than on the row.
    let images: Vec<Rule> = ["*.png", "*.jpg", "*.jpeg", "*.webp", "*.bmp", "*.gif"]
        .into_iter()
        .map(|glob| Rule::Glob(glob.into()))
        .collect();
    let title = if id == panes::account::PICTURE_ID {
        otto_kit::t!("settings-account-choose-picture")
    } else {
        otto_kit::t!("settings-choose-background-image")
    };
    // The kit wakes the main loop once the answer is in, whatever it is:
    // the row may need redrawing either way.
    let spawned = Request::open_file(title)
        .filter("Images", &images)
        .filter("All Files", &[Rule::Glob("*".into())])
        .spawn(move |outcome| match outcome {
            Outcome::Chosen(paths) => {
                if let Some(path) = paths.first() {
                    apply(
                        id,
                        settings_client::Value::Text(path.to_string_lossy().into_owned()),
                    );
                }
            }
            Outcome::Dismissed => {}
            Outcome::Failed(why) => {
                eprintln!("{id}: the file picker failed ({why})");
            }
        });

    if let Err(err) = spawned {
        eprintln!("{id}: cannot start the file picker ({err})");
    }
}

/// What the window is called: the app, then the pane you are in.
///
/// The dock, the app switcher and the window list all read the toplevel's
/// title, and "Settings" alone says nothing about where in the app you were.
/// Describes one pane row for an assistive technology, as the control it is.
///
/// A row is announced by the widget it holds, not as a generic item: a switch
/// has to say it is a switch and whether it is on, a slider has to carry the
/// range its value means anything against. The label is the row's own, with the
/// detail line as the description — which is where the schema's help text ends
/// up, so a screen reader reads what the pane shows in small print.
/// One place the keyboard can stop inside the pane.
struct Stop {
    focus: FocusId,
    /// Where the stop is drawn, in window coordinates: what the focus ring is
    /// painted around and what a screen reader is told to point at.
    bounds: Rect,
    /// The push button this stop is, for a row that carries several.
    button: Option<&'static str>,
    /// Whether this stop is the row's named remove button rather than its
    /// control.
    remove: bool,
}

/// The row the keyboard is on, and which of its stops.
struct Focused {
    /// The setting a change should reach, where the row is bound to one.
    id: Option<&'static str>,
    label: &'static str,
    control: model::Control,
    /// The push button the keyboard is on, for a row with several.
    button: Option<&'static str>,
    /// The row's handle, when the keyboard is on its named remove button.
    remove: Option<&'static str>,
    /// The pop-up field's rect, for a row that has one: where its menu is
    /// anchored, in window coordinates.
    select_rect: Option<Rect>,
}

/// Every stop a row carries.
///
/// One for an ordinary control; one per button for a button row, because a row
/// holding an Add beside a Remove is two things to do and reaching only the
/// first leaves the second to the pointer; none at all for a row with nothing
/// to operate.
///
/// Declaring the focus ring, finding what the keyboard is on, scrolling to it
/// and describing it to a screen reader all walk this list, so a stop cannot
/// exist for one of them and not the others.
fn row_stops(row: &model::Row, rect: Rect) -> Vec<Stop> {
    let mut stops = if !row.focusable() {
        Vec::new()
    } else {
        match &row.control {
            model::Control::Button(labels) => labels
                .iter()
                .zip(view::row_button_rects(row, rect))
                .map(|(button, bounds)| Stop {
                    focus: view::button_focus_id(row.handle(), button),
                    bounds,
                    button: Some(button),
                    remove: false,
                })
                .collect(),
            _ => vec![Stop {
                focus: view::pane_focus_id(row.handle()),
                bounds: rect,
                button: None,
                remove: false,
            }],
        }
    };
    // A named remove button — Forget, Reset — is something to do of its own,
    // after the control it sits beside, and reachable even on a row whose
    // value is only read.
    if row.remove_label.is_some() {
        if let Some(bounds) = view::row_remove_button_rect(row, rect) {
            stops.push(Stop {
                focus: view::remove_focus_id(row.handle()),
                bounds,
                button: None,
                remove: true,
            });
        }
    }
    stops
}

fn describe_row(tree: &mut A11yTree, row: &model::Row, bounds: Rect) {
    let focus = view::pane_focus_id(row.handle());
    let label = row.label;
    let detail = row.detail.clone();

    let describe = |node: &mut otto_kit::accessibility::Node| {
        if let Some(detail) = &detail {
            node.set_description(detail.to_string());
        }
    };

    match &row.control {
        model::Control::Toggle(on) => {
            tree.toggle(focus, bounds, label, *on, true);
        }
        model::Control::Slider {
            value, min, max, ..
        } => {
            tree.slider(
                focus,
                bounds,
                label,
                f64::from(*value),
                f64::from(*min)..=f64::from(*max),
                f64::from((max - min) / 20.0),
                true,
            );
        }
        model::Control::Select(current) => {
            // What the field shows, not the configuration token behind it.
            let shown = match row.id {
                Some(id) => panes::keyboard_layouts::display(id, current)
                    .or_else(|| panes::top_bar::display(id, current))
                    .or_else(|| panes::desk::display(id, current))
                    .or_else(|| panes::startup::display(id, current))
                    .or_else(|| panes::dictation::display(id, current))
                    .or_else(|| panes::network::display(id, current))
                    .or_else(|| panes::sound::display(id, current))
                    .unwrap_or_else(|| settings_client::display_choice(id, current)),
                None => current.clone(),
            };
            tree.combo_box(focus, bounds, label, shown, false, true);
        }
        model::Control::Text(text) => {
            tree.control(focus, bounds, Role::TextInput, true, |node| {
                node.set_label(label);
                node.set_value(text.clone());
                describe(node);
            });
        }
        model::Control::File(path) => {
            tree.control(focus, bounds, Role::Button, true, |node| {
                node.set_label(label);
                // The path is the row's value; an empty one is not "unnamed",
                // it is a file nobody has chosen yet.
                node.set_value(if path.is_empty() {
                    otto_kit::t_owned!("settings-no-file-chosen")
                } else {
                    path.clone()
                });
                node.add_action(Action::Click);
                describe(node);
            });
        }
        model::Control::Color(rgb) => {
            tree.control(focus, bounds, Role::ColorWell, true, |node| {
                node.set_label(label);
                node.set_value(format!("#{:06X}", rgb & 0x00FF_FFFF));
                node.add_action(Action::Click);
                describe(node);
            });
        }
        model::Control::Button(labels) => {
            // One node per button, exactly as the keyboard has one stop per
            // button. Named "<row>: <button>" so "Add" is heard as the Add of
            // this row rather than as a loose word.
            for (button, rect) in labels.iter().zip(view::row_button_rects(row, bounds)) {
                tree.control(
                    view::button_focus_id(row.handle(), button),
                    rect,
                    Role::Button,
                    true,
                    |node| {
                        node.set_label(format!("{label}: {button}"));
                        node.add_action(Action::Click);
                        describe(node);
                    },
                );
            }
        }
        model::Control::Value(value) => {
            tree.control(focus, bounds, Role::Label, false, |node| {
                node.set_label(label);
                node.set_value(value.clone());
                describe(node);
            });
        }
        // One stop, as the keyboard has it: the arrow keys move between the
        // tabs, and what is heard is the tab that is open.
        model::Control::ListBox(list) => {
            tree.control(focus, bounds, Role::List, true, |node| {
                node.set_label(label);
                if let Some(item) = list.selected.and_then(|index| list.items.get(index)) {
                    node.set_value(item.title.clone());
                }
                describe(node);
            });
        }
        model::Control::Tabs { labels, selected } => {
            tree.control(focus, bounds, Role::TabList, true, |node| {
                node.set_label(label);
                if let Some(open) = labels.get(*selected) {
                    node.set_value(*open);
                }
                describe(node);
            });
        }
    }

    // A named remove button is its own node, as it is its own stop, named
    // "<row>: <word>" the way a row's push buttons are, so "Forget" is heard
    // as forgetting this app rather than as a loose word.
    if let (Some(word), Some(rect)) = (&row.remove_label, view::row_remove_button_rect(row, bounds))
    {
        tree.control(
            view::remove_focus_id(row.handle()),
            rect,
            Role::Button,
            true,
            |node| {
                node.set_label(format!("{label}: {word}"));
                node.add_action(Action::Click);
            },
        );
    }
}

/// Selects a sidebar pane from something other than a pointer click — the
/// keyboard, or an assistive technology. Returns whether anything changed.
///
/// The pointer path does the same thing inline, against the same state: a
/// different pane means a new title and a scroll position that no longer means
/// anything.
fn select_pane(app: &SettingsApp, index: usize) -> bool {
    let mut current = app.selected.lock().unwrap();
    if *current == index {
        return false;
    }
    *current = index;
    drop(current);

    // Picked with the keyboard or from search, the row may be scrolled off.
    let height = app.size.lock().unwrap().1;
    view::reveal_sidebar_row(index, view::pane_count(), height);
    if let Some(window) = app.window.as_ref() {
        window.set_title(&window_title(index));
    }
    if let Some(pane) = app.pane.borrow_mut().as_mut() {
        pane.scroll_to(0.0);
    }
    mark_pane_dirty(&app.pane_dirty);
    if let Some(window) = app.window.as_ref() {
        window.request_frame();
    }
    true
}

fn window_title(selected: usize) -> String {
    match model::panes().get(selected) {
        Some(pane) => otto_kit::t_owned!("settings-window-title", pane = pane.name),
        None => "Otto Settings".to_string(),
    }
}

/// The looks of a settings row's text field while it is being edited, matched
/// to what [`crate::widgets::text_field`] draws at rest so focusing a field
/// does not make it jump.
fn text_input_style(dark: bool) -> TextInputStyle {
    let theme = if dark { Theme::dark() } else { Theme::light() };
    let mut style = TextInputStyle::with_theme(theme.clone());
    // The same size the row draws at rest: focusing a field must not resize
    // the text you were about to edit.
    style.text_style = widgets::CONTROL_TEXT;
    style.horizontal_padding = 9.0;
    style.corner_radius = 6.0;
    // A focused field goes to paper — the page's own ground rather than the
    // faint fill it sits in at rest — so the one field taking the keyboard is
    // obvious among a column of identical-looking ones.
    style.background = if dark {
        Color::from_rgb(0x1A, 0x1C, 0x20)
    } else {
        Color::WHITE
    };
    style
}

/// The sheet that is up, whichever pane put it up: the users pane's, or the
/// Network pane's sharing a Wi-Fi network.
fn current_sheet() -> Option<panes::account::SheetView> {
    panes::account::sheet()
        .or_else(panes::network::sheet)
        .or_else(system_wide::sheet)
        .or_else(keyboard::sheet)
}

/// The text fields of the sheet that is up, in the order Tab walks them.
fn sheet_fields() -> Vec<&'static str> {
    match keyboard::sheet_fields() {
        fields if !fields.is_empty() => fields,
        _ => panes::account::sheet_fields().to_vec(),
    }
}

/// What a sheet field holds, whichever pane's sheet it is on.
fn sheet_field_value(id: &str) -> String {
    if keyboard::owns(id) {
        keyboard::field_value(id)
    } else {
        panes::account::field_value(id)
    }
}

/// The width the field `id` of the sheet that is up is drawn at: a sheet's
/// own, or one of its table's.
fn sheet_field_w(size: (f32, f32), id: &str) -> f32 {
    current_sheet()
        .filter(|_| keyboard::owns(id))
        .and_then(|view| {
            let table = view.table.as_ref()?;
            let layout = sheet::table_layout(size.0, size.1, &view)?;
            Some(layout.form_rect(&table.table, id)?.width())
        })
        .unwrap_or(sheet::FIELD_W)
}

/// Close the sheet that is up: Cancel, Escape.
fn close_sheet() {
    if panes::account::sheet().is_some() {
        panes::account::close_sheet();
    } else if system_wide::is_open() {
        system_wide::close_sheet();
    } else if keyboard::sheet().is_some() {
        keyboard::close_sheet();
        stop_recording();
    } else {
        panes::network::close_sheet();
    }
}

/// The sheet's default button, or Return. The sharing sheet only shows
/// something, so its button closes it.
fn submit_sheet() {
    if panes::account::sheet().is_some() {
        panes::account::submit();
    } else if system_wide::is_open() {
        system_wide::submit();
    } else if keyboard::sheet().is_some() {
        keyboard::submit();
        stop_recording();
    } else {
        panes::network::close_sheet();
    }
}

/// Put the keyboard in the sheet's `index`th field, committing the one it
/// was in.
fn focus_sheet_field(editing: &Arc<Mutex<Option<Editing>>>, size: (f32, f32), index: usize) {
    let Some(&id) = sheet_fields().get(index) else {
        return;
    };
    commit_edit(editing);
    start_edit(
        editing,
        EditTarget::Setting(id),
        sheet_field_value(id),
        f32::MAX,
        sheet_field_w(size, id),
        current_color_scheme() == ColorScheme::Dark,
    );
}

/// Which of the sheet's fields has the keyboard, if one does.
fn sheet_field_index(editing: &Arc<Mutex<Option<Editing>>>) -> Option<usize> {
    match editing.lock().unwrap().as_ref()?.target {
        EditTarget::Setting(id) => sheet_fields().iter().position(|field| *field == id),
        _ => None,
    }
}

/// A press while a sheet is up. The sheet is modal, so every press is its
/// own: one on the window behind it only takes the keyboard out of the field
/// it was in. `None` when no sheet was up; otherwise where a pop-up the press
/// opens hangs from, if it landed on one.
fn press_sheet(
    size: &Arc<Mutex<(f32, f32)>>,
    editing: &Arc<Mutex<Option<Editing>>>,
    x: f32,
    y: f32,
) -> Option<Option<Rect>> {
    let view = current_sheet()?;
    let (width, height) = *size.lock().unwrap();
    let hit = sheet::hit(width, height, &view, x, y);
    // A press anywhere but on a key pill stops a recorder listening; the
    // pills toggle their own.
    let on_pill = matches!(
        &hit,
        SheetHit::Table(press)
            if matches!(
                view.table.as_ref().and_then(|t| t.meaning(*press)),
                Some(ShortcutHit::Button(
                    ShortcutButton::Edit(_) | ShortcutButton::RecordDraft
                ))
            )
    );
    if !on_pill {
        stop_recording();
    }
    match hit {
        sheet::SheetHit::Field { id, local_x } => {
            let target = EditTarget::Setting(id);
            {
                let mut current = editing.lock().unwrap();
                if let Some(edit) = current.as_mut().filter(|edit| edit.target == target) {
                    // A second press in the open field moves the caret.
                    edit.input.on_pointer_down(local_x, 1, false);
                    return Some(None);
                }
            }
            commit_edit(editing);
            start_edit(
                editing,
                target,
                sheet_field_value(id),
                local_x,
                sheet::FIELD_W,
                current_color_scheme() == ColorScheme::Dark,
            );
        }
        sheet::SheetHit::Cancel => {
            cancel_edit(editing);
            close_sheet();
        }
        sheet::SheetHit::Action => {
            commit_edit(editing);
            submit_sheet();
        }
        sheet::SheetHit::Check => {
            commit_edit(editing);
            system_wide::toggle_lock();
        }
        SheetHit::Table(press) => {
            let meaning = view.table.as_ref().and_then(|t| t.meaning(press));
            if let Some(meaning) = meaning {
                return Some(press_table(
                    meaning,
                    editing,
                    (width, height),
                    &view,
                    (x, y),
                ));
            }
        }
        sheet::SheetHit::Card | sheet::SheetHit::Outside => {
            commit_edit(editing);
        }
    }
    Some(None)
}

/// The presses on the shortcuts table's lines, counted into double clicks.
fn table_clicks() -> &'static Mutex<otto_kit::input::Clicks> {
    static CLICKS: std::sync::OnceLock<Mutex<otto_kit::input::Clicks>> = std::sync::OnceLock::new();
    CLICKS.get_or_init(Default::default)
}

/// A press on the shortcuts table on its sheet. Its buttons act on the
/// press, as the sheet's own do. Returns where the action pop-up hangs from
/// when the press was on its button.
fn press_table(
    hit: ShortcutHit,
    editing: &Arc<Mutex<Option<Editing>>>,
    (width, height): (f32, f32),
    view: &panes::account::SheetView,
    (x, y): (f32, f32),
) -> Option<Rect> {
    let searching = |edit: &Editing| edit.target == EditTarget::ShortcutSearch;
    match hit {
        ShortcutHit::ActionMenu => {
            commit_edit(editing);
            let table = view.table.as_ref()?;
            return sheet::table_layout(width, height, view)?
                .form_rect(&table.table, keyboard::ACTION_MENU_ID);
        }
        ShortcutHit::Search { local_x } => {
            // A second press in the open field moves the caret; a first one
            // opens it.
            if let Some(edit) = editing.lock().unwrap().as_mut().filter(|e| searching(e)) {
                edit.input.on_pointer_down(local_x, 1, false);
                return None;
            }
            commit_edit(editing);
            let width = sheet::table_layout(width, height, view)
                .and_then(|layout| layout.search_input)
                .map_or(200.0, |input| input.width());
            start_edit(
                editing,
                EditTarget::ShortcutSearch,
                keyboard::query(),
                local_x,
                width,
                current_color_scheme() == ColorScheme::Dark,
            );
        }
        ShortcutHit::ClearSearch => {
            keyboard::set_query("");
            if let Some(edit) = editing.lock().unwrap().as_mut().filter(|e| searching(e)) {
                edit.input.set_value(String::new());
            }
        }
        ShortcutHit::Group(group) => {
            commit_edit(editing);
            keyboard::select_group(group);
        }
        ShortcutHit::Row(index) => {
            commit_edit(editing);
            keyboard::select(index);
            // A double click writes over the line in the form, as Edit…
            // does.
            let mut clicks = table_clicks().lock().unwrap();
            if clicks.press(x, y, std::time::Instant::now()) >= 2 {
                clicks.reset();
                drop(clicks);
                keyboard::press(ShortcutButton::EditLine(index));
                focus_sheet_field(editing, (width, height), 0);
            }
        }
        ShortcutHit::Button(button) => {
            commit_edit(editing);
            keyboard::press(button);
            // The new line takes the keyboard straight away, as Change
            // Password…'s sheet does.
            if matches!(button, ShortcutButton::Add | ShortcutButton::EditLine(_)) {
                focus_sheet_field(editing, (width, height), 0);
            }
        }
        ShortcutHit::Field { id, local_x } => {
            let target = EditTarget::Setting(id);
            if let Some(edit) = editing
                .lock()
                .unwrap()
                .as_mut()
                .filter(|e| e.target == target)
            {
                edit.input.on_pointer_down(local_x, 1, false);
                return None;
            }
            commit_edit(editing);
            start_edit(
                editing,
                target,
                sheet_field_value(id),
                local_x,
                sheet_field_w((width, height), id),
                current_color_scheme() == ColorScheme::Dark,
            );
        }
        ShortcutHit::Choice { id, index } => {
            commit_edit(editing);
            keyboard::choose(id, index);
            // Another kind may not have the field that had the keyboard.
            if sheet_field_index(editing).is_none() {
                let stale = matches!(
                    editing.lock().unwrap().as_ref().map(|e| e.target),
                    Some(EditTarget::Setting(id)) if keyboard::owns(id)
                );
                if stale {
                    cancel_edit(editing);
                }
            }
        }
    }
    None
}

/// Give `surface` an empty input region, so the pointer passes through it to
/// the window. The compositor copies the region, so it goes straight away.
fn set_empty_input_region(surface: &wl_surface::WlSurface) {
    let region = AppContext::compositor_state()
        .wl_compositor()
        .create_region(AppContext::queue_handle(), ());
    surface.set_input_region(Some(&region));
    region.destroy();
}

/// Send what a field currently holds and stop editing.
///
/// Returns whether there was anything to commit, so a caller can skip a
/// repaint it does not need.
fn commit_edit(editing: &Arc<Mutex<Option<Editing>>>) -> bool {
    let Some(edit) = editing.lock().unwrap().take() else {
        return false;
    };
    match edit.target {
        EditTarget::Setting(id) if agents::owns(id) => agents::commit_text(id, edit.input.value()),
        EditTarget::Setting(id) if panes::account::owns(id) => {
            panes::account::commit_text(id, edit.input.value())
        }
        EditTarget::Setting(id) if keyboard::owns(id) => {
            keyboard::commit_text(id, edit.input.value())
        }
        EditTarget::Setting(id) => apply(id, settings_client::text_for(id, edit.input.value())),
        EditTarget::ShortcutSearch => keyboard::set_query(edit.input.value()),
        EditTarget::Unbound(label) => panes::displays::commit_text(label, edit.input.value()),
    }
    true
}

/// Start typing into a field, with the caret where the press landed.
///
/// `width` is the field's own, which differs between a settings row, a sheet
/// and the shortcuts search: the editor needs it to scroll the caret into
/// view.
fn start_edit(
    editing: &Arc<Mutex<Option<Editing>>>,
    target: EditTarget,
    value: String,
    offset_x: f32,
    width: f32,
    dark: bool,
) {
    let theme = if dark { Theme::dark() } else { Theme::light() };
    let mut input = if target == EditTarget::ShortcutSearch {
        // The table draws the field around it, so the editor brings no box.
        TextInput::new(value, grouped_table::search_input_style(&theme))
            .with_size(width, grouped_table::SEARCH_H)
    } else if matches!(target, EditTarget::Setting(id) if keyboard::owns(id)) {
        // A field of the shortcuts table's new line.
        TextInput::new(value, grouped_table::field_input_style(&theme))
            .with_size(width, grouped_table::FIELD_H)
    } else {
        TextInput::new(value, text_input_style(dark)).with_size(width, widgets::CONTROL_H)
    };
    input.state.password =
        matches!(target, EditTarget::Setting(id) if panes::account::is_secret(id));
    input.state.set_focused(true);
    input.on_pointer_down(offset_x, 1, false);
    *editing.lock().unwrap() = Some(Editing { target, input });
}

/// Stop editing without sending anything — Escape, and a keyboard focus lost
/// to another window.
fn cancel_edit(editing: &Arc<Mutex<Option<Editing>>>) -> bool {
    // An agent being renamed shows its buttons again.
    agents::stop_renaming();
    editing.lock().unwrap().take().is_some()
}

/// How often the app wakes itself while something is moving: a scroll fling,
/// a switch mid-flip, or a caret blinking.
const IDLE_TICK: std::time::Duration = std::time::Duration::from_millis(8);

/// How long a row a search went to stays fully lit, and how long it then
/// takes to fade: long enough for the eye to travel from the list to the pane
/// and find it, short enough to be gone before it is in the way.
const FLASH_HOLD: f32 = 0.6;
const FLASH_FADE: f32 = 0.9;

/// How strongly a row a search went to `elapsed` seconds ago is still lit,
/// from 1.0 down to 0.0.
fn flash_strength(elapsed: f32) -> f32 {
    if elapsed <= FLASH_HOLD {
        return 1.0;
    }
    let t = ((elapsed - FLASH_HOLD) / FLASH_FADE).clamp(0.0, 1.0);
    // Eased out, so it leaves gently rather than switching off.
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// A press on the search field or its list, while nothing modal is up.
/// Returns whether the press was the search's; a press anywhere else puts the
/// list away and takes the keyboard off the field, and goes on to do whatever
/// it does there.
fn press_search(
    search: &Arc<Mutex<sidebar_search::Search>>,
    size: (f32, f32),
    x: f32,
    y: f32,
) -> bool {
    if current_sheet().is_some() {
        return false;
    }
    let point = otto_kit::skia::Point::new(x, y);
    let mut search = search.lock().unwrap();

    if let Some(panel) = search.panel(size.0, size.1) {
        if panel.contains(point) {
            // Picked on release over the same row, as a button is.
            search.pressed = sidebar_search::row_at(panel, search.result_count(), x, y);
            return true;
        }
    }
    if sidebar_search::clear_rect().contains(point) && !search.query().is_empty() {
        search.clear();
        search.focus = Some(Some(view::SEARCH_FOCUS));
        return true;
    }
    if sidebar_search::field_rect().contains(point) {
        let input = sidebar_search::field_input_rect();
        let already = search.input.state.focused();
        search.input.on_pointer_down(x - input.left, 1, false);
        // A press back in a field that kept its query shows the list again.
        if already && !search.query().trim().is_empty() {
            search.open = true;
        }
        search.focus = Some(Some(view::SEARCH_FOCUS));
        search.touch();
        return true;
    }
    if search.input.state.focused() {
        search.focus = Some(None);
    }
    search.close();
    false
}

impl SettingsApp {
    /// Bring the sheet's surface in line with the pane that put it up: made
    /// when the sheet opens, dropped when it closes, and repainted when what
    /// it shows has changed (`changed`, the pane's own repaint signal, which a
    /// caret blink and every keystroke also raise) or the window was resized.
    fn sync_sheet(&mut self, changed: bool) {
        let Some(view) = current_sheet() else {
            // The lines' pane hangs from the sheet: it goes first.
            self.sheet_rows.borrow_mut().take();
            self.sheet_rows_busy = false;
            if let Some((mut surface, _)) = self.sheet.take() {
                surface.destroy();
                // A field left open in a sheet that is gone has nowhere to go.
                if sheet_field_index(&self.editing).is_some() {
                    cancel_edit(&self.editing);
                }
                if let Some(window) = self.window.as_ref() {
                    window.request_frame();
                }
            }
            return;
        };

        let size = *self.size.lock().unwrap();
        let created = self.sheet.is_none();
        if created {
            let Some(parent) = self.window.as_ref().and_then(Window::wl_surface) else {
                return;
            };
            // Made after the pane's subsurfaces, so it is stacked above them.
            match otto_kit::surfaces::SubsurfaceSurface::new(
                &parent,
                0,
                0,
                size.0 as i32,
                size.1 as i32,
            ) {
                Ok(surface) => {
                    set_empty_input_region(surface.base_surface().wl_surface());
                    self.sheet = Some((surface, size));
                }
                Err(err) => {
                    eprintln!("settings: cannot show the password sheet ({err})");
                    return;
                }
            }
        }
        let Some((surface, drawn)) = self.sheet.as_mut() else {
            return;
        };
        let resized = *drawn != size;
        if resized {
            surface.resize(size.0 as i32, size.1 as i32);
            *drawn = size;
        }
        let sheet_surface = surface.base_surface().wl_surface().clone();
        let dark = current_color_scheme() == ColorScheme::Dark;
        self.sync_sheet_rows(&view, &sheet_surface, size, dark, changed);
        let Some((surface, _)) = self.sheet.as_mut() else {
            return;
        };
        if !(created || resized || changed) {
            return;
        }

        let editing = self.editing.lock().unwrap();
        let editor = editing.as_ref().and_then(|edit| match edit.target {
            EditTarget::Setting(id) if sheet_fields().contains(&id) => Some((id, &edit.input)),
            _ => None,
        });
        let live = otto_kit::components::grouped_table::Live {
            search: editing
                .as_ref()
                .filter(|edit| edit.target == EditTarget::ShortcutSearch)
                .map(|edit| &edit.input),
            field: None,
        };
        let in_pane = self.sheet_rows.borrow().is_some();
        surface.draw(|canvas| {
            sheet::paint(canvas, size.0, size.1, dark, &view, editor, live, in_pane);
        });
        drop(editing);
        // A new subsurface's place is part of the window's state, and only
        // takes effect when the window commits.
        if created {
            if let Some(window) = self.window.as_ref() {
                window.request_frame();
            }
        }
    }

    /// Bring the shortcuts table's lines in line with its sheet: a scroll
    /// pane over the table's detail side, made with the sheet and dropped
    /// with it, stepping every pass as the window's pane does.
    fn sync_sheet_rows(
        &mut self,
        view: &panes::account::SheetView,
        parent: &wl_surface::WlSurface,
        size: (f32, f32),
        dark: bool,
        changed: bool,
    ) {
        let Some(layout) = sheet::table_layout(size.0, size.1, view) else {
            self.sheet_rows.borrow_mut().take();
            self.sheet_rows_busy = false;
            return;
        };
        let mut rows = self.sheet_rows.borrow_mut();
        if rows.is_none() {
            match ScrollPane::new(parent, layout.detail, Axis::Vertical) {
                Ok(pane) => *rows = Some(pane),
                Err(err) => {
                    eprintln!("settings: cannot scroll the shortcuts ({err})");
                    return;
                }
            }
        }
        let Some(pane) = rows.as_mut() else {
            return;
        };
        if keyboard::take_scroll_reset() {
            pane.scroll_to(0.0);
        }
        pane.set_viewport(layout.detail);

        let editing = self.editing.lock().unwrap();
        let field = editing.as_ref().and_then(|edit| match edit.target {
            EditTarget::Setting(id) if keyboard::owns(id) => Some((id, &edit.input)),
            _ => None,
        });
        // A field's caret blinks and its text changes with nothing in the
        // table's own lines saying so.
        if changed && field.is_some() {
            self.sheet_rows_tick = self.sheet_rows_tick.wrapping_add(1);
        }
        let content = SheetRows {
            view,
            size,
            dark,
            field,
            revision: sheet_rows_revision(view, dark, self.sheet_rows_tick),
        };
        let theme = if dark { Theme::dark() } else { Theme::light() };
        self.sheet_rows_busy = pane.update(&content, &theme);
        keyboard::set_offset(pane.offset());
    }

    /// Bring the pane in line with the model: where the viewport is, how tall
    /// the content is, and where the scroll has put it.
    ///
    /// The band is repainted only when a scroll runs off its edge or
    /// `pane_revision` has moved — anything other than a scroll that changes
    /// how the pane looks has to move it.
    fn sync_pane(&mut self) {
        let settings = current_settings(
            &self.selected,
            &self.size,
            &self.toggle_flips,
            &self.editing,
            &self.pressed,
            &self.hovered_preview,
        )
        .with_open_dropdown(*self.open_dropdown.lock().unwrap())
        .with_open_picker(*self.open_picker.lock().unwrap())
        .with_active(self.active.load(std::sync::atomic::Ordering::Relaxed))
        .with_flash(
            self.flash
                .map(|(row, at)| (row, flash_strength(at.elapsed().as_secs_f32()))),
        );

        let mut guard = self.pane.borrow_mut();
        let Some(pane) = guard.as_mut() else {
            return;
        };
        // The pane is transparent: its ground is the window's, painted by
        // `render_chrome`, so a light/dark switch only repaints the rows.
        pane.set_viewport(settings.viewport());
        let content = PaneContent {
            settings: &settings,
            revision: self.pane_revision,
        };
        self.pane_busy = pane.update(&content, &settings.theme);
        let viewport = settings.viewport();
        let pane_surface = pane.surface().clone();
        drop(guard);
        self.sync_title_shade(viewport, &pane_surface);
    }

    /// The title band's shadow, falling onto the pane under it.
    ///
    /// The pane scrolls in subsurfaces over the window, so a shadow the window
    /// painted would be under the rows. It has a surface of its own instead,
    /// stacked over the pane at the top of its viewport, painted once per
    /// width and passing the pointer through. None when there is no band.
    fn sync_title_shade(&mut self, viewport: Rect, pane: &wl_surface::WlSurface) {
        if view::titlebar_h() <= 0.0 {
            if let Some((mut shade, _)) = self.title_shade.take() {
                shade.destroy();
            }
            return;
        }
        let width = viewport.width().max(1.0);
        if self
            .title_shade
            .as_ref()
            .is_some_and(|(_, drawn)| *drawn == width)
        {
            return;
        }
        if self.title_shade.is_none() {
            let Some(parent) = self
                .window
                .as_ref()
                .and_then(|w| w.surface())
                .map(|s| s.wl_surface().clone())
            else {
                return;
            };
            let Ok(shade) = otto_kit::surfaces::SubsurfaceSurface::new(
                &parent,
                viewport.left as i32,
                viewport.top as i32,
                width as i32,
                view::TITLE_SHADE_H as i32,
            ) else {
                return;
            };
            set_empty_input_region(shade.wl_surface());
            shade.place_above(pane);
            self.title_shade = Some((shade, 0.0));
        }
        let Some((shade, drawn)) = self.title_shade.as_mut() else {
            return;
        };
        shade.resize(width as i32, view::TITLE_SHADE_H as i32);
        shade.set_position(viewport.left as i32, viewport.top as i32);
        shade.draw(|canvas| view::draw_title_shade(canvas, width));
        shade.commit_parent();
        *drawn = width;
    }

    fn pane_offset(&self) -> f32 {
        pane_offset(&self.pane)
    }
}

/// Put the sidebar's material colour on the compositor's layer for the
/// window's surface.
///
/// The frost is the compositor's, and so is its tint: the blur samples what is
/// behind the surface and this colour is what tints the result. It has to be
/// re-applied whenever the colour scheme changes, since the layer keeps the
/// colour it was last given.
fn apply_material(window: &Window) {
    window.set_material(view::sidebar_material(
        current_color_scheme() == ColorScheme::Dark,
    ));
}

/// Tell the compositor which part of the window is opaque: the pane's ground,
/// short of the rounded bottom-right corner. The frost is not computed under
/// it, and the scrolling pane's bands above it cost no blur.
fn apply_opaque_region(window: &Window, (width, height): (f32, f32)) {
    let viewport = view::pane_viewport(width.max(view::MIN_W), height.max(view::MIN_H));
    let corner = view::corner();
    window.set_opaque_region(&[
        Rect::from_ltrb(
            viewport.left,
            viewport.top,
            viewport.right,
            viewport.bottom - corner,
        ),
        Rect::from_ltrb(
            viewport.left,
            viewport.bottom - corner,
            viewport.right - corner,
            viewport.bottom,
        ),
    ]);
}

impl SettingsApp {
    /// Declares what Tab moves between, in the order it moves.
    ///
    /// Rebuilt every pass, from the same geometry the sidebar is drawn with, so
    /// a row can never be reachable somewhere it is not painted.
    fn declare_focusables(&self) {
        let Some(surface) = self.window.as_ref().and_then(Window::surface_id) else {
            return;
        };
        let panes = model::panes().len();
        let settings = current_settings(
            &self.selected,
            &self.size,
            &self.toggle_flips,
            &self.editing,
            &self.pressed,
            &self.hovered_preview,
        );
        let offset = self.pane_offset();
        let rows: Vec<(FocusId, Rect)> = settings
            .pane_rows(offset)
            .into_iter()
            .flat_map(|(row, rect)| row_stops(row, rect))
            .map(|stop| (stop.focus, stop.bounds))
            .collect();

        // The sidebar is one stop, not eight: a list is entered with Tab and
        // walked with the arrows, which is what every toolkit does and what the
        // list role tells a screen reader to expect. The pane's controls are
        // separate controls, so each is its own stop.
        let selected = *self.selected.lock().unwrap();
        let sidebar = view::sidebar_item_rect(selected.min(panes.saturating_sub(1)));

        // A sheet is modal: nothing behind it is a stop. With the ring empty
        // the toolkit leaves Tab alone, so it reaches the sheet's own handler,
        // which walks the sheet's fields.
        if current_sheet().is_some() {
            AppContext::with_focus_ring(&surface, |ring| {
                ring.begin();
                ring.end();
            });
            return;
        }

        AppContext::with_focus_ring(&surface, |ring| {
            ring.begin();
            ring.add(view::SEARCH_FOCUS, sidebar_search::field_rect(), true);
            ring.add(view::SIDEBAR_FOCUS, sidebar, true);
            for (id, rect) in &rows {
                ring.add(*id, *rect, true);
            }
            ring.end();
        });
    }

    /// Moves the sidebar's selection, when the sidebar is what the keyboard is
    /// on. Returns whether it took the key.
    fn move_sidebar(&self, delta: isize) -> bool {
        let surface = self.window.as_ref().and_then(Window::surface_id);
        let focused = surface.and_then(|s| AppContext::focused_control(&s));
        if focused != Some(view::SIDEBAR_FOCUS) {
            return false;
        }

        let panes = model::panes().len() as isize;
        let current = *self.selected.lock().unwrap() as isize;
        // Stops at the ends rather than wrapping: a sidebar is a place in a
        // list, and arrowing off the bottom onto the top loses that place.
        let moved = (current + delta).clamp(0, panes - 1) as usize;
        select_pane(self, moved);
        true
    }

    /// Brings a control the keyboard has just moved to into view.
    ///
    /// Only on the pass the focus actually moves: scrolling to it on every pass
    /// would drag the pane back the moment the user scrolled away from a
    /// focused control.
    fn scroll_focus_into_view(&mut self) {
        let Some(surface) = self.window.as_ref().and_then(Window::surface_id) else {
            return;
        };
        let focused = AppContext::focused_control(&surface);
        if focused == self.last_focus {
            return;
        }
        self.last_focus = focused;

        // The ring may have moved onto — or off — a pane row, which is drawn
        // into the scroll subsurfaces rather than the window's own buffer. The
        // window repaints itself on the frame the run loop asked for; the band
        // has to be invalidated by hand.
        mark_pane_dirty(&self.pane_dirty);

        let Some(focused) = focused else { return };

        let settings = current_settings(
            &self.selected,
            &self.size,
            &self.toggle_flips,
            &self.editing,
            &self.pressed,
            &self.hovered_preview,
        );
        let (width, height) = *self.size.lock().unwrap();
        let viewport = view::pane_viewport(width, height);

        let offset = self.pane_offset();
        let Some((_, bounds)) = settings.pane_rows(offset).into_iter().find(|(row, rect)| {
            row_stops(row, *rect)
                .iter()
                .any(|stop| stop.focus == focused)
        }) else {
            return;
        };

        // A margin, so a row does not sit flush against the edge it came in
        // from and read as though it were cut off.
        const MARGIN: f32 = 12.0;
        let moved = if bounds.top - MARGIN < viewport.top {
            offset - (viewport.top - bounds.top + MARGIN)
        } else if bounds.bottom + MARGIN > viewport.bottom {
            offset + (bounds.bottom - viewport.bottom + MARGIN)
        } else {
            return;
        };

        if let Some(pane) = self.pane.borrow_mut().as_mut() {
            pane.view_mut().state.set_offset(moved.max(0.0));
        }
        mark_pane_dirty(&self.pane_dirty);
    }

    /// The pane control the keyboard is on, if it is on one.
    fn focused_row(&self) -> Option<Focused> {
        let surface = self.window.as_ref().and_then(Window::surface_id)?;
        let focused = AppContext::focused_control(&surface)?;

        let settings = current_settings(
            &self.selected,
            &self.size,
            &self.toggle_flips,
            &self.editing,
            &self.pressed,
            &self.hovered_preview,
        );
        let offset = self.pane_offset();
        settings
            .pane_rows(offset)
            .into_iter()
            .find_map(|(row, rect)| {
                let stop = row_stops(row, rect)
                    .into_iter()
                    .find(|stop| stop.focus == focused)?;
                Some(Focused {
                    id: row.id,
                    label: row.label,
                    control: row.control.clone(),
                    button: stop.button,
                    remove: stop.remove.then(|| row.handle()),
                    select_rect: view::row_select_rect(row, rect),
                })
            })
    }

    /// Acts on the focused control the way a click on it would.
    ///
    /// `step` is how far a value control should move: zero for "activate it",
    /// which is all a switch or a button understands.
    fn activate_focused(&self, step: f32) -> bool {
        let Some(focused) = self.focused_row() else {
            return false;
        };

        // The remove button acts as a click on it does, and only on
        // activation: arrows on it have nothing to move.
        if let Some(handle) = focused.remove {
            if step != 0.0 {
                return false;
            }
            let shown_pane = *self.selected.lock().unwrap();
            activate(view::Pressed::RemoveRow(handle), &self.editing, shown_pane);
            return true;
        }

        match focused.control {
            model::Control::Toggle(on) if step == 0.0 => match focused.id {
                Some(id) => {
                    // The knob slides rather than jumping, exactly as it does
                    // for a click — the keyboard is not a second way for a
                    // switch to behave.
                    let mut flips = self.toggle_flips.lock().unwrap();
                    let current = flips
                        .get(id)
                        .map(|flip| flip.fraction())
                        .unwrap_or_else(|| toggle::knob_fraction_for(on));
                    flips.insert(id, toggle::Flip::start(current, !on));
                    drop(flips);
                    apply(id, settings_client::Value::Bool(!on));
                }
                // A switch the compositor does not serve — the Displays
                // pane's. It has no identifier to `apply` and no flip
                // animation either, since the view keys those by identifier:
                // the same path a click on it takes.
                None => panes::displays::toggle(focused.label),
            },
            model::Control::Slider {
                value, min, max, ..
            } if step != 0.0 => {
                let Some(id) = focused.id else {
                    return false;
                };
                // One schema step per press, so the keyboard lands on exactly
                // the values a drag snaps to — a 0.05 s duration moves by
                // 0.05 s. A setting served without a step falls back to a
                // twentieth of the range: fine enough to land on a value,
                // coarse enough to cross the track without holding the key.
                // A stepped slider's value is a stop's index: one press, one
                // stop.
                let increment = if stepped::stops(id).is_some() {
                    1.0
                } else {
                    settings_client::describe(id)
                        .and_then(|desc| desc.step)
                        .filter(|step| *step > 0.0)
                        .map(|step| step as f32)
                        .unwrap_or((max - min) / 20.0)
                };
                let moved = settings_client::snap(id, value + step * increment).clamp(min, max);
                if moved == value {
                    return false;
                }
                apply(id, settings_client::number_for(id, moved));
            }
            // The arrows walk the tabs, stopping at either end.
            model::Control::Tabs { labels, selected } if step != 0.0 => {
                let Some(id) = focused.id else {
                    return false;
                };
                let next = if step < 0.0 {
                    selected.checked_sub(1)
                } else {
                    Some(selected + 1).filter(|next| *next < labels.len())
                };
                let Some(next) = next else {
                    return false;
                };
                panes::sound::select_tab(id, next);
                panes::network::select_tab(id, next);
            }
            model::Control::Button(labels) if step == 0.0 => {
                // The keyboard is on one particular button, so that is the one
                // that is pressed. `Pressed` is keyed the way a click keys it —
                // by the row's handle — so the button draws itself pressed
                // whichever way it was reached.
                let Some(button) = focused.button.or_else(|| labels.first().copied()) else {
                    return false;
                };
                // Keyed by the row's handle, as `view::button_hit` keys a
                // click: the label for most button rows, and the identifier
                // for the Agents pane's, whose labels repeat per agent.
                let shown_pane = *self.selected.lock().unwrap();
                activate(
                    view::Pressed::Button {
                        row: focused.id.unwrap_or(focused.label),
                        button,
                    },
                    &self.editing,
                    shown_pane,
                );
            }
            // A text field takes the keyboard rather than doing something: the
            // press opens an editing session on it, and the next keys are
            // typed into it. Bound or not — an unbound field commits back to
            // the pane that owns it, exactly as a click on it would.
            model::Control::Text(ref current) if step == 0.0 => {
                start_edit(
                    &self.editing,
                    EditTarget::for_row(focused.id, focused.label),
                    current.clone(),
                    // Caret at the end: nothing was pointed at, and the end is
                    // where typing continues from.
                    f32::MAX,
                    widgets::TEXT_W,
                    current_color_scheme() == ColorScheme::Dark,
                );
            }
            // A pop-up opens rather than cycling: every value in it is a
            // separate answer that commits the moment it is picked — a display
            // profile written, a setting sent — so arrowing from one end of
            // the list to the other would commit each value on the way past.
            // The list opens instead, and nothing is chosen until Enter or
            // Space.
            model::Control::Select(ref current) if step == 0.0 => {
                let (Some(id), Some(rect)) = (focused.id, focused.select_rect) else {
                    return false;
                };
                let Some(window) = self.window.as_ref() else {
                    return false;
                };
                close_pickers(&self.pickers, &self.open_picker);
                open_menu(
                    &self.dropdowns,
                    &self.open_dropdown,
                    &self.pane_dirty,
                    window,
                    view::SelectHit {
                        id,
                        rect,
                        current: current.clone(),
                    },
                    // The press that asked for the menu, or — for an assistive
                    // technology, which sends no input event of its own — the
                    // last one there was.
                    AppContext::last_input_serial(),
                    true,
                );
            }
            model::Control::File(_) if step == 0.0 => {
                let Some(id) = focused.id else {
                    return false;
                };
                open_file_picker(id)
            }
            _ => return false,
        }

        mark_pane_dirty(&self.pane_dirty);
        if let Some(window) = self.window.as_ref() {
            window.request_frame();
        }
        true
    }

    /// Whether the keyboard is on the sidebar.
    fn sidebar_focused(&self) -> bool {
        let surface = self.window.as_ref().and_then(Window::surface_id);
        surface.and_then(|s| AppContext::focused_control(&s)) == Some(view::SIDEBAR_FOCUS)
    }

    /// Whether the keyboard is on the search field. The window's focus ring
    /// keeps its place while the window is in the background, so the window
    /// has to hold the keyboard too.
    fn search_focused(&self) -> bool {
        let Some(surface) = self.window.as_ref().and_then(Window::surface_id) else {
            return false;
        };
        AppContext::keyboard_focus().as_ref() == Some(&surface)
            && AppContext::focused_control(&surface) == Some(view::SEARCH_FOCUS)
    }

    /// Move the keyboard to `focus`, or off every control.
    fn focus(&self, focus: Option<FocusId>) {
        if let Some(surface) = self.window.as_ref().and_then(Window::surface_id) {
            AppContext::focus_control(&surface, focus);
        }
    }

    /// Put the keyboard in the search field, with what it already holds
    /// selected so typing replaces it — Ctrl+F, `/`, or a screen reader.
    fn focus_search(&mut self) {
        // The password sheet is modal: the field behind it waits.
        if current_sheet().is_some() {
            return;
        }
        if commit_edit(&self.editing) {
            mark_pane_dirty(&self.pane_dirty);
        }
        {
            let mut search = self.search.lock().unwrap();
            search.input.state.select_all();
            search.touch();
        }
        self.focus(Some(view::SEARCH_FOCUS));
        self.sync_search_focus();
    }

    /// Follow the keyboard onto or off the search field: the caret shows only
    /// while the field has it, the list goes up when it leaves, and coming
    /// back to a field that kept its query finds again.
    fn sync_search_focus(&mut self) {
        let request = self.search.lock().unwrap().focus.take();
        if let Some(focus) = request {
            self.focus(focus);
        }
        let focused = self.search_focused();
        let mut search = self.search.lock().unwrap();
        if search.input.state.focused() == focused {
            return;
        }
        search.input.state.set_focused(focused);
        if !focused {
            search.close();
        } else if !search.query().trim().is_empty() {
            search.refresh(&model::panes());
        }
        search.touch();
        drop(search);
        // However the field got the keyboard — a click, Tab, Ctrl+F — a row
        // being typed into has been answered by it.
        if focused && commit_edit(&self.editing) {
            mark_pane_dirty(&self.pane_dirty);
        }
    }

    /// A key while the search field has the keyboard.
    ///
    /// The arrows walk the list and Enter goes to the selected match; Escape
    /// empties the field, and from an empty one hands the keyboard to the
    /// sidebar below it. Everything else is typing, and finds again.
    fn search_key(&mut self, event: &KeyEvent, serial: u32) {
        use smithay_client_toolkit::seat::keyboard::Keysym;

        let mods = *self.modifiers.lock().unwrap();
        let mut search = self.search.lock().unwrap();
        match event.keysym {
            Keysym::Escape if search.query().is_empty() => {
                drop(search);
                self.focus(Some(view::SIDEBAR_FOCUS));
                self.sync_search_focus();
            }
            Keysym::Escape => search.clear(),
            Keysym::Down | Keysym::KP_Down => {
                if search.open {
                    search.move_selection(1);
                } else if !search.query().trim().is_empty() {
                    search.refresh(&model::panes());
                }
            }
            Keysym::Up | Keysym::KP_Up => {
                search.move_selection(-1);
            }
            Keysym::Return | Keysym::KP_Enter => {
                if search.open {
                    let selected = search.selected;
                    search.choose(selected);
                }
            }
            // Ctrl+F again selects what is there, as it did to get here.
            Keysym::f | Keysym::F if mods.ctrl && !mods.alt && !mods.logo => {
                search.input.state.select_all();
                search.touch();
            }
            keysym => {
                let paste =
                    mods.ctrl && !mods.alt && !mods.logo && matches!(keysym, Keysym::v | Keysym::V);
                let (key, mods) = if paste {
                    let Some(text) = clipboard::text() else {
                        return;
                    };
                    // One line: a search is not a paragraph.
                    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
                    (TextInputKey::Paste(text), KeyMods::default())
                } else {
                    let Some(edit) = text_input::key_for(keysym, event.utf8.as_deref(), mods)
                    else {
                        return;
                    };
                    edit
                };
                match search.input.on_key(key, mods) {
                    TextInputResponse::Changed => search.refresh(&model::panes()),
                    TextInputResponse::Moved => search.touch(),
                    TextInputResponse::Clipboard(text) => {
                        clipboard::set_text(&text, serial);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Go where a search match points: select its pane, scroll its row a
    /// third of the way down the pane, put the keyboard on its control and
    /// light it in the accent. A match on a pane itself selects the pane and
    /// leaves the keyboard on the sidebar, where the arrows carry on from it.
    fn reveal(&mut self, target: sidebar_search::Target) {
        if commit_edit(&self.editing) {
            mark_pane_dirty(&self.pane_dirty);
        }
        select_pane(self, target.pane);
        let Some(handle) = target.row else {
            self.focus(Some(view::SIDEBAR_FOCUS));
            return;
        };

        // The pane has to have taken in its new content — its height, above
        // all — before it can be scrolled through.
        self.sync_pane();
        let settings = current_settings(
            &self.selected,
            &self.size,
            &self.toggle_flips,
            &self.editing,
            &self.pressed,
            &self.hovered_preview,
        );
        let viewport = settings.viewport();
        let offset = self.pane_offset();
        let found = settings
            .pane_rows(offset)
            .into_iter()
            .find(|(row, _)| row.handle() == handle);
        let Some((row, rect)) = found else {
            return;
        };

        // A third of the way down rather than just inside the edge: it is
        // where the eye goes looking, and leaves the rows around it in view.
        let top = rect.top - viewport.top + offset;
        let most = (settings.pane_content_height() - viewport.height()).max(0.0);
        let wanted = (top - viewport.height() / 3.0).clamp(0.0, most);
        if let Some(pane) = self.pane.borrow_mut().as_mut() {
            pane.scroll_to(wanted);
        }

        // On the row's control, as Tab would have put it — so Space flips the
        // switch that was searched for. A row with nothing to operate leaves
        // the keyboard on the sidebar.
        let focus = row_stops(row, rect)
            .first()
            .map(|stop| stop.focus)
            .unwrap_or(view::SIDEBAR_FOCUS);
        self.focus(Some(focus));
        // Already where it should be: nothing for the focus to scroll to.
        self.last_focus = Some(focus);

        self.flash = Some((handle, std::time::Instant::now()));
        mark_pane_dirty(&self.pane_dirty);
        if let Some(window) = self.window.as_ref() {
            window.request_frame();
        }
    }

    /// Bring the list's surface in line with the search: made when the list
    /// drops, gone when it goes up, and repainted when what it shows changed.
    fn sync_search_panel(&mut self) {
        let size = *self.size.lock().unwrap();
        let dark = current_color_scheme() == ColorScheme::Dark;
        let active = self.active.load(std::sync::atomic::Ordering::Relaxed);
        let search = self.search.lock().unwrap();

        if !search.open || current_sheet().is_some() {
            drop(search);
            if let Some((mut surface, _)) = self.search_panel.take() {
                surface.destroy();
                if let Some(window) = self.window.as_ref() {
                    window.request_frame();
                }
            }
            return;
        }

        let created = self.search_panel.is_none();
        if created {
            let Some(parent) = self.window.as_ref().and_then(Window::wl_surface) else {
                return;
            };
            // Made after the pane's subsurfaces, so it is stacked over them.
            match otto_kit::surfaces::SubsurfaceSurface::new(
                &parent,
                0,
                0,
                size.0 as i32,
                size.1 as i32,
            ) {
                Ok(surface) => {
                    set_empty_input_region(surface.base_surface().wl_surface());
                    self.search_panel = Some((surface, ((0.0, 0.0), 0, dark, active)));
                }
                Err(err) => {
                    eprintln!("settings: cannot show the search results ({err})");
                    return;
                }
            }
        }
        let Some((surface, drawn)) = self.search_panel.as_mut() else {
            return;
        };
        let now = (size, search.revision, dark, active);
        if !created && *drawn == now {
            return;
        }
        if drawn.0 != size {
            surface.resize(size.0 as i32, size.1 as i32);
        }
        *drawn = now;

        let mut theme = if dark { Theme::dark() } else { Theme::light() };
        if !active {
            theme.with_muted_accent();
        }
        let icons = &self.search_icons;
        surface.draw(|canvas| {
            canvas.clear(Color::TRANSPARENT);
            sidebar_search::paint_panel(canvas, size, dark, &theme, &search, icons);
        });
        drop(search);
        // A new subsurface's place is part of the window's state, and only
        // takes effect when the window commits.
        if created {
            if let Some(window) = self.window.as_ref() {
                window.request_frame();
            }
        }
    }
}

impl App for SettingsApp {
    fn on_app_ready(&mut self, _ctx: &AppContext) -> Result<(), Box<dyn std::error::Error>> {
        let mut window = Window::new(
            &window_title(*self.selected.lock().unwrap()),
            WINDOW_W as i32,
            WINDOW_H as i32,
        )?;
        window.set_background(Color::TRANSPARENT);
        window.set_min_size(view::MIN_W as u32, view::MIN_H as u32);

        // The window paints its own rounded body, so ask the compositor to
        // clip and round the surface to match.
        // The sidebar is drawn as a translucent material, so ask the
        // compositor to blur what is behind the surface. Whether that request
        // was honoured is not reported back, so the view is told blur is on
        // only when the style object exists at all.
        // `OTTO_SETTINGS_NO_BLUR=1` paints the sidebar flat instead, which is
        // the only way to tell a working blur from a missing one when the
        // backdrop happens to be a flat colour.
        let want_blur = std::env::var("OTTO_SETTINGS_NO_BLUR").is_err();
        if window.surface_style().is_none() {
            eprintln!("settings: no surface style — sidebar cannot be a material");
        }
        if let Some(style) = window.surface_style() {
            style.set_masks_to_bounds(otto_surface_style_v1::ClipMode::Enabled);
            // The pane scrolls in subsurfaces that sit over the window's own
            // buffer, so the window's rounded outline does not contain them:
            // without this the content runs square into the bottom-right
            // corner. Clipping the descendants to the window's style bounds
            // rounds them with it.
            style.set_clip_children(otto_surface_style_v1::ClipMode::Enabled);
            eprintln!("settings: surface style present, blur requested = {want_blur}");
        }
        // The material's colour goes on the compositor's layer, not into the
        // buffer: `BackgroundBlur` blurs what is behind the layer and tints
        // the result with this colour, and the window switches that tint between
        // its translucent and opaque forms as focus comes and goes. A ground
        // painted into the buffer — even a translucent one — would sit on top
        // of all of it, which is why `render_ground` leaves the sidebar to
        // the compositor whenever there is a style to carry it.
        // Asked of the *window* rather than of the style directly: the window
        // re-applies the blend mode on every configure, and the first style
        // request goes out before the surface is mapped — set once on the
        // style alone it reaches a surface the compositor has no window for
        // yet, and the frost never arrives. The window also drops the blur
        // while it is unfocused, so no full-window gaussian runs for a window
        // nobody is looking at. Same path `otto-files` takes.
        apply_material(&window);
        window.set_background_blur(want_blur);
        // The field was made before there was a desktop to ask for its scheme.
        self.search
            .lock()
            .unwrap()
            .restyle(current_color_scheme() == ColorScheme::Dark);

        // Built here, at window setup, and never later: a `DropdownMenu`
        // constructed from inside a pointer handler deadlocks on
        // `AppContext`'s callback list.
        self.dropdowns = Rc::new(
            select_ids()
                .into_iter()
                .map(|id| (id, DropdownMenu::new()))
                .collect(),
        );
        self.pickers = Rc::new(
            color_ids()
                .into_iter()
                .map(|id| (id, ColorPickerPopup::new(swatches_for(id))))
                .collect(),
        );

        // The window surface paints the chrome and nothing else. The pane's
        // content lives in its own subsurfaces, which the compositor crops and
        // scrolls, so a frame of scrolling never reaches this closure.
        let selected = self.selected.clone();
        let size = self.size.clone();
        let controls = self.controls.clone();
        let frosted = self.frosted.clone();
        let active = self.active.clone();
        let search = self.search.clone();
        window.on_draw(move |canvas| {
            let index = *selected.lock().unwrap();
            let (w, h) = *size.lock().unwrap();
            let field = {
                let search = search.lock().unwrap();
                sidebar_search::FieldView {
                    input: search.input.clone(),
                    focused: search.input.state.focused(),
                }
            };
            Settings::new(index, current_color_scheme() == ColorScheme::Dark)
                .with_size(w, h)
                .with_blur(frosted.load(std::sync::atomic::Ordering::Relaxed))
                .with_active(active.load(std::sync::atomic::Ordering::Relaxed))
                .with_controls(*controls.lock().unwrap())
                .with_search_field(Some(field))
                .render_chrome(canvas);
        });

        // The pane's surfaces, parented to the window. They are transparent
        // over the ground the chrome paints, which is also what an overscroll
        // shows, and pass the pointer through to the window.
        let parent = window
            .surface()
            .map(|s| s.wl_surface().clone())
            .ok_or("window has no surface to hang the pane from")?;
        let pane = ScrollPane::new(
            &parent,
            view::pane_viewport(WINDOW_W, WINDOW_H),
            Axis::Vertical,
        )?;
        let window_id = parent.id();
        *self.pane.borrow_mut() = Some(pane);
        apply_opaque_region(&window, *self.size.lock().unwrap());

        // The chrome: the window's resize edges, its titlebar, and the
        // sidebar. Clicking a sidebar row selects that pane. A press over the
        // pane is the pane handler's, further down.
        let selected = self.selected.clone();
        let pane = self.pane.clone();
        let sheet_rows = self.sheet_rows.clone();
        let pane_dirty = self.pane_dirty.clone();
        let size_hit = self.size.clone();
        let controls_hit = self.controls.clone();
        let search_hit = self.search.clone();
        let redraw = window.clone();
        window.on_pointer_event(move |events| {
            let mut needs_redraw = false;
            for event in events {
                let (x, y) = event.position;
                let (x, y) = (x as f32, y as f32);
                match &event.kind {
                    PointerEventKind::Press { serial, .. } => {
                        // The search field, and the list over the pane and
                        // the sidebar alike, before either: the pane's own
                        // handler steps aside for a press on the list.
                        let size = *size_hit.lock().unwrap();
                        if press_search(&search_hit, size, x, y) {
                            needs_redraw = true;
                            continue;
                        }
                        if in_pane(&size_hit, x, y) {
                            continue;
                        }
                        // The window draws its own decoration, so its edges
                        // are its own resize handles too.
                        let (win_w, win_h) = *size_hit.lock().unwrap();
                        if let Some(edge) = resize::edge_at(Rect::from_wh(win_w, win_h), x, y) {
                            if let Some(seat) = AppContext::seat_state().seats().next() {
                                redraw.start_resize(&seat, *serial, edge);
                            }
                            continue;
                        }

                        // The titlebar is the app's own decoration, so moving
                        // and closing the window are the app's job too.
                        if let Some(hit) = view::titlebar_hit(x, y, size_hit.lock().unwrap().0) {
                            match hit {
                                view::TitlebarHit::Control(control) => {
                                    // Arming rather than acting: a control
                                    // fires on release, and only over the dot
                                    // the press landed on.
                                    controls_hit.lock().unwrap().on_press(Some(control));
                                    needs_redraw = true;
                                }
                                view::TitlebarHit::Drag => {
                                    // Dragging moves the window; a double
                                    // click zooms it.
                                    if let Some(seat) = AppContext::seat_state().seats().next() {
                                        redraw.titlebar_press(&seat, *serial, x, y);
                                    }
                                }
                            }
                            continue;
                        }

                        // Everything else the chrome owns is the sidebar,
                        // which is behind the password sheet while it is up.
                        if current_sheet().is_some() {
                            continue;
                        }
                        if let Some(index) = view::pane_at(x, y) {
                            let mut current = selected.lock().unwrap();
                            if *current != index {
                                *current = index;
                                redraw.set_title(&window_title(index));
                                // A different pane has an unrelated content
                                // height, so its old scroll position means
                                // nothing here.
                                if let Some(pane) = pane.borrow_mut().as_mut() {
                                    pane.scroll_to(0.0);
                                }
                                mark_pane_dirty(&pane_dirty);
                                needs_redraw = true;
                            }
                        }
                    }
                    PointerEventKind::Motion { .. } | PointerEventKind::Enter { .. } => {
                        // The match under the pointer is the selected one, as
                        // in the launcher's list.
                        {
                            let (win_w, win_h) = *size_hit.lock().unwrap();
                            let mut search = search_hit.lock().unwrap();
                            let count = search.result_count();
                            if let Some(row) = search
                                .panel(win_w, win_h)
                                .and_then(|panel| sidebar_search::row_at(panel, count, x, y))
                            {
                                search.hover(row);
                            }
                        }
                        // Show which way an edge will move before it is
                        // grabbed; anywhere else is the ordinary pointer.
                        let (win_w, win_h) = *size_hit.lock().unwrap();
                        match resize::edge_at(Rect::from_wh(win_w, win_h), x, y) {
                            Some(edge) => AppContext::set_cursor_shape(edge.cursor()),
                            None => AppContext::set_cursor_shape(CursorShape::Default),
                        }

                        // The traffic lights reveal their glyphs while the
                        // pointer is over the group.
                        let control = view::titlebar_control_at(x, y, win_w);
                        if controls_hit.lock().unwrap().on_motion(control) {
                            needs_redraw = true;
                        }
                    }
                    // A wheel anywhere over the window scrolls the pane; the
                    // pane handler leaves it to this one.
                    // Not while the password sheet is up: the pane behind it
                    // stays where it was.
                    PointerEventKind::Axis { vertical, .. } => {
                        // Not under the list of matches either: it is in
                        // front of the pane, and the wheel is for it.
                        let (win_w, win_h) = *size_hit.lock().unwrap();
                        let over_list = search_hit
                            .lock()
                            .unwrap()
                            .panel(win_w, win_h)
                            .is_some_and(|panel| panel.contains(otto_kit::skia::Point::new(x, y)));
                        if current_sheet().is_none() && !over_list {
                            // Over the sidebar the wheel scrolls its list;
                            // anywhere else, the pane.
                            if x < view::SIDEBAR_W {
                                if view::sidebar_wheel(
                                    vertical.absolute as f32,
                                    vertical.discrete != 0,
                                    vertical.stop,
                                    view::pane_count(),
                                    win_h,
                                ) {
                                    needs_redraw = true;
                                }
                            } else {
                                handle_wheel(&pane, vertical);
                            }
                        } else {
                            // The lines' pane moves itself; nothing repaints.
                            sheet_wheel(&sheet_rows, (win_w, win_h), x, y, vertical);
                        }
                    }
                    PointerEventKind::Release { .. } => {
                        // A match is picked on release over the row it was
                        // pressed on; `on_update` goes to it.
                        {
                            let (win_w, win_h) = *size_hit.lock().unwrap();
                            let mut search = search_hit.lock().unwrap();
                            if let Some(pressed) = search.pressed.take() {
                                let count = search.result_count();
                                let over = search
                                    .panel(win_w, win_h)
                                    .and_then(|panel| sidebar_search::row_at(panel, count, x, y));
                                if over == Some(pressed) {
                                    search.choose(pressed);
                                }
                                needs_redraw = true;
                            }
                        }
                        let win_w = size_hit.lock().unwrap().0;
                        let control = view::titlebar_control_at(x, y, win_w);
                        let fired = {
                            let mut state = controls_hit.lock().unwrap();
                            if state.pressed().is_some() {
                                needs_redraw = true;
                            }
                            state.on_release(control)
                        };
                        match fired {
                            Some(WindowControl::Close) => std::process::exit(0),
                            Some(WindowControl::Minimize) => redraw.minimize(),
                            Some(WindowControl::Zoom) => redraw.toggle_maximized(),
                            None => {}
                        }
                    }
                    PointerEventKind::Leave { .. } => {
                        // The pointer is off the window, so nothing in the bar
                        // is hovered any more — without this the glyphs stay
                        // drawn on a window that was left behind.
                        if controls_hit.lock().unwrap().on_leave() {
                            needs_redraw = true;
                        }
                    }
                }
            }
            if needs_redraw {
                redraw.request_frame();
            }
        });

        // The pane. Its surfaces pass the pointer through, so its events land
        // on the window in window coordinates: this handler takes a press
        // over the pane, and follows motion, release and leave everywhere so
        // a drag that wanders off the pane keeps going.
        let selected = self.selected.clone();
        let pane = self.pane.clone();
        let sheet_rows = self.sheet_rows.clone();
        let dragging = self.dragging.clone();
        let dropdowns = self.dropdowns.clone();
        let open_dropdown = self.open_dropdown.clone();
        let toggle_flips = self.toggle_flips.clone();
        let pickers = self.pickers.clone();
        let open_picker = self.open_picker.clone();
        let pane_dirty = self.pane_dirty.clone();
        let size_hit = self.size.clone();
        let editing_hit = self.editing.clone();
        let pressed_hit = self.pressed.clone();
        let hovered_preview = self.hovered_preview.clone();
        let search_hit = self.search.clone();
        let redraw = window.clone();
        // What a shortcut line's record button asks the compositor to stop
        // answering its own shortcuts for.
        let capture_surface = parent.clone();
        AppContext::register_pointer_callback(move |events| {
            for event in events {
                // Only the window's own events: a popup of ours, or a drag
                // icon, handles its own.
                if event.surface.id() != window_id {
                    continue;
                }
                // Window coordinates, which is what the pane's hit tests take
                // and what the popups anchor against.
                let (x, y) = event.position;
                let (x, y) = (x as f32, y as f32);
                let point = otto_kit::skia::Point::new(x, y);

                match &event.kind {
                    PointerEventKind::Press { serial, .. } => {
                        note_input_serial(*serial);
                        // The list of matches is in front of the pane, and a
                        // press on it is the chrome handler's.
                        let (win_w, win_h) = *size_hit.lock().unwrap();
                        if search_hit
                            .lock()
                            .unwrap()
                            .panel(win_w, win_h)
                            .is_some_and(|panel| panel.contains(point))
                        {
                            continue;
                        }
                        if let Some(menu) = press_sheet(&size_hit, &editing_hit, x, y) {
                            if let Some(rect) = menu {
                                open_action_menu(
                                    &dropdowns,
                                    &pane_dirty,
                                    &redraw,
                                    rect,
                                    event_serial(&event.kind),
                                );
                            }
                            sync_key_capture(&capture_surface);
                            mark_pane_dirty(&pane_dirty);
                            continue;
                        }
                        if !in_pane(&size_hit, x, y) {
                            continue;
                        }
                        // The pane reaches the window's right and bottom
                        // edges, so two of its resize handles are over it.
                        let (win_w, win_h) = *size_hit.lock().unwrap();
                        if let Some(edge) = resize::edge_at(Rect::from_wh(win_w, win_h), x, y) {
                            if let Some(seat) = AppContext::seat_state().seats().next() {
                                redraw.start_resize(&seat, *serial, edge);
                            }
                            continue;
                        }

                        // A press anywhere in the pane catches an in-flight
                        // fling; on the scrollbar it also starts a drag, and
                        // then it is not a press on a control.
                        let on_scrollbar = pane
                            .borrow_mut()
                            .as_mut()
                            .is_some_and(|pane| pane.pointer_down(point));
                        if on_scrollbar {
                            continue;
                        }

                        // A control in the pane. The settings state is rebuilt
                        // here rather than cached because a successful Set
                        // changes what the next one would hit.
                        let offset = pane_offset(&pane);
                        let settings = current_settings(
                            &selected,
                            &size_hit,
                            &toggle_flips,
                            &editing_hit,
                            &pressed_hit,
                            &hovered_preview,
                        );

                        // A press anywhere but on the field being edited is
                        // an answer to it, not an abandonment: commit before
                        // the press does whatever else it does.
                        let same_field = settings
                            .text_hit(x, y, offset)
                            .map(|hit| EditTarget::for_row(hit.id, hit.label))
                            == editing_hit.lock().unwrap().as_ref().map(|edit| edit.target);
                        if !same_field && commit_edit(&editing_hit) {
                            mark_pane_dirty(&pane_dirty);
                        }

                        if let Some(color) = settings.color_hit(x, y, offset) {
                            close_menus_now(&dropdowns, &open_dropdown);
                            open_picker_for(
                                &pickers,
                                &open_picker,
                                &pane_dirty,
                                &redraw,
                                color,
                                event_serial(&event.kind),
                                settings.dark,
                            );
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(press) = settings.list_box_hit(x, y, offset) {
                            // A tick and a pick act at once, and a pick is
                            // where a drag starts; "+" opens its menu at once,
                            // as a pop-up does; "−" and the text button act on
                            // release, like every other push button.
                            match press.hit {
                                view::ListBoxHit::Check(index) => {
                                    panes::startup::list_check(press.row, index);
                                }
                                view::ListBoxHit::Item(index) => {
                                    commit_edit(&editing_hit);
                                    panes::startup::list_pick(press.row, index);
                                }
                                view::ListBoxHit::Add => {
                                    close_pickers(&pickers, &open_picker);
                                    open_menu(
                                        &dropdowns,
                                        &open_dropdown,
                                        &pane_dirty,
                                        &redraw,
                                        view::SelectHit {
                                            id: panes::startup::ADD_MENU_ID,
                                            rect: press.anchor,
                                            current: String::new(),
                                        },
                                        event_serial(&event.kind),
                                        false,
                                    );
                                }
                                hit => {
                                    *pressed_hit.lock().unwrap() = Some(view::Pressed::List {
                                        row: press.row,
                                        hit,
                                    });
                                }
                            }
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(hit) = settings.users_hit(x, y, offset) {
                            // Picking someone in the users list shows them at
                            // once, as the sidebar does; + and − act on
                            // release, like every other push button.
                            if matches!(hit, SelectionListHit::Item(_)) {
                                commit_edit(&editing_hit);
                                panes::account::press_list(hit);
                            } else {
                                *pressed_hit.lock().unwrap() = Some(view::Pressed::User(hit));
                            }
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(id) = settings.row_remove_hit(x, y, offset) {
                            // Acts on release, like every other push button.
                            *pressed_hit.lock().unwrap() = Some(view::Pressed::RemoveRow(id));
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some((row, index)) = settings.tab_hit(x, y, offset) {
                            // A tab is a view of the pane, not a setting: the
                            // pane owning the row switches it and is rebuilt.
                            panes::sound::select_tab(row, index);
                            panes::network::select_tab(row, index);
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(select) = settings.select_hit(x, y, offset) {
                            close_pickers(&pickers, &open_picker);
                            open_menu(
                                &dropdowns,
                                &open_dropdown,
                                &pane_dirty,
                                &redraw,
                                select,
                                event_serial(&event.kind),
                                false,
                            );
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(preview) = settings
                            .preview_hit(x, y, offset)
                            .filter(|preview| preview.remove)
                        {
                            // Acts on release, like every other button — see
                            // `view::Pressed`.
                            *pressed_hit.lock().unwrap() =
                                Some(view::Pressed::RemoveFile(preview.id));
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(position) = settings
                            .preview_hit(x, y, offset)
                            .filter(|preview| preview.id == wallpaper_preview::IMAGE_ID)
                            .and_then(|preview| {
                                let path = match settings_client::value(preview.id) {
                                    Some(settings_client::Value::Text(path)) => path,
                                    _ => return None,
                                };
                                wallpaper_preview::position_at(&path, preview.at)
                            })
                        {
                            // The point clicked on the wallpaper is the one
                            // to keep in view.
                            wallpaper_preview::set_position(position);
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(id) = settings.file_hit(x, y, offset) {
                            *pressed_hit.lock().unwrap() = Some(view::Pressed::Choose(id));
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(index) = settings.screen_hit(x, y, offset) {
                            // The arrangement is a picker: the rows under it
                            // are the settings of whichever screen is chosen
                            // there, so selecting one rebuilds the pane.
                            model::select_output(index);
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(button) = settings.button_hit(x, y, offset) {
                            *pressed_hit.lock().unwrap() = Some(view::Pressed::Button {
                                row: button.row,
                                button: button.button,
                            });
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(label) = settings.unbound_toggle_hit(x, y, offset) {
                            // A switch the compositor does not serve. It has no
                            // identifier to `apply`, and no flip animation
                            // either — the pane it belongs to owns the value.
                            panes::displays::toggle(label);
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(text) = settings.text_hit(x, y, offset) {
                            // Moving between fields commits the one being
                            // left: a click elsewhere is an answer, not an
                            // abandonment.
                            let target = EditTarget::for_row(text.id, text.label);
                            let already = {
                                let current = editing_hit.lock().unwrap();
                                current.as_ref().map(|edit| edit.target) == Some(target)
                            };
                            if already {
                                // A second press in the field already open
                                // moves the caret. Starting over would reload
                                // the row and throw away what has been typed
                                // but not committed.
                                if let Some(edit) = editing_hit.lock().unwrap().as_mut() {
                                    edit.input.on_pointer_down(text.local_x, 1, false);
                                }
                            } else {
                                start_edit(
                                    &editing_hit,
                                    target,
                                    text.current.clone(),
                                    text.local_x,
                                    widgets::TEXT_W,
                                    settings.dark,
                                );
                            }
                            mark_pane_dirty(&pane_dirty);
                        } else if let Some(hit) = settings.hit(x, y, offset) {
                            // A switch slides to its new position rather than
                            // jumping. Started from where the knob is right
                            // now, so a second click part-way through turns
                            // it back from there.
                            if let settings_client::Value::Bool(on) = hit.value {
                                let mut flips = toggle_flips.lock().unwrap();
                                let current = flips
                                    .get(hit.id)
                                    .map(|flip| flip.fraction())
                                    .unwrap_or_else(|| toggle::knob_fraction_for(!on));
                                flips.insert(hit.id, toggle::Flip::start(current, on));
                            }
                            apply_or_preview(hit.id, hit.value, hit.draggable);
                            *dragging.lock().unwrap() = hit.draggable.then(|| hit.id.to_string());
                            mark_pane_dirty(&pane_dirty);
                        }
                    }
                    PointerEventKind::Release { .. } => {
                        if let Some(pane) = pane.borrow_mut().as_mut() {
                            pane.pointer_up();
                        }
                        // A system-wide slider was only previewed while it
                        // moved: it is sent now, once.
                        if let Some(id) = dragging.lock().unwrap().take() {
                            if let Some(value) = settings_client::previewed(&id) {
                                apply(&id, value);
                            }
                        }
                        panes::startup::end_drag();

                        // A button acts here, not on the press — and only if
                        // the pointer is still on the one it went down on. A
                        // press slid off before letting go is taken back,
                        // which is what every other button on the desktop
                        // does and the only reason a pressed state is worth
                        // drawing.
                        // Bound before the body: a lock guard in an `if let`
                        // scrutinee lives as long as the body does, and
                        // `current_settings` takes the same lock.
                        let held = pressed_hit.lock().unwrap().take();
                        if let Some(held) = held {
                            mark_pane_dirty(&pane_dirty);
                            let settings = current_settings(
                                &selected,
                                &size_hit,
                                &toggle_flips,
                                &editing_hit,
                                &pressed_hit,
                                &hovered_preview,
                            );
                            let offset = pane_offset(&pane);
                            if released_on(&settings, held, x, y, offset) {
                                let shown_pane = *selected.lock().unwrap();
                                activate(held, &editing_hit, shown_pane);
                                sync_key_capture(&capture_surface);
                            }
                            redraw.request_frame();
                        }
                    }
                    PointerEventKind::Motion { .. } | PointerEventKind::Enter { .. } => {
                        let (win_w, win_h) = *size_hit.lock().unwrap();
                        let edge = resize::edge_at(Rect::from_wh(win_w, win_h), x, y);

                        // Hovering the scrollbar keeps it up and widens it;
                        // dragging it moves the content.
                        if let Some(pane) = pane.borrow_mut().as_mut() {
                            pane.pointer_motion(point);
                        }
                        if let Some(rows) = sheet_rows.borrow_mut().as_mut() {
                            rows.pointer_motion(point);
                        }

                        // A preview shows its remove button only while the
                        // pointer is on the picture, so the pane repaints when
                        // the pointer moves onto one and when it leaves.
                        {
                            let settings = current_settings(
                                &selected,
                                &size_hit,
                                &toggle_flips,
                                &editing_hit,
                                &pressed_hit,
                                &hovered_preview,
                            );
                            let offset = pane_offset(&pane);
                            // An edge shows which way it moves; a row's remove
                            // button (Forget, Remove, "−") shows the hand, as a
                            // link does; anywhere else the ordinary pointer.
                            AppContext::set_cursor_shape(match edge {
                                Some(edge) => edge.cursor(),
                                None if settings.row_remove_hit(x, y, offset).is_some() => {
                                    CursorShape::Pointer
                                }
                                None => CursorShape::Default,
                            });
                            // The shortcuts table's pills and reset buttons
                            // tint under the pointer.
                            let control = current_sheet().and_then(|view| {
                                let table = view.table.as_ref()?;
                                let layout = sheet::table_layout(win_w, win_h, &view)?;
                                table.control_at(layout.hit(&table.table, x, y)?)
                            });
                            if keyboard::set_hovered(control) {
                                mark_pane_dirty(&pane_dirty);
                                redraw.request_frame();
                            }
                            let over = settings.preview_hit(x, y, offset).map(|preview| preview.id);
                            let mut current = hovered_preview.lock().unwrap();
                            if *current != over {
                                *current = over;
                                drop(current);
                                mark_pane_dirty(&pane_dirty);
                                redraw.request_frame();
                            }
                        }
                        // Sliding off a held button un-presses it, and back
                        // on presses it again, so the highlight always says
                        // what letting go now would do.
                        let held_button = *pressed_hit.lock().unwrap();
                        if let Some(held) = held_button {
                            let settings = current_settings(
                                &selected,
                                &size_hit,
                                &toggle_flips,
                                &editing_hit,
                                &pressed_hit,
                                &hovered_preview,
                            );
                            let offset = pane_offset(&pane);
                            if !released_on(&settings, held, x, y, offset) {
                                *pressed_hit.lock().unwrap() = None;
                                mark_pane_dirty(&pane_dirty);
                                redraw.request_frame();
                            }
                        }

                        // An item held in a list box follows the pointer: it
                        // moves a place each time the pointer crosses into
                        // the next item.
                        if let Some(row) = panes::startup::dragging() {
                            let settings = current_settings(
                                &selected,
                                &size_hit,
                                &toggle_flips,
                                &editing_hit,
                                &pressed_hit,
                                &hovered_preview,
                            );
                            let over = settings.list_box_item_at(row, y, pane_offset(&pane));
                            if let Some(over) = over {
                                panes::startup::drag_over(over);
                            }
                        }

                        let held = dragging.lock().unwrap().clone();
                        if let Some(id) = held {
                            let settings = current_settings(
                                &selected,
                                &size_hit,
                                &toggle_flips,
                                &editing_hit,
                                &pressed_hit,
                                &hovered_preview,
                            );
                            if let Some(value) = settings.drag_value(&id, x) {
                                apply_or_preview(&id, value, true);
                                mark_pane_dirty(&pane_dirty);
                            }
                        }
                    }
                    // The chrome's handler scrolls the pane from anywhere.
                    PointerEventKind::Axis { .. } => {}
                    PointerEventKind::Leave { .. } => {
                        if let Some(pane) = pane.borrow_mut().as_mut() {
                            pane.pointer_leave();
                        }
                        if let Some(rows) = sheet_rows.borrow_mut().as_mut() {
                            rows.pointer_leave();
                        }
                        // The pointer is off the pane, so no preview is
                        // hovered — without this the button stays drawn on a
                        // picture nobody is pointing at.
                        if hovered_preview.lock().unwrap().take().is_some() {
                            mark_pane_dirty(&pane_dirty);
                            redraw.request_frame();
                        }
                        if keyboard::set_hovered(None) {
                            mark_pane_dirty(&pane_dirty);
                            redraw.request_frame();
                        }
                    }
                }
            }
        });

        self.window = Some(window);

        // Publish the window to assistive technologies. Nothing is built until
        // one attaches — see `App::accessibility`.
        if let Some(surface) = self.window.as_ref().and_then(Window::surface_id) {
            AppContext::enable_accessibility(&surface);
        }
        self.declare_focusables();

        Ok(())
    }

    /// The compositor decides the surface's size; the app follows it.
    fn on_configure(
        &mut self,
        _ctx: &AppContext,
        configure: smithay_client_toolkit::shell::xdg::window::WindowConfigure,
        _serial: u32,
    ) {
        let (w, h) = configure.new_size;
        let Some(window) = self.window.as_ref() else {
            return;
        };

        // Activation arrives on a configure, and the window turns its blur on
        // and off with it — so this is where the chrome learns whether there
        // is a frost behind its materials. A configure that changes nothing
        // else still has to repaint the sidebar, which is why this runs before
        // the size early-out below.
        // Whether the window is tiled arrives on a configure too, and the bar
        // it draws follows it: a tile wears the compact bar, or none at all.
        // Its height is what every rectangle in `view` is measured from, so a
        // change here relays out the whole window.
        if view::set_decoration_variant(window.decoration_variant()) {
            mark_pane_dirty(&self.pane_dirty);
            window.request_frame();
        }
        let activated = window.is_activated();
        let frosted = window.background_blur() && activated;
        let mut repaint = self
            .frosted
            .swap(frosted, std::sync::atomic::Ordering::Relaxed)
            != frosted;
        if self
            .active
            .swap(activated, std::sync::atomic::Ordering::Relaxed)
            != activated
        {
            // The pane draws in the accent too — a switch that is on, a
            // slider's fill — so losing focus repaints the band as well as
            // the chrome.
            mark_pane_dirty(&self.pane_dirty);
            repaint = true;
        }
        if repaint {
            window.request_frame();
        }
        // A configure with no size is the compositor letting the client
        // choose, so keep what we have.
        let width = w
            .map(|v| v.get() as f32)
            .unwrap_or(self.size.lock().unwrap().0);
        let height = h
            .map(|v| v.get() as f32)
            .unwrap_or(self.size.lock().unwrap().1);

        // Configures arrive for far more than resizes — activation, tiling
        // state, a bare re-configure with the size we already have — and the
        // compositor sends them steadily while the window is up. Only a size
        // that actually moved changes what the pane looks like, so anything
        // else must not repaint: the band is the expensive thing here, and
        // repainting it on every configure is what the cropped scrolling path
        // exists to avoid.
        let mut size = self.size.lock().unwrap();
        if *size == (width, height) {
            return;
        }
        *size = (width, height);
        drop(size);
        self.search.lock().unwrap().fit(height);
        // A taller window may leave the sidebar scrolled past its end.
        view::set_sidebar_scroll(view::sidebar_scroll(), view::pane_count(), height);

        // The pane's surfaces are placed against the window's size, so they
        // have to be told about the new one and repainted at it.
        apply_opaque_region(window, (width, height));
        mark_pane_dirty(&self.pane_dirty);
        window.request_frame();
    }

    /// Runs once per event loop iteration, on the main thread. This is where
    /// a `Changed` signal that landed on the background listener thread
    /// finally becomes a repaint: the listener only ever touches the
    /// (thread-safe) store and a dirty flag, because `Window` is not `Send`
    /// and cannot be handed to it.
    fn on_update(&mut self, _ctx: &AppContext) {
        self.declare_focusables();
        self.sync_search_focus();
        // A match picked from the list — or named on the command line — is
        // gone to here, where the pane and the focus can be reached.
        let pick = self.search.lock().unwrap().pick.take();
        if let Some(target) = pick.filter(|_| self.window.is_some()) {
            self.reveal(target);
        }
        self.scroll_focus_into_view();

        // The sidebar coasts on the app's clock once the fingers lift.
        let height = self.size.lock().unwrap().1;
        if view::sidebar_tick(view::pane_count(), height) {
            if let Some(window) = &self.window {
                window.request_frame();
            }
        }

        // The Search pane polls the file index only while it is on screen.
        panes::search::set_shown(*self.selected.lock().unwrap() == model::SEARCH_PANE);
        // The Privacy pane reads the permission store when it comes on screen.
        panes::privacy::set_shown(*self.selected.lock().unwrap() == model::PRIVACY_PANE);
        // So does the Notifications pane, for its apps.
        panes::notifications::set_shown(
            *self.selected.lock().unwrap() == model::NOTIFICATIONS_PANE,
        );
        // The Network pane reads NetworkManager when it comes on screen.
        panes::network::set_shown(*self.selected.lock().unwrap() == model::NETWORK_PANE);
        // The Sound pane reads the sound server when it comes on screen.
        panes::sound::set_shown(*self.selected.lock().unwrap() == model::SOUND_PANE);
        // The Agents pane asks systemd about its service only while it is on
        // screen.
        agents::set_shown(*self.selected.lock().unwrap() == model::AGENTS_PANE);
        // So does the Dictation pane about its engines.
        panes::dictation::set_shown(*self.selected.lock().unwrap() == model::DICTATION_PANE);

        // "Command…" from a list box's "+" shows the field a command is typed
        // into, and the keyboard goes straight to it.
        if panes::startup::take_command_request() {
            start_edit(
                &self.editing,
                EditTarget::Setting(panes::startup::ADD_ID),
                String::new(),
                f32::MAX,
                widgets::TEXT_W,
                current_color_scheme() == ColorScheme::Dark,
            );
            mark_pane_dirty(&self.pane_dirty);
        }

        if settings_client::take_dirty()
            | agents::take_service_dirty()
            | panes::search::take_dirty()
            | panes::desk::take_dirty()
            | panes::startup::take_dirty()
            | panes::dictation::take_dirty()
            | panes::account::take_dirty()
        {
            // Values, not chrome: only the pane has to be repainted.
            mark_pane_dirty(&self.pane_dirty);
        }

        // A flip that has landed is dropped rather than left at 1.0: the row
        // then draws from the value itself again, and nothing keeps asking
        // for frames. Dropping the last one still repaints once, so the
        // switch is never left a frame short of its end.
        let flipping = {
            let mut flips = self.toggle_flips.lock().unwrap();
            let before = flips.len();
            flips.retain(|_, flip| flip.is_running());
            !flips.is_empty() || flips.len() != before
        };

        // The caret blinks on the app's clock, so the field being edited gets
        // its phase advanced here and its band repainted with it.
        let blinking = {
            let mut editing = self.editing.lock().unwrap();
            match editing.as_mut() {
                Some(edit) => {
                    let was = edit.input.caret_visible();
                    edit.input.tick(IDLE_TICK.as_secs_f32());
                    was != edit.input.caret_visible()
                }
                None => false,
            }
        };

        // The search field's caret blinks on the same clock. The field is on
        // the window's own surface, which repaints whenever the search moved.
        {
            let mut search = self.search.lock().unwrap();
            if search.input.state.focused() {
                let was = search.input.caret_visible();
                search.input.tick(IDLE_TICK.as_secs_f32());
                if was != search.input.caret_visible() {
                    search.touch();
                }
            }
        }
        // Asked for with the lock let go: the window's draw takes it.
        let revision = self.search.lock().unwrap().revision;
        if revision != self.search_drawn {
            self.search_drawn = revision;
            if let Some(window) = self.window.as_ref() {
                window.request_frame();
            }
        }

        // The row a search went to fades on every pass until it is out, and
        // then once more so it is not left a shade short of gone.
        let flashing = match self.flash {
            Some((_, at)) if flash_strength(at.elapsed().as_secs_f32()) > 0.0 => true,
            Some(_) => {
                self.flash = None;
                true
            }
            None => false,
        };

        let dirty = std::mem::replace(&mut *self.pane_dirty.lock().unwrap(), false);
        // A flip changes what a row looks like, not where the pane is
        // scrolled, so it repaints the band like any other value change.
        let changed = dirty || flipping || blinking || flashing;
        if changed {
            self.pane_revision = self.pane_revision.wrapping_add(1);
        }
        // Scroll momentum, the overscroll bounce and the scrollbar's fade all
        // advance in the pane's update rather than on input, since they keep
        // running after the gesture ends. `idle_timeout` keeps the loop
        // turning while the pane has any of that in hand.
        let animating = self
            .pane
            .borrow()
            .as_ref()
            .is_some_and(ScrollPane::is_animating);
        if changed || animating || self.pane_busy {
            self.sync_pane();
        }
        // The shortcuts sheet's lines step on every pass, as the pane does
        // when it is moving; `sync_sheet` updates them.
        self.sync_sheet(changed);
        self.sync_search_panel();
    }

    /// Modifier state, saved for the key press it belongs to.
    fn on_modifiers(&mut self, _ctx: &AppContext, modifiers: Modifiers) {
        *self.modifiers.lock().unwrap() = KeyMods::from(modifiers);
        // A listening line shows the modifiers held so far.
        if keyboard::recording().is_some() {
            keyboard::set_held(held_modifiers(modifiers));
            mark_pane_dirty(&self.pane_dirty);
            if let Some(window) = self.window.as_ref() {
                window.request_frame();
            }
        }
    }

    /// Keys go to the text field that has the keyboard, if there is one.
    /// Nothing else in the app takes typed input yet.
    fn on_key_event(
        &mut self,
        _ctx: &AppContext,
        event: &KeyEvent,
        state: wl_keyboard::KeyState,
        serial: u32,
    ) {
        use smithay_client_toolkit::seat::keyboard::Keysym;

        if state != wl_keyboard::KeyState::Pressed {
            return;
        }
        note_input_serial(serial);

        // A pop-up is up: the keyboard is on the menu's own surface, and the
        // menu owns every key until it closes. Without this the arrows would
        // walk the pane behind it and Escape would never reach it.
        let open = *self.open_dropdown.lock().unwrap();
        if let Some(id) = open {
            let closed = match self.dropdowns.get(id) {
                Some(menu) => {
                    // Navigation comes off the raw keycode, which is what the
                    // menu's own key table is written against; the text the
                    // key carries is type-ahead, jumping the highlight to the
                    // value being spelled. A chord is nobody's letter, so it
                    // never reaches the buffer.
                    let ctrl = self.modifiers.lock().unwrap().ctrl;
                    if ctrl {
                        menu.handle_key(event.raw_code, state);
                    } else {
                        menu.handle_key_event(event, state);
                    }
                    !menu.is_open()
                }
                None => true,
            };
            if closed {
                *self.open_dropdown.lock().unwrap() = None;
            }
            mark_pane_dirty(&self.pane_dirty);
            if let Some(window) = self.window.as_ref() {
                window.request_frame();
            }
            return;
        }

        // A colour picker is up. Every key reaches this handler whatever
        // surface holds the focus, and the picker has no key table of its own,
        // so without this the arrows would move the slider behind it and
        // Escape would never reach it. It owns every key until it closes —
        // Escape closes it, and nothing else does anything, which is the same
        // bargain the pop-up above strikes and matches the spec's note that a
        // pop-up cannot be operated from the keyboard.
        let picker = *self.open_picker.lock().unwrap();
        if let Some(id) = picker {
            let closed = match self.pickers.get(id) {
                Some(picker) => {
                    if event.keysym == Keysym::Escape {
                        picker.close();
                    }
                    !picker.is_open()
                }
                None => true,
            };
            if closed {
                *self.open_picker.lock().unwrap() = None;
            }
            mark_pane_dirty(&self.pane_dirty);
            if let Some(window) = self.window.as_ref() {
                window.request_frame();
            }
            return;
        }

        // A shortcut recorder is listening: the first key that is not a
        // modifier completes its combination. Escape on its own backs out and
        // Backspace on its own clears it; see `otto_kit::key_combo::record`.
        if keyboard::recording().is_some() {
            let held = held_modifiers(AppContext::current_modifiers());
            // xkb's own name, which is what the compositor parses a trigger's
            // key with. A keysym without one cannot be written down, so the
            // recorder keeps listening.
            let Some(name) = event.keysym.name().map(|n| n.trim_start_matches("XK_")) else {
                return;
            };
            let outcome = otto_kit::key_combo::record(held, name, event.keysym.is_modifier_key());
            if outcome == otto_kit::key_combo::Recorded::Listening {
                return;
            }
            keyboard::finish_recording(outcome);
            stop_recording();
            mark_pane_dirty(&self.pane_dirty);
            if let Some(window) = self.window.as_ref() {
                window.request_frame();
            }
            return;
        }

        // The password sheet is up, and modal: Escape closes it, Tab walks its
        // fields, Enter moves on to the next one or, from the last, changes
        // the password. Anything else is typing for the field that has the
        // keyboard, and nothing reaches the pane behind.
        if current_sheet().is_some() {
            let fields = sheet_fields().len();
            let at = sheet_field_index(&self.editing);
            let back = self.modifiers.lock().unwrap().shift || event.keysym == Keysym::ISO_Left_Tab;
            let handled = match event.keysym {
                Keysym::Escape => {
                    cancel_edit(&self.editing);
                    close_sheet();
                    true
                }
                Keysym::Tab | Keysym::ISO_Left_Tab if fields > 0 => {
                    let next = match at {
                        Some(i) if back => (i + fields - 1) % fields,
                        Some(i) => (i + 1) % fields,
                        None => 0,
                    };
                    focus_sheet_field(&self.editing, *self.size.lock().unwrap(), next);
                    true
                }
                Keysym::Return | Keysym::KP_Enter => {
                    match at {
                        Some(i) if i + 1 < fields => {
                            focus_sheet_field(&self.editing, *self.size.lock().unwrap(), i + 1)
                        }
                        _ => {
                            commit_edit(&self.editing);
                            submit_sheet();
                        }
                    }
                    true
                }
                _ => false,
            };
            if handled {
                mark_pane_dirty(&self.pane_dirty);
                return;
            }
            // Typing goes to a sheet field, or to the table's search.
            let searching = self
                .editing
                .lock()
                .unwrap()
                .as_ref()
                .is_some_and(|edit| edit.target == EditTarget::ShortcutSearch);
            if at.is_none() && !searching {
                return;
            }
        }

        // The search field has the keyboard: it is typed into, and walks its
        // list.
        if self.search_focused() {
            self.search_key(event, serial);
            if let Some(window) = self.window.as_ref() {
                window.request_frame();
            }
            return;
        }

        // Ctrl+F finds a setting from anywhere, a field being typed into
        // included.
        {
            let mods = *self.modifiers.lock().unwrap();
            if mods.ctrl && !mods.alt && !mods.logo && matches!(event.keysym, Keysym::f | Keysym::F)
            {
                self.focus_search();
                if let Some(window) = self.window.as_ref() {
                    window.request_frame();
                }
                return;
            }
        }

        // Nothing is being typed into: the key belongs to whatever the keyboard
        // focus is on — a sidebar row, or a control in the pane it selected.
        if self.editing.lock().unwrap().is_none() {
            match event.keysym {
                // `/` starts a search, as it does on the web: with nothing
                // being typed into it cannot be meant as a character.
                Keysym::slash => {
                    self.focus_search();
                }
                // The sidebar's selection follows the arrows straight away,
                // so moving through it shows each pane rather than needing a
                // press to confirm. Enter has nothing left to do there.
                Keysym::Return | Keysym::KP_Enter | Keysym::space => {
                    if !self.sidebar_focused() {
                        self.activate_focused(0.0);
                    }
                }
                Keysym::Down => {
                    if !self.move_sidebar(1) {
                        self.activate_focused(-1.0);
                    }
                }
                Keysym::Up => {
                    if !self.move_sidebar(-1) {
                        self.activate_focused(1.0);
                    }
                }
                // A slider holds a range, so the arrows walk it.
                Keysym::Left => {
                    self.activate_focused(-1.0);
                }
                Keysym::Right => {
                    self.activate_focused(1.0);
                }
                Keysym::Home => {
                    self.move_sidebar(-(model::panes().len() as isize));
                }
                Keysym::End => {
                    self.move_sidebar(model::panes().len() as isize);
                }
                _ => {}
            }
            return;
        }
        let mods = *self.modifiers.lock().unwrap();

        // Paste has to arrive with the text already read, since the widget
        // owns no clipboard of its own; every other key is one all otto-kit
        // fields share.
        let paste =
            mods.ctrl && !mods.alt && !mods.logo && matches!(event.keysym, Keysym::v | Keysym::V);
        let (key, mods) = if paste {
            let Some(text) = clipboard::text() else {
                return;
            };
            (TextInputKey::Paste(text), KeyMods::default())
        } else {
            let Some(edit) = text_input::key_for(event.keysym, event.utf8.as_deref(), mods) else {
                return;
            };
            edit
        };

        let response = self.editing.lock().unwrap().as_mut().map(|edit| {
            let response = edit.input.on_key(key, mods);
            // The shortcuts table filters as the search is typed.
            if edit.target == EditTarget::ShortcutSearch {
                keyboard::set_query(edit.input.value());
            }
            // The new line's Add and its actions follow each key.
            if let EditTarget::Setting(id) = edit.target {
                if keyboard::owns(id) {
                    keyboard::commit_text(id, edit.input.value());
                }
            }
            response
        });
        match response {
            Some(TextInputResponse::Commit) => {
                commit_edit(&self.editing);
            }
            Some(TextInputResponse::Cancel) => {
                cancel_edit(&self.editing);
            }
            Some(TextInputResponse::Clipboard(text)) => {
                clipboard::set_text(&text, serial);
            }
            Some(TextInputResponse::Ignored) | None => return,
            Some(_) => {}
        }
        mark_pane_dirty(&self.pane_dirty);
        if let Some(window) = self.window.as_ref() {
            window.request_frame();
        }
    }

    /// The keyboard went elsewhere. An edit in flight has no way left to be
    /// answered, so it is dropped rather than left blinking on a window that
    /// no longer has focus.
    fn on_keyboard_leave(&mut self, _ctx: &AppContext, _surface: &wl_surface::WlSurface) {
        // The list of matches goes up with the keyboard and the caret stops
        // blinking; the query stays, for when it comes back.
        self.sync_search_focus();
        // `|` rather than `||`: both have to be dropped.
        if cancel_edit(&self.editing) | stop_recording() {
            mark_pane_dirty(&self.pane_dirty);
            if let Some(window) = self.window.as_ref() {
                window.request_frame();
            }
        }
    }

    /// What a screen reader reads: the window, its sidebar, the pane that is
    /// showing and every control in it.
    ///
    /// Built from the same rows the pane is drawn from, at the scroll position
    /// it is drawn at, so what is announced and what is painted cannot drift
    /// apart. A control that is described is a control the keyboard can reach:
    /// both walk [`row_stops`].
    fn accessibility(&mut self, _ctx: &AppContext, _surface: &ObjectId) -> Option<A11yTree> {
        let selected = *self.selected.lock().unwrap();
        let panes = model::panes();

        let mut tree = A11yTree::new(window_title(selected));

        // The search field, and the list of matches while it is down. The
        // list is walked with the arrows from the field, so it is the
        // selected match a screen reader is told about, not the field.
        let (width, height) = *self.size.lock().unwrap();
        let search_focused = self.search_focused();
        let mut search_focus = None;
        {
            let search = self.search.lock().unwrap();
            let query = search.query().to_string();
            tree.control(
                view::SEARCH_FOCUS,
                sidebar_search::field_rect(),
                Role::TextInput,
                true,
                |node| {
                    node.set_label(otto_kit::t!("a11y-search-settings"));
                    node.set_value(query);
                },
            );
            if let Some(panel) = search.panel(width, height) {
                tree.region(
                    FocusId::new("search-results"),
                    panel,
                    Role::List,
                    otto_kit::t!("a11y-results"),
                    |tree| {
                        for index in 0..search.result_count() {
                            let Some(entry) = search.result(index) else {
                                continue;
                            };
                            let label = match &entry.item.subtitle {
                                Some(place) => format!("{}, {place}", entry.item.title),
                                None => entry.item.title.clone(),
                            };
                            tree.list_row(
                                view::search_result_focus_id(index),
                                sidebar_search::row_rect(panel, index),
                                label,
                                index == search.selected,
                            );
                        }
                    },
                );
                if search_focused && search.result_count() > 0 {
                    search_focus = Some(view::search_result_focus_id(search.selected));
                }
            }
        }

        tree.region(
            FocusId::new("sidebar"),
            Rect::from_xywh(0.0, 0.0, view::SIDEBAR_W, WINDOW_H),
            Role::List,
            otto_kit::t!("a11y-categories"),
            |tree| {
                for (index, pane) in panes.iter().enumerate() {
                    tree.list_row(
                        view::sidebar_focus_id(index),
                        view::sidebar_item_rect(index),
                        pane.name,
                        index == selected,
                    );
                }
            },
        );

        // The pane the sidebar selected, with everything in it that can be
        // reached. Built from the same rows the pane is drawn from, at the
        // scroll position it is drawn at.
        let pane_settings = current_settings(
            &self.selected,
            &self.size,
            &self.toggle_flips,
            &self.editing,
            &self.pressed,
            &self.hovered_preview,
        );
        let offset = self.pane_offset();
        let rows = pane_settings.pane_rows(offset);

        tree.region(
            FocusId::new("pane"),
            Rect::from_ltrb(view::SIDEBAR_W, view::TITLEBAR_H, width, height),
            Role::Group,
            panes
                .get(selected)
                .map(|pane| pane.name)
                .unwrap_or(otto_kit::t!("a11y-settings")),
            |tree| {
                for (row, bounds) in rows {
                    describe_row(tree, row, bounds);
                }
            },
        );

        // The sidebar is one keyboard stop but eight nodes: say which row is
        // current, or a screen reader is told only that the window has focus.
        if self.sidebar_focused() {
            tree.set_focus(view::sidebar_focus_id(selected));
        }
        if let Some(focus) = search_focus {
            tree.set_focus(focus);
        }

        Some(tree)
    }

    /// A screen reader asked for a sidebar row: the same thing a click on it
    /// does.
    fn on_accessibility_action(
        &mut self,
        _ctx: &AppContext,
        _surface: &ObjectId,
        request: &ActionRequest,
    ) {
        // A match in the list: clicked, it is gone to as a pick from the
        // pointer would be.
        let picked = {
            let mut search = self.search.lock().unwrap();
            let index = (0..search.result_count()).find(|index| {
                a11y_node(view::search_result_focus_id(*index)) == request.target_node
            });
            if let (Some(index), Action::Click) = (index, &request.action) {
                search.choose(index);
            }
            index.is_some()
        };
        if picked {
            return;
        }
        if a11y_node(view::SEARCH_FOCUS) == request.target_node {
            if matches!(request.action, Action::Click | Action::Focus) {
                self.focus_search();
            }
            return;
        }

        let index = (0..model::panes().len())
            .find(|index| a11y_node(view::sidebar_focus_id(*index)) == request.target_node);
        if let Some(index) = index {
            if matches!(request.action, Action::Click) {
                select_pane(self, index);
            }
            return;
        }

        // A control in the pane. The focus moves to it first, so acting on it
        // goes through exactly the path a keyboard press would — there is one
        // way for a control to be operated, not two.
        let Some(surface) = self.window.as_ref().and_then(Window::surface_id) else {
            return;
        };
        let settings = current_settings(
            &self.selected,
            &self.size,
            &self.toggle_flips,
            &self.editing,
            &self.pressed,
            &self.hovered_preview,
        );
        let offset = self.pane_offset();
        let target = settings
            .pane_rows(offset)
            .into_iter()
            .find_map(|(row, rect)| {
                row_stops(row, rect)
                    .into_iter()
                    .map(|stop| stop.focus)
                    .find(|focus| a11y_node(*focus) == request.target_node)
            });
        let Some(focus) = target else { return };

        AppContext::focus_control(&surface, Some(focus));

        match request.action {
            Action::Click | Action::Focus => {
                if matches!(request.action, Action::Click) {
                    self.activate_focused(0.0);
                }
            }
            Action::Increment => {
                self.activate_focused(1.0);
            }
            Action::Decrement => {
                self.activate_focused(-1.0);
            }
            _ => {}
        }
    }

    /// The accent or the colour scheme changed. The pane repaints from the
    /// dirty flag, but the sidebar and titlebar live on the window's own
    /// surface, which only repaints when a frame is asked for — so ask.
    fn on_theme_changed(&mut self, _ctx: &AppContext) {
        mark_pane_dirty(&self.pane_dirty);
        self.search
            .lock()
            .unwrap()
            .restyle(current_color_scheme() == ColorScheme::Dark);
        if let Some(window) = self.window.as_ref() {
            // `[tiling] decoration` travels on this channel, and while the
            // window is tiled it decides how tall the bar is.
            view::set_decoration_variant(window.decoration_variant());
            // The frost's tint is on the compositor's layer, which keeps the
            // colour it was last given — hand it the new scheme's material.
            apply_material(window);
            window.request_frame();
        }
    }

    /// A hand laid on the touchpad stops a gliding pane, the way a finger on a
    /// spinning wheel does. Nothing else in the pointer stream says so: a hold
    /// carries no motion and no button.
    fn on_pointer_hold_begin(&mut self, _ctx: &AppContext, _fingers: u32) {
        if let Some(pane) = self.pane.borrow_mut().as_mut() {
            pane.stop();
        }
        mark_pane_dirty(&self.pane_dirty);
    }

    /// While the scroll view is animating the app needs a steady clock, not
    /// just the next input event.
    fn idle_timeout(&self) -> Option<std::time::Duration> {
        // A blinking caret needs one too: nothing else wakes the loop while
        // the user is looking at a field they have stopped typing into.
        let animating = self.pane_busy
            || self.sheet_rows_busy
            || self
                .sheet_rows
                .borrow()
                .as_ref()
                .is_some_and(ScrollPane::is_animating)
            || view::sidebar_scroll_animating()
            || self
                .pane
                .borrow()
                .as_ref()
                .is_some_and(ScrollPane::is_animating)
            || !self.toggle_flips.lock().unwrap().is_empty()
            // A blinking caret needs the same steady clock, and for the same
            // reason: nothing else is going to ask for the next frame.
            || self.editing.lock().unwrap().is_some()
            || self.search.lock().unwrap().input.state.focused()
            // So does a row a search went to, while it fades.
            || self.flash.is_some();
        animating.then_some(IDLE_TICK)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Before anything reads a string, the preview path included: every row
    // label and group heading is looked up as its pane is constructed, and a
    // preview rendered in English would not be a preview of this desktop.
    // Asks the compositor rather than reading LANG, so this app agrees with
    // the setting it is itself showing.
    otto_kit::i18n::init_from_desktop();

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--png") {
        // Flags that take a value; what is left is `[out] [pane]`.
        // `--search <query>` draws the sidebar's field holding it and the
        // list it drops, `--scroll <points>` scrolls the pane, `--filter
        // <text>` types into the shortcuts table's search, and `--shortcuts
        // <state>` stages a table state (see `keyboard::stage_preview`) and
        // `--size <w>x<h>` draws the window at that size.
        const VALUED: [&str; 5] = ["--search", "--scroll", "--filter", "--shortcuts", "--size"];
        let mut options = preview::Options::default();
        let mut plain: Vec<&String> = Vec::new();
        let mut rest = args.iter().skip(1);
        while let Some(arg) = rest.next() {
            if !VALUED.contains(&arg.as_str()) {
                plain.push(arg);
                continue;
            }
            let value = rest.next().cloned();
            match arg.as_str() {
                "--search" => options.query = value,
                "--scroll" => options.scroll = value.and_then(|v| v.parse().ok()).unwrap_or(0.0),
                "--filter" => options.filter = value,
                "--size" => {
                    options.size = value.as_deref().and_then(|v| {
                        let (w, h) = v.split_once('x')?;
                        Some((w.parse().ok()?, h.parse().ok()?))
                    });
                }
                _ => options.shortcuts = value,
            }
        }
        preview::render_to_png(plain.first().copied(), plain.get(1).copied(), &options);
        return Ok(());
    }

    // Populate the settings store before the first frame, so panes draw live
    // values rather than placeholders and then flicker.
    settings_client::connect();
    // Resolved here, once, because the row that shows it is built on the draw
    // path — see `settings_client::resolve_config_path`.
    settings_client::resolve_config_path();
    // Likewise each display's subpixel layout, which the Displays pane shows.
    settings_client::resolve_output_subpixels();
    // The shortcuts the compositor actually loaded, in place of the shipped
    // defaults the pane starts from.
    if let Some(shortcuts) = settings_client::list_shortcuts() {
        keyboard::load(shortcuts);
    }
    if settings_client::is_online() {
        // Only worth watching once there is something to watch — an offline
        // store has no bus connection for a listener to subscribe on.
        settings_client::spawn_change_listener();
    } else {
        eprintln!("settings: showing placeholder values; changes will not be saved");
    }

    // `--pane keyboard` opens on that pane: what the bar's layout menu asks
    // for. Matched by the pane's icon name, its title, or its position.
    let first_pane = args
        .iter()
        .position(|arg| arg == "--pane")
        .and_then(|at| args.get(at + 1))
        .and_then(|query| {
            let panes = model::panes();
            pane_index(
                query,
                &panes
                    .iter()
                    .map(|pane| (pane.icon, pane.name))
                    .collect::<Vec<_>>(),
            )
        })
        .unwrap_or(0);

    // `--setting dock.size` opens on that setting, as if it had been searched
    // for and picked: its pane, scrolled to it, with the keyboard on it.
    // Named by the identifier the configuration file uses, or by the row's
    // label for a row with none.
    let setting = args
        .iter()
        .position(|arg| arg == "--setting")
        .and_then(|at| args.get(at + 1))
        .and_then(|handle| {
            let found = sidebar_search::Search::find(&model::panes(), handle);
            if found.is_none() {
                eprintln!("settings: no setting called {handle}");
            }
            found
        });
    let first_pane = setting.map_or(first_pane, |target| target.pane);
    let mut search = sidebar_search::Search::new(false);
    search.pick = setting;

    AppRunner::new(SettingsApp {
        window: None,
        sheet: None,
        title_shade: None,
        selected: Arc::new(Mutex::new(first_pane)),
        pane: Rc::new(RefCell::new(None)),
        sheet_rows: Rc::new(RefCell::new(None)),
        sheet_rows_busy: false,
        sheet_rows_tick: 0,
        // The pane has never been painted, so the first update has to.
        pane_dirty: Arc::new(Mutex::new(true)),
        pane_revision: 0,
        pane_busy: false,
        dragging: Arc::new(Mutex::new(None)),
        last_focus: None,
        toggle_flips: Arc::new(Mutex::new(HashMap::new())),
        dropdowns: Rc::new(HashMap::new()),
        open_dropdown: Arc::new(Mutex::new(None)),
        pickers: Rc::new(HashMap::new()),
        open_picker: Arc::new(Mutex::new(None)),
        size: Arc::new(Mutex::new((view::WINDOW_W, view::WINDOW_H))),
        controls: Arc::new(Mutex::new(WindowControlsState::new())),
        editing: Arc::new(Mutex::new(None)),
        pressed: Arc::new(Mutex::new(None)),
        hovered_preview: Arc::new(Mutex::new(None)),
        modifiers: Arc::new(Mutex::new(KeyMods::default())),
        frosted: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        active: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        search: Arc::new(Mutex::new(search)),
        search_drawn: 0,
        search_panel: None,
        search_icons: RowIcons::default(),
        flash: None,
    })
    .run()?;
    Ok(())
}

/// The pane `query` names: by icon name ("keyboard"), by title in any case,
/// or by 0-based position.
fn pane_index(query: &str, panes: &[(&str, &str)]) -> Option<usize> {
    panes
        .iter()
        .position(|(icon, name)| *icon == query || name.eq_ignore_ascii_case(query))
        .or_else(|| query.parse::<usize>().ok().filter(|i| *i < panes.len()))
}

#[cfg(test)]
mod pane_arg_tests {
    use super::pane_index;

    #[test]
    fn a_pane_is_found_by_icon_title_or_position() {
        let panes = [("gear", "General"), ("keyboard", "Keyboard")];
        assert_eq!(pane_index("keyboard", &panes), Some(1));
        assert_eq!(pane_index("general", &panes), Some(0));
        assert_eq!(pane_index("1", &panes), Some(1));
        assert_eq!(pane_index("7", &panes), None);
        assert_eq!(pane_index("nope", &panes), None);
    }
}

#[cfg(test)]
mod focus_tests {
    use super::*;
    use model::{Control, Row};

    fn rect() -> Rect {
        Rect::from_xywh(0.0, 0.0, 600.0, 44.0)
    }

    /// The Displays pane is almost entirely unbound on purpose, and the focus
    /// ring used to be derived from `Row::id`: everything but the scale slider
    /// and the two mode pop-ups was unreachable from the keyboard and absent
    /// from the accessible tree. Active, "use as primary" and the position
    /// fields are exactly those rows.
    #[test]
    fn a_row_the_compositor_does_not_serve_is_still_a_keyboard_stop() {
        let row = Row::new("Active", Control::Toggle(true));
        assert!(row.id.is_none(), "the row under test has to be unbound");

        let stops = row_stops(&row, rect());
        assert_eq!(stops.len(), 1);
        assert_eq!(stops[0].focus, view::pane_focus_id("Active"));
    }

    /// An unbound row is keyed by its label, which is what the pane routes it
    /// by everywhere else; a bound one by its identifier.
    #[test]
    fn a_rows_handle_is_its_identifier_or_else_its_label() {
        let unbound = Row::new("X position", Control::Text("0".into()));
        assert_eq!(unbound.handle(), "X position");

        let mut bound = Row::new("Scale", Control::Toggle(false));
        bound.id = Some("screen_scale");
        assert_eq!(bound.handle(), "screen_scale");
    }

    /// A row of buttons is several things to do. The virtual-displays row
    /// carries an Add and a Remove, and stopping only on the row would leave
    /// Remove to the pointer.
    #[test]
    fn every_button_on_a_row_is_its_own_stop() {
        static BUTTONS: &[&str] = &["Add", "Remove"];
        let row = Row::new("Virtual displays", Control::Button(BUTTONS));

        let stops = row_stops(&row, rect());
        assert_eq!(stops.len(), 2);
        assert_eq!(
            stops.iter().map(|stop| stop.button).collect::<Vec<_>>(),
            vec![Some("Add"), Some("Remove")]
        );

        // At the rects the pane draws them at, so the ring cannot be painted
        // anywhere but around the button itself.
        let drawn = view::row_button_rects(&row, rect());
        assert_eq!(
            stops.iter().map(|stop| stop.bounds).collect::<Vec<_>>(),
            drawn
        );
    }

    /// A line of text with nothing to operate is read but not stopped on.
    #[test]
    fn a_static_value_is_not_a_stop() {
        let row = Row::new("No display detected", Control::Value(String::new()));
        assert!(row_stops(&row, rect()).is_empty());
    }

    /// Forget is something to do of its own: a stop after the control it sits
    /// beside, and the only stop on a row whose value is just read — a remote
    /// desktop grant, an input method.
    #[test]
    fn a_named_remove_button_is_a_stop_after_the_control() {
        let mut row = Row::new("Firefox", Control::Toggle(true))
            .removable(true)
            .remove_label("Forget");
        row.id = Some("sender.firefox");
        let stops = row_stops(&row, rect());
        assert_eq!(
            stops.iter().map(|stop| stop.focus).collect::<Vec<_>>(),
            vec![
                view::pane_focus_id("sender.firefox"),
                view::remove_focus_id("sender.firefox")
            ]
        );
        assert!(stops[1].remove);
        assert_eq!(
            Some(stops[1].bounds),
            view::row_remove_button_rect(&row, rect())
        );

        let mut grant = Row::new("Remote", Control::Value(String::new()))
            .removable(true)
            .remove_label("Forget");
        grant.id = Some("grant.remote");
        let stops = row_stops(&grant, rect());
        assert_eq!(stops.len(), 1);
        assert!(stops[0].remove);

        // The "−" stays pointer-only, as it was.
        let plain = Row::new("Folder", Control::Value(String::new())).removable(true);
        assert!(row_stops(&plain, rect()).is_empty());
    }
}
