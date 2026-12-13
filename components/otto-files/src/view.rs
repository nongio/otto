//! Window layout: full-height sidebar, a large header over the content, and
//! the file area — either a list or Miller columns.
//!
//! Geometry lives in the `*_rect` / `*_at` helpers so drawing and hit-testing
//! read the same numbers — the otto-kit convention. Nothing here holds state.

use otto_kit::components::dropdown::{field, DropdownInteraction};
use otto_kit::components::scroll::{ScrollRenderer, ScrollState};
use otto_kit::components::segmented;
use otto_kit::components::selectable_text::{TextRun, TextSelection};
use otto_kit::components::titlebar::{
    DecorationVariant, WindowControl, WindowControls, WindowControlsState, WindowDecoration,
};
use otto_kit::components::{floating_card, nav_pair};
use otto_kit::controls_side::ControlsSide;
use otto_kit::icons;
use otto_kit::prelude::*;
use otto_kit::skia::{ClipOp, Contains, Paint, PathBuilder, Point, RRect};
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};

use crate::model::{self, Column, Entry, Place, SearchScope, SortKey};

const SIDEBAR_ICON_SIZE: f32 = 20.0;
const SIDEBAR_LABEL_STYLE: TextStyle = TextStyle {
    family: "Inter",
    weight: 600,
    size: 15.0,
};

/// The size the window asks for on first map; after that the compositor is in
/// charge and everything draws against the configured size.
pub const WINDOW_W: f32 = 1100.0;
pub const WINDOW_H: f32 = 700.0;
pub const MIN_W: f32 = 640.0;
pub const MIN_H: f32 = 400.0;

/// The kit's floating window radius, or square on a desktop configured without rounded corners —
/// and whatever the tile decoration leaves a tile while the window is tiled:
/// a smaller radius under *minimal*, square under the others, the same
/// answer every other window on the desktop gives.
pub fn corner() -> f32 {
    WindowDecoration::corner_radius_for(
        decoration_variant(),
        WindowDecoration::FLOATING_CORNER_RADIUS,
    )
}

/// The decoration the window being measured or drawn is wearing.
///
/// A tiled window abuts its neighbours, so it follows `[tiling] decoration`
/// (`specs/tiling.md`, *Decorations*) — but the browser's chrome is a header
/// beside a sidebar rather than a bar across the top, so only what a
/// compositor-drawn bar would change changes here: the traffic lights' size,
/// the frame's corners, and under *none*, which draws no bar at all, the
/// sidebar's content moves up into the row the lights leave empty.
static VARIANT: AtomicU8 = AtomicU8::new(0);

/// Record the variant the compositor's last configure implies. Returns
/// whether it changed, so the caller can repaint.
pub fn set_decoration_variant(variant: DecorationVariant) -> bool {
    let code = match variant {
        DecorationVariant::Floating => 0,
        DecorationVariant::Minimal => 1,
        DecorationVariant::Hidden => 2,
        DecorationVariant::Normal => 3,
    };
    VARIANT.swap(code, Ordering::Relaxed) != code
}

fn decoration_variant() -> DecorationVariant {
    match VARIANT.load(Ordering::Relaxed) {
        1 => DecorationVariant::Minimal,
        2 => DecorationVariant::Hidden,
        3 => DecorationVariant::Normal,
        _ => DecorationVariant::Floating,
    }
}

/// Whether the window draws its traffic lights at all: a tile under
/// `decoration = "none"` has no bar, and the browser's lights go with it.
fn controls_shown() -> bool {
    !is_desk() && decoration_variant() != DecorationVariant::Hidden
}

/// The traffic lights at the origin, sized for the decoration the window
/// wears — the one group every placement below starts from.
fn controls_group() -> WindowControls {
    WindowControls::new().with_size(WindowDecoration::control_size_for(decoration_variant()))
}

/// How far the sidebar's content moves up: under a minimal tile, by as much
/// as the lights rise into the compositor's compact strip; with no lights at
/// all, into the row they would have taken. The header stays where it is
/// under every decoration: its control row already sits close to the top
/// edge, beside the compact strip rather than under it.
fn sidebar_lift() -> f32 {
    if !controls_shown() {
        SIDEBAR_LIFT
    } else if decoration_variant() == DecorationVariant::Minimal {
        floating_lights_cy() - WindowDecoration::MINIMAL_HEIGHT / 2.0
    } else {
        0.0
    }
}

/// The centre line the sidebar's content was spaced from: the floating
/// lights', where the kit places them.
fn floating_lights_cy() -> f32 {
    WindowDecoration::sidebar_controls_origin(DecorationVariant::Floating).1
        + WindowDecoration::CONTROL_SIZE / 2.0
}

/// What the sidebar gains when the lights' row is empty. Leaves the heading
/// the same clearance from the top edge that the lights had.
const SIDEBAR_LIFT: f32 = 30.0;

/// How far in from the window's leading edge the lights sit under the
/// decoration the window wears, as every sidebar window places them.
fn controls_inset() -> f32 {
    WindowDecoration::sidebar_controls_origin(decoration_variant()).0
}

/// How far down from the window's top edge the leading lights sit, as every
/// sidebar window places them.
fn controls_top() -> f32 {
    WindowDecoration::sidebar_controls_origin(decoration_variant()).1
}

/// The header's height: [`HEADER_H`], or nothing on the desk.
fn header_base_h() -> f32 {
    if is_desk() {
        return 0.0;
    }
    HEADER_H
}

/// The control row's centre line.
fn control_cy() -> f32 {
    CONTROL_CY
}

/// The trailing controls' centre line: the view switcher, the size slider
/// and the Photos grouping button, a little below the leading row. Beside
/// the bold title the nav pair reads level with it; alone at the far end,
/// the controls look high on the same line.
fn trailing_cy() -> f32 {
    control_cy() + TRAILING_DROP
}
const TRAILING_DROP: f32 = 3.0;

/// The picker toolbar's row.
fn toolbar_cy() -> f32 {
    TOOLBAR_CY
}

/// Full-height sidebar — the header sits beside it, not above.
///
/// Read through [`sidebar_w`] rather than directly: the Trash window has no
/// sidebar, and every piece of geometry in this file starts from where the
/// file area does.
pub const SIDEBAR_W: f32 = 232.0;

/// Which of the shells over this view layer the window is.
///
/// The browser and the picker are both [`Shell::Browser`] as far as the
/// chrome goes — a sidebar, a nav pair and a view switcher, with the picker
/// adding its action row underneath. The Trash window drops all three: it
/// shows one flat listing that cannot be navigated, so arrows pointing at
/// nowhere and a switcher between three views of one directory would be
/// controls that do nothing.
///
/// The desk drops everything else too — the header, the path bar, the
/// window's frame and every ground — and keeps only the icon grid, drawn on a
/// transparent layer surface over the wallpaper. See `specs/desk.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Browser,
    Trash,
    Desk,
}

/// The shell of the window being measured or drawn: a process-wide value
/// rather than a parameter on all forty geometry functions below, each of
/// which starts from where the file area does. A process with several
/// windows puts each one's back before touching it; see
/// `Browser::enter_view` in the app.
static SHELL: AtomicU8 = AtomicU8::new(0);

/// Choose the shell of the window about to be measured or drawn.
pub fn set_shell(shell: Shell) {
    let code = match shell {
        Shell::Browser => 0,
        Shell::Trash => 1,
        Shell::Desk => 2,
    };
    SHELL.store(code, Ordering::Relaxed);
}

pub fn shell() -> Shell {
    match SHELL.load(Ordering::Relaxed) {
        1 => Shell::Trash,
        2 => Shell::Desk,
        _ => Shell::Browser,
    }
}

/// Whether this process is the desk: no chrome at all, only the grid.
pub fn is_desk() -> bool {
    shell() == Shell::Desk
}

/// Where the file area begins.
pub fn sidebar_w() -> f32 {
    match shell() {
        Shell::Browser => SIDEBAR_W,
        Shell::Trash | Shell::Desk => 0.0,
    }
}

/// The Trash window has nowhere to go back to, and one view of one
/// directory, so it carries neither the nav pair nor the switcher — the
/// header's trailing corner holds its two actions instead. The desk has no
/// header to carry them in.
fn nav_hidden() -> bool {
    shell() != Shell::Browser
}

/// Where the desk's panel sits inside its surface and how far its icons stay
/// from the panel's edges. Set from the `[desk]` config before the first
/// frame, and again whenever the config changes; unused by every other shell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeskLayout {
    pub anchor: crate::desk::Anchor,
    pub size: [crate::desk::Extent; 2],
    pub position: Option<[crate::desk::Extent; 2]>,
    /// Points between the panel's edges and the grid.
    pub padding: f32,
}

impl DeskLayout {
    /// The layout `config` asks for.
    pub fn from_config(config: &crate::desk::DeskConfig) -> Self {
        Self {
            anchor: config.anchor,
            size: config.size,
            position: config.position,
            padding: config.padding,
        }
    }
}

/// The whole surface, unpadded: what the desk is until its config is read.
const UNSET_DESK_LAYOUT: DeskLayout = DeskLayout {
    anchor: crate::desk::Anchor::Fill,
    size: [crate::desk::Extent::Percent(100.0); 2],
    position: None,
    padding: 0.0,
};

/// The desk's edit mode, as the view draws it: the panel being dragged, in
/// surface points, and which of the two buttons is held down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeskEdit {
    pub panel: Rect,
    pub pressed: Option<DeskEditButton>,
}

/// The two buttons edit mode shows on the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeskEditButton {
    Cancel,
    Done,
}

static DESK_EDIT: std::sync::RwLock<Option<DeskEdit>> = std::sync::RwLock::new(None);

/// Enter, update or (with `None`) leave the desk's edit mode. While it is on,
/// the panel is the edited rect rather than the configured one, so the grid
/// reflows under the pointer as it drags.
pub fn set_desk_edit(edit: Option<DeskEdit>) {
    if let Ok(mut current) = DESK_EDIT.write() {
        *current = edit;
    }
}

/// The desk's edit mode, while it is on.
pub fn desk_edit() -> Option<DeskEdit> {
    DESK_EDIT.read().ok().and_then(|edit| *edit)
}

/// The desk's layout as last set.
pub fn desk_layout() -> DeskLayout {
    DESK_LAYOUT.read().map(|l| *l).unwrap_or(UNSET_DESK_LAYOUT)
}

static DESK_LAYOUT: std::sync::RwLock<DeskLayout> = std::sync::RwLock::new(UNSET_DESK_LAYOUT);

/// Set the desk's layout — see [`DeskLayout`].
pub fn set_desk_layout(layout: DeskLayout) {
    if let Ok(mut current) = DESK_LAYOUT.write() {
        *current = layout;
    }
}

/// The desk's panel inside a surface `width` × `height` points: what takes
/// the pointer, and what the grid is laid out in once padded.
pub fn desk_panel_rect(width: f32, height: f32) -> Rect {
    if let Some(edit) = desk_edit() {
        return edit.panel;
    }
    let layout = desk_layout();
    crate::desk::panel_rect(layout.anchor, layout.size, layout.position, (width, height))
}

/// Edit mode's two buttons: side by side, centred along the bottom of
/// `panel`, inside it.
pub fn desk_edit_button_rects(panel: Rect) -> [(DeskEditButton, Rect); 2] {
    let y = panel.bottom - DESK_EDIT_INSET - DESK_EDIT_BTN_H;
    let total = DESK_EDIT_BTN_W * 2.0 + DESK_EDIT_GAP;
    let left = (panel.center_x() - total / 2.0).round();
    [
        (
            DeskEditButton::Cancel,
            Rect::from_xywh(left, y, DESK_EDIT_BTN_W, DESK_EDIT_BTN_H),
        ),
        (
            DeskEditButton::Done,
            Rect::from_xywh(
                left + DESK_EDIT_BTN_W + DESK_EDIT_GAP,
                y,
                DESK_EDIT_BTN_W,
                DESK_EDIT_BTN_H,
            ),
        ),
    ]
}

/// Which of edit mode's buttons is at (`x`, `y`), if either.
pub fn desk_edit_button_at(panel: Rect, x: f32, y: f32) -> Option<DeskEditButton> {
    desk_edit_button_rects(panel)
        .into_iter()
        .find(|(_, rect)| rect.contains(Point::new(x, y)))
        .map(|(button, _)| button)
}

/// Edit mode's button size and spacing, in points. Two of them and the gap
/// fit inside [`crate::desk::MIN_PANEL`], so the smallest panel still shows
/// both.
const DESK_EDIT_BTN_W: f32 = 76.0;
const DESK_EDIT_BTN_H: f32 = 28.0;
const DESK_EDIT_GAP: f32 = 8.0;
/// How far the buttons sit above the panel's bottom edge.
const DESK_EDIT_INSET: f32 = 16.0;
/// The side handles are pills lying along the outline: long enough to find,
/// thin enough not to hide the icons under them. Sizes in points.
const DESK_EDIT_PILL_LENGTH: f32 = 36.0;
const DESK_EDIT_PILL_THICKNESS: f32 = 6.0;
/// The corner handles are brackets that follow the outline's rounded corner,
/// drawn as a stroke this thick with arms this long.
const DESK_EDIT_BRACKET_THICKNESS: f32 = 6.0;
const DESK_EDIT_BRACKET_ARM: f32 = 22.0;
/// The outline's corner radius, which the brackets bend round.
const DESK_EDIT_RADIUS: f32 = 12.0;

/// The desk's edit mode over its grid: the panel's rounded outline in the accent with a bracket at each corner and a
/// pill on each side, and the Cancel and Done buttons.
fn draw_desk_edit(canvas: &Canvas, theme: &Theme, surface: Rect, edit: DeskEdit) {
    let panel = edit.panel;
    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    // Inset by half the stroke, so the whole line sits on the panel and none
    // of it is cut off at the edge of the screen.
    paint.set_style(otto_kit::skia::PaintStyle::Stroke);
    paint.set_stroke_width(1.5);
    paint.set_color(accent(theme));
    let outline = panel.with_inset((0.75, 0.75));
    canvas.draw_rrect(
        RRect::new_rect_xy(outline, DESK_EDIT_RADIUS, DESK_EDIT_RADIUS),
        &paint,
    );

    // Each handle is drawn twice: a blurred dark pass for the shadow that
    // lifts it off any wallpaper, then the white shape itself.
    let shadow = |paint: &mut Paint| {
        paint.set_color(Color::from_argb(0x60, 0, 0, 0));
        paint.set_mask_filter(otto_kit::skia::MaskFilter::blur(
            otto_kit::skia::BlurStyle::Normal,
            2.0,
            None,
        ));
    };
    let face = |paint: &mut Paint| {
        paint.set_color(Color::WHITE);
        paint.set_mask_filter(None);
    };

    let inset = DESK_EDIT_BRACKET_THICKNESS / 2.0;
    for (i, (x, y)) in crate::desk::Grip::handles(outline).into_iter().enumerate() {
        if i % 2 == 0 {
            // A corner: which way the arms run from it.
            let sx = if x <= outline.center_x() { 1.0 } else { -1.0 };
            let sy = if y <= outline.center_y() { 1.0 } else { -1.0 };
            // Pulled in to stay on screen when the panel meets an edge.
            let x = x.clamp(surface.left + inset, surface.right - inset);
            let y = y.clamp(surface.top + inset, surface.bottom - inset);
            let r = DESK_EDIT_RADIUS;
            let arm = DESK_EDIT_BRACKET_ARM;
            let mut builder = PathBuilder::new();
            builder.move_to(Point::new(x + sx * arm, y));
            builder.line_to(Point::new(x + sx * r, y));
            builder.quad_to(Point::new(x, y), Point::new(x, y + sy * r));
            builder.line_to(Point::new(x, y + sy * arm));
            let path = builder.detach();
            paint.set_style(otto_kit::skia::PaintStyle::Stroke);
            paint.set_stroke_width(DESK_EDIT_BRACKET_THICKNESS);
            paint.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
            paint.set_stroke_join(otto_kit::skia::paint::Join::Round);
            for pass in [shadow, face] {
                pass(&mut paint);
                canvas.draw_path(&path, &paint);
            }
        } else {
            // A side: the pill lies along it.
            let along_x = i == 1 || i == 5;
            let (w, h) = if along_x {
                (DESK_EDIT_PILL_LENGTH, DESK_EDIT_PILL_THICKNESS)
            } else {
                (DESK_EDIT_PILL_THICKNESS, DESK_EDIT_PILL_LENGTH)
            };
            let x = x.clamp(surface.left + w / 2.0, surface.right - w / 2.0);
            let y = y.clamp(surface.top + h / 2.0, surface.bottom - h / 2.0);
            let pill = Rect::from_xywh(x - w / 2.0, y - h / 2.0, w, h);
            let rrect = RRect::new_rect_xy(pill, w.min(h) / 2.0, w.min(h) / 2.0);
            paint.set_style(otto_kit::skia::PaintStyle::Fill);
            for pass in [shadow, face] {
                pass(&mut paint);
                canvas.draw_rrect(rrect, &paint);
            }
        }
    }
    paint.set_mask_filter(None);

    for (button, rect) in desk_edit_button_rects(panel) {
        let pressed = edit.pressed == Some(button);
        match button {
            DeskEditButton::Cancel => draw_footer_button(
                canvas,
                rect,
                otto_kit::t!("common-cancel"),
                theme.fill_secondary,
                theme.text_primary,
                pressed,
                true,
            ),
            DeskEditButton::Done => draw_footer_button(
                canvas,
                rect,
                otto_kit::t!("files-desk-edit-done"),
                accent(theme),
                Color::WHITE,
                pressed,
                true,
            ),
        }
    }
}

fn desk_padding() -> f32 {
    DESK_LAYOUT.read().map(|l| l.padding).unwrap_or(0.0)
}

/// What a listing with nothing in it says. An empty Trash is a state worth
/// naming — it is the one every user wants to reach — where an empty folder
/// is just a folder.
///
/// A pane that was filled by the desktop's index says something else again
/// when the indexer is off: there is a difference between a folder with
/// nothing in it and a question nothing was able to answer, and the empty pane
/// is where the person is actually looking when they find out.
fn empty_message(f: &Frame) -> &'static str {
    if !f.index_available {
        return otto_kit::t!("files-search-unavailable");
    }
    match shell() {
        Shell::Browser | Shell::Desk => otto_kit::t!("files-folder-empty"),
        Shell::Trash => otto_kit::t!("files-trash-empty"),
    }
}
/// The preview pane's width — a Miller column of its own, sitting right
/// after the last real one and panned into view exactly the way a freshly
/// opened directory column is, rather than docked outside the stack.
pub const PREVIEW_W: f32 = 280.0;
/// The "big header": tall enough for a large title with a subtitle under it,
/// which is what makes the window read as a document rather than a dialog.
pub const HEADER_H: f32 = 74.0;

/// The filter strip's height, when it is open: a field on one line with the
/// air above and below it that keeps it off both the header's hairline and
/// the column names underneath.
pub const SEARCH_BAND_H: f32 = 46.0;

/// Whether the filter strip is open.
///
/// Process-global for the same reason [`otto_kit::controls_side`] is: the
/// strip changes where *everything* below the header sits, and the two dozen
/// geometry functions that answer that question take an area and an index, not
/// a browser. Threading a flag through all of them to say the same thing at
/// every call site would be noise. It holds the strip of the window being
/// measured or drawn, put back with the rest of that window's settings.
#[cfg(not(test))]
static SEARCH_BAND: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

// Per thread under test: every test runs on a thread of its own, and a
// search test opening the strip would otherwise move the listing under a
// test measuring it on another thread.
#[cfg(test)]
thread_local! {
    static SEARCH_BAND: std::sync::atomic::AtomicU32 = const { std::sync::atomic::AtomicU32::new(0) };
}

/// Open or close the strip. Called when Ctrl+F toggles the field, before
/// anything asks where the content starts.
pub fn set_search_band(open: bool) {
    let value = if open { SEARCH_BAND_H as u32 } else { 0 };
    #[cfg(not(test))]
    SEARCH_BAND.store(value, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    SEARCH_BAND.with(|band| band.store(value, std::sync::atomic::Ordering::Relaxed));
}

/// How much room the strip is taking right now — zero while it is closed.
pub fn search_band_h() -> f32 {
    #[cfg(not(test))]
    let value = SEARCH_BAND.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    let value = SEARCH_BAND.with(|band| band.load(std::sync::atomic::Ordering::Relaxed));
    value as f32
}

/// Where the content starts: the header, plus the filter strip when it is
/// open. Everything below the chrome measures from here, so opening the strip
/// pushes the listing down instead of drawing over it.
pub fn header_h() -> f32 {
    header_base_h() + search_band_h()
}

/// The picker's action row along the bottom: filter control on the left,
/// Cancel and the accept button on the right. Zero in the browser, which has
/// no footer at all — see [`Frame::footer`].
pub const FOOTER_H: f32 = 60.0;
/// Column-name strip, list view only.
pub const COLUMNS_H: f32 = 28.0;

/// Rows are tight and abut with no gap, in every view: a listing is scanned
/// rather than read, and the fewer pixels between one name and the next, the
/// more of the directory the eye takes in at once.
pub const ROW_H: f32 = 24.0;
const CONTENT_PAD: f32 = 20.0;
pub const ICON_SIZE: f32 = 20.0;
pub const MILLER_ICON_SIZE: f32 = 18.0;
/// Gap between the icon box and filename in Miller columns.
pub const MILLER_ICON_GAP: f32 = 6.0;
/// Optical centres of the header's two text lines, within `HEADER_H`.
const TITLE_CY: f32 = 25.0;
const SUBTITLE_CY: f32 = 51.0;

/// Where the title line actually sits. The browser keeps it on [`TITLE_CY`],
/// under the window controls and beside the nav pair. The Trash window has
/// neither sidebar nor nav pair, so when the controls are at the leading edge
/// they sit right next to the title with nothing between them — and two
/// things side by side that don't share a centre line read as a mistake — so
/// there the title rides the controls' row instead. With the controls over at
/// the trailing edge nothing is beside the title, and it stays put.
///
/// A minimal tile's lights are centred in a strip too shallow for the title,
/// so there it stops at the row the Trash's actions can take without crowding
/// the top edge, and keeps sharing a line with them.
fn title_cy() -> f32 {
    if shell() == Shell::Trash && otto_kit::controls_side::side() == ControlsSide::Left {
        (controls_top() + controls_group().size / 2.0).max(TRASH_BTN_TOP_MIN + SWITCHER_H / 2.0)
    } else {
        TITLE_CY
    }
}

/// The subtitle keeps its distance below whatever line the title landed on.
fn subtitle_cy() -> f32 {
    title_cy() + (SUBTITLE_CY - TITLE_CY)
}
/// The back/forward pair sits to the left of the title as one split button:
/// a single rounded capsule the width of both halves, divided by a hairline.
const NAV_BTN_H: f32 = nav_pair::HEIGHT;
const NAV_GROUP_W: f32 = nav_pair::WIDTH;
const NAV_RADIUS: f32 = nav_pair::RADIUS;
/// The side of a toolbar button's Solar glyph: the nav arrows, New Folder
/// and the view switcher's segments.
const TOOLBAR_GLYPH: f32 = 16.0;
/// How far the title's own text starts right of the sidebar, once the nav
/// pair and its trailing gap are accounted for. The Trash window has no nav
/// pair, so its title starts hard against the content padding instead.
fn title_x() -> f32 {
    if nav_hidden() {
        // Without a sidebar there is nothing between the title and the
        // window's own edge, so on a desktop that puts its controls there the
        // title has to clear them itself — in the browser the sidebar does it.
        leading_clearance().max(sidebar_w() + CONTENT_PAD)
    } else {
        sidebar_w() + CONTENT_PAD + NAV_GROUP_W + 10.0
    }
}

/// The subtitle's leading edge. In the browser it sits under the nav pair
/// rather than under the title's text, which is what makes the two lines read
/// as one block against the sidebar; with no nav pair there is nothing to sit
/// under, so it lines up with the title.
fn subtitle_x() -> f32 {
    if nav_hidden() {
        title_x()
    } else {
        nav_group_rect().left
    }
}

/// How much of the header's leading edge the traffic lights claim — nothing
/// when the desktop puts them at the trailing edge.
fn leading_clearance() -> f32 {
    match otto_kit::controls_side::side() {
        ControlsSide::Left if controls_shown() => {
            controls_inset() + controls_group().width() + 14.0
        }
        ControlsSide::Left => 0.0,
        ControlsSide::Right => 0.0,
    }
}

/// The picker toolbar's single row, optically centred in the header the way
/// the browser's two text lines are.
pub const TOOLBAR_CY: f32 = 34.0;
/// The location control's width. Wide enough for a deep directory name and
/// narrow enough to leave the switcher its corner.
const LOCATION_W: f32 = 260.0;

/// The picker's location control, centred on the toolbar row.
pub fn location_rect(width: f32) -> Rect {
    let left = ((width - sidebar_w() - LOCATION_W) / 2.0 + sidebar_w())
        .max(sidebar_w() + CONTENT_PAD + NAV_GROUP_W + 16.0);
    Rect::from_ltrb(
        left,
        toolbar_cy() - field::HEIGHT / 2.0,
        left + LOCATION_W,
        toolbar_cy() + field::HEIGHT / 2.0,
    )
}

/// The picker's New Folder button, just after the location control: the
/// folder it makes goes where that control says you are.
pub fn new_folder_rect(width: f32) -> Rect {
    let location = location_rect(width);
    Rect::from_xywh(
        location.right + 8.0,
        toolbar_cy() - NAV_BTN_H / 2.0,
        NEW_FOLDER_W,
        NAV_BTN_H,
    )
}
const NEW_FOLDER_W: f32 = 36.0;

/// What the picker's toolbar row has under `(x, y)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarButton {
    Location,
    NewFolder,
}

pub fn picker_toolbar_at(x: f32, y: f32, width: f32) -> Option<ToolbarButton> {
    let point = Point::new(x, y);
    if location_rect(width).contains(point) {
        Some(ToolbarButton::Location)
    } else if new_folder_rect(width).contains(point) {
        Some(ToolbarButton::NewFolder)
    } else {
        None
    }
}
/// Half the height of the band a click on the subtitle lands in: its line of
/// text with a little slack, so a click just above or below still counts.
const SUBTITLE_HIT_HALF_H: f32 = 10.0;

/// The subtitle's line, as a click target: from where its text starts to the
/// view switcher. Only an indexer notice there takes a click, which opens the
/// indexer's settings.
pub fn index_notice_rect(width: f32) -> Rect {
    let left = subtitle_x();
    Rect::from_ltrb(
        left,
        subtitle_cy() - SUBTITLE_HIT_HALF_H,
        (switcher_rect(width).left - 16.0).max(left + 80.0),
        subtitle_cy() + SUBTITLE_HIT_HALF_H,
    )
}

/// The path entry's field, in place of the header title.
///
/// It starts where the title's text does and runs to the view switcher, so
/// the field reads as the title line turned editable rather than as a box
/// dropped on top of it — which is the whole point of Ctrl+L: you are
/// editing where you are, not answering a question about it.
pub fn path_field_rect(width: f32) -> Rect {
    let left = title_x() - 8.0;
    Rect::from_ltrb(
        left,
        title_cy() - PATH_FIELD_H / 2.0,
        (switcher_rect(width).left - 16.0).max(left + 80.0),
        title_cy() + PATH_FIELD_H / 2.0,
    )
}

/// Tall enough for the title-sized text the field replaces.
const PATH_FIELD_H: f32 = 32.0;

/// The filter strip: a band the full width of the content, between the header
/// and whatever the content starts with.
///
/// Not in the header. A field up there reads as a property of the window; down
/// here, directly over the rows and sharing their left margin, it reads as
/// *filtering these rows* — and there is room beside it for the scope, which
/// there was not. It exists only while the search is open, so the listing is
/// back at [`HEADER_H`] the moment Escape closes it.
pub fn search_band_rect(width: f32) -> Rect {
    Rect::from_ltrb(
        sidebar_w(),
        header_base_h(),
        width,
        header_base_h() + SEARCH_BAND_H,
    )
}

/// The field itself: everything in the strip the scope chips do not take.
pub fn search_field_rect(width: f32) -> Rect {
    let band = search_band_rect(width);
    let right = band.right - CONTENT_PAD - controls_clearance();
    let chips = search_scope_rects(width);
    let chip_edge = chips[0].left - SEARCH_CHIP_GAP * 2.0;
    Rect::from_ltrb(
        band.left + CONTENT_PAD,
        band.center_y() - SEARCH_FIELD_H / 2.0,
        chip_edge.min(right),
        band.center_y() + SEARCH_FIELD_H / 2.0,
    )
}

/// The two scope pills on the strip's trailing edge, in [`SearchScope`] order:
/// this folder, then everywhere.
pub fn search_scope_rects(width: f32) -> [Rect; 2] {
    let band = search_band_rect(width);
    let right = band.right - CONTENT_PAD - controls_clearance();
    let cy = band.center_y();
    let everywhere = Rect::from_ltrb(
        right - SEARCH_CHIP_EVERYWHERE_W,
        cy - SEARCH_CHIP_H / 2.0,
        right,
        cy + SEARCH_CHIP_H / 2.0,
    );
    let folder = Rect::from_ltrb(
        everywhere.left - SEARCH_CHIP_GAP - SEARCH_CHIP_FOLDER_W,
        everywhere.top,
        everywhere.left - SEARCH_CHIP_GAP,
        everywhere.bottom,
    );
    [folder, everywhere]
}

/// What you type reads at the size of the rows it is filtering. The strip
/// sits directly over the listing, and a query in smaller type than its own
/// results looks like a caption rather than the thing you are writing.
const SEARCH_TEXT_STYLE: TextStyle = styles::BODY;

/// Tall enough for [`SEARCH_TEXT_STYLE`] with air around it, and a bigger
/// target to click into than the header capsule this replaced.
const SEARCH_FIELD_H: f32 = 30.0;
/// How far the text starts inside the field, leaving room for the magnifier.
pub const SEARCH_TEXT_INSET: f32 = 28.0;
/// The placeholder alone clears the caret by this much — see the call site.
const SEARCH_PLACEHOLDER_NUDGE: f32 = 2.0;
/// The scope pills. One fixed width for both, rather than measured ones: the
/// field's right edge should not jitter as the labels change language, and two
/// pills of different widths beside each other read as two different controls.
/// Sized for the longest translation of either label — Spanish's "En todas
/// partes" at fifteen characters — since a clipped scope is worse than air.
const SEARCH_CHIP_H: f32 = 22.0;
const SEARCH_CHIP_GAP: f32 = 6.0;
const SEARCH_CHIP_FOLDER_W: f32 = 112.0;
const SEARCH_CHIP_EVERYWHERE_W: f32 = 112.0;

/// The width a Miller pane opens at. Each pane's divider resizes that pane
/// alone; see [`MillerWidths`].
pub const MILLER_W: f32 = 260.0;
/// Miller panes cannot be dragged narrower than this.
pub const MILLER_MIN_W: f32 = 140.0;
/// Miller panes cannot be dragged or fitted wider than this.
pub const MILLER_MAX_W: f32 = 520.0;

/// The width of each pane in the Miller stack, by depth.
///
/// Every pane keeps its own width: dragging one divider resizes the pane to
/// its left and shifts the ones after it without resizing them. A depth past
/// the end of the list is at [`MILLER_W`], which is also what
/// [`MillerWidths::default`] gives every pane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MillerWidths(Vec<f32>);

impl MillerWidths {
    /// The widths of the panes from depth 0 on.
    pub fn new(widths: impl IntoIterator<Item = f32>) -> Self {
        Self(widths.into_iter().collect())
    }

    /// Pane `depth`'s width.
    pub fn width(&self, depth: usize) -> f32 {
        self.0.get(depth).copied().unwrap_or(MILLER_W)
    }

    /// How far pane `depth`'s left edge sits from the start of the stack:
    /// the widths of every pane before it.
    pub fn left(&self, depth: usize) -> f32 {
        (0..depth).map(|d| self.width(d)).sum()
    }
}

/// How close the pointer must be to a column boundary to grab it.
const COLUMN_GRAB: f32 = 4.0;
/// The column the listing is sorted by is named a step heavier than the rest.
const SORTED_COLUMN_STYLE: otto_kit::typography::TextStyle = otto_kit::typography::TextStyle {
    weight: 700,
    ..styles::SUBHEADLINE_EMPHASIZED
};
/// How far before a column's text its divider stands.
const COLUMN_DIVIDER_GAP: f32 = 8.0;
/// The divider's height, centred in the strip.
const COLUMN_DIVIDER_H: f32 = 12.0;
/// Column widths cannot be dragged below this — thinner and a header label
/// no longer fits.
pub const COLUMN_MIN_W: f32 = 48.0;

/// The list view's Size/Kind/Modified column widths — Name is not stored: it
/// is whatever is left between the sidebar and wherever Size starts, so it
/// grows and shrinks with the window the way Finder's does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ListColumnWidths {
    pub size: f32,
    pub kind: f32,
    pub modified: f32,
}

impl Default for ListColumnWidths {
    fn default() -> Self {
        Self {
            size: 90.0,
            // The Trash's third column holds a path, not a one-word kind, so
            // it starts twice as wide. It is still draggable from there.
            kind: match shell() {
                Shell::Browser | Shell::Desk => 110.0,
                Shell::Trash => 230.0,
            },
            modified: 150.0,
        }
    }
}

/// Which divider between two list-view columns the pointer is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnBoundary {
    /// Between Name and Size — dragging it resizes Size (Name absorbs the
    /// rest, being unstored).
    Size,
    /// Between Size and Kind — dragging it resizes Kind (Size keeps its own
    /// width and slides with the boundary; Name absorbs the difference).
    Kind,
    /// Between Kind and Modified — dragging it resizes Modified the same way.
    Modified,
}
/// Gap between a Miller pane's top edge and its first row, so the row does not
/// touch the header hairline.
pub const MILLER_ROW_INSET: f32 = 8.0;

/// Icon grid metrics. Kept together and public because this geometry is the
/// reusable part: a desktop surface lays out the same cells against its own
/// rect, with no file-manager chrome around them.
///
/// The icon's size is the one thing about a cell that can change: the desk
/// takes it from `[desk] icon_size`. The cell grows and shrinks with the icon
/// by the same amount on both axes, which keeps the label's width and the air
/// around the icon what they are at the default size.
pub const DEFAULT_GRID_ICON: f32 = 64.0;
/// A cell's size at [`DEFAULT_GRID_ICON`].
const DEFAULT_CELL_W: f32 = 112.0;
const DEFAULT_CELL_H: f32 = 120.0;

/// The grid icon's size in points, as the bits of an `f32`; see
/// [`set_grid_icon`]. Process-wide for the same reason [`SHELL`] is.
#[cfg(not(test))]
static GRID_ICON_BITS: AtomicU32 = AtomicU32::new(DEFAULT_GRID_ICON.to_bits());

// Per thread under test, like the search band: a test sizing the icons must
// not move the grid under another test measuring it on another thread.
#[cfg(test)]
thread_local! {
    static GRID_ICON_BITS: AtomicU32 = const { AtomicU32::new(DEFAULT_GRID_ICON.to_bits()) };
}

/// Change the grid icon's size: the desk sets it once from its config, and
/// the browser's icon view from its size slider.
pub fn set_grid_icon(points: f32) {
    #[cfg(not(test))]
    GRID_ICON_BITS.store(points.to_bits(), Ordering::Relaxed);
    #[cfg(test)]
    GRID_ICON_BITS.with(|bits| bits.store(points.to_bits(), Ordering::Relaxed));
}

/// The grid icon's size, in points.
pub fn grid_icon() -> f32 {
    #[cfg(not(test))]
    let bits = GRID_ICON_BITS.load(Ordering::Relaxed);
    #[cfg(test)]
    let bits = GRID_ICON_BITS.with(|bits| bits.load(Ordering::Relaxed));
    f32::from_bits(bits)
}

/// A grid cell's width, in points.
pub fn cell_w() -> f32 {
    DEFAULT_CELL_W + grid_icon() - DEFAULT_GRID_ICON
}

/// A grid cell's height, in points.
pub fn cell_h() -> f32 {
    DEFAULT_CELL_H + grid_icon() - DEFAULT_GRID_ICON
}
const GRID_PAD: f32 = 14.0;
/// The icon size slider's range in the icon view, and how far one Ctrl+= or
/// Ctrl+- moves it. The default is [`DEFAULT_GRID_ICON`].
pub const GRID_ICON_MIN: f32 = 32.0;
pub const GRID_ICON_MAX: f32 = 256.0;
pub const GRID_ICON_STEP: f32 = 16.0;

/// How many characters of a name fit on one line of a cell's caption: 13 in
/// a default cell, more as the cell widens, fewer as it narrows. The type
/// stays the same size either way — only the room for it changes.
fn grid_label_chars(cell: Rect) -> usize {
    ((13.0 * cell.width() / DEFAULT_CELL_W).floor() as usize).max(7)
}
/// The space between the icon's selection rectangle and the caption's pill.
/// Small, so the two still read as one highlight, but apart.
const GRID_LABEL_SPACING: f32 = 2.0;
/// Space between the bottom of the icon and the optical centre of the
/// caption's first line: the icon's selection inset, the spacing, then the
/// pill's own inset above the text.
const GRID_LABEL_GAP: f32 = GRID_ICON_INSET + GRID_LABEL_SPACING + GRID_LABEL_INSET;
/// Baseline-to-baseline distance between the caption's two lines.
const GRID_LABEL_LINE: f32 = 17.0;
/// Padding above and below the caption inside its selection pill. The pill is
/// built out from the line centres, so the text sits optically centred in it.
const GRID_LABEL_INSET: f32 = 8.0;
/// The caption's type. One point larger than a callout, matching the name in
/// a list row: the grid caption is the file's name, the same as that one, and
/// a smaller one read as a footnote against it. Shared with the drag image,
/// which is a copy of the cell and has to stay one.
fn grid_label_style() -> TextStyle {
    // On the desk the white caption sits on a busy wallpaper and needs the
    // extra weight; in a window, on a flat pane, medium reads clearly
    // without every name shouting.
    if is_desk() {
        styles::BODY_EMPHASIZED
    } else {
        styles::BODY_MEDIUM
    }
}
/// How far the icon's selection rectangle stands off the icon itself. Small,
/// so the highlight reads as belonging to the icon rather than to the cell.
const GRID_ICON_INSET: f32 = 4.0;

/// The selection rectangle behind a grid icon, given its cell and the top of
/// the icon inside it. Public because a desktop surface draws the same
/// highlight against its own cells.
pub fn grid_icon_highlight_rect(cell: Rect, icon_top: f32) -> Rect {
    let icon = grid_icon();
    Rect::from_xywh(
        cell.center_x() - icon / 2.0 - GRID_ICON_INSET,
        icon_top - GRID_ICON_INSET,
        icon + GRID_ICON_INSET * 2.0,
        icon + GRID_ICON_INSET * 2.0,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    List,
    Columns,
    Grid,
    /// Pictures at their own proportions in justified rows, under a heading
    /// per day.
    Photos,
}

// ---------------------------------------------------------------------------
// Geometry
// ---------------------------------------------------------------------------

/// The file area: right of the sidebar, below the header (and the column strip
/// in list view).
pub fn content_viewport(width: f32, height: f32, mode: ViewMode) -> Rect {
    // The desk's panel is the file area, less the padding that keeps the
    // icons off its edges.
    if is_desk() {
        let panel = desk_panel_rect(width, height);
        let pad = desk_padding()
            .min(panel.width() / 2.0)
            .min(panel.height() / 2.0);
        return panel.with_inset((pad, pad));
    }
    let top = match mode {
        ViewMode::List => header_h() + COLUMNS_H,
        ViewMode::Columns | ViewMode::Grid | ViewMode::Photos => header_h(),
    };
    Rect::from_ltrb(sidebar_w(), top, width, height)
}

// --- Icon grid geometry -----------------------------------------------------
//
// These functions know nothing about the browser: give them an area and a cell
// index and they answer where it goes. That is what makes the grid reusable for
// a desktop surface, which has the same cells and none of the chrome. They are
// the shape `icon_grid` takes when it moves into otto-kit.
//
// Each has a `_in` form taking [`GridSections`], which breaks the lattice into
// runs opened by a heading, and a bare form that is the `_in` form over
// [`GridSections::FLAT`]. One implementation, two arities: a plain directory
// listing is the sectioned grid with a single unheaded section, so the two
// cannot drift apart.

use otto_kit::components::scroll::{GridLayout, GridSection as KitGridSection, RowLayout};
use otto_kit::skia::Size;

/// The height of a section heading, including the air above and below it.
pub const GRID_HEADER_H: f32 = 34.0;

/// One heading and the run of cells beneath it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridSection {
    /// `None` for a section that draws no heading — which is how an ordinary
    /// directory listing is expressed.
    pub header: Option<String>,
    /// Index of this section's first entry in the pane's visible order.
    pub first: usize,
    pub count: usize,
}

/// How the icon grid is broken up vertically.
///
/// No sections means one plain lattice over the whole listing, which is every
/// directory. The Recent place fills it with one section per day-bucket.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GridSections {
    pub sections: Vec<GridSection>,
    /// The desk's free placement: each entry's slot on the lattice, rather
    /// than the slot of its own index. `None` everywhere else.
    pub slots: Option<std::sync::Arc<GridSlots>>,
}

/// Which slot of a flat grid each entry sits on, for a grid whose icons are
/// placed rather than filled in order — the desk's `arrange = "free"`.
///
/// Slots may be left empty between entries, and several entries may share
/// one: the desk's overflow tile is one slot holding every entry after the
/// first in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GridSlots {
    /// The slot of each entry, by its index in the listing.
    of: Vec<usize>,
    /// The first entry on each occupied slot.
    at: std::collections::HashMap<usize, usize>,
}

impl GridSlots {
    /// The map with entry `i` on slot `of[i]`.
    pub fn new(of: Vec<usize>) -> Self {
        let mut at = std::collections::HashMap::with_capacity(of.len());
        for (index, slot) in of.iter().enumerate() {
            at.entry(*slot).or_insert(index);
        }
        Self { of, at }
    }

    /// Entry `index`'s slot, if the map has the entry.
    pub fn slot(&self, index: usize) -> Option<usize> {
        self.of.get(index).copied()
    }

    /// The entry on `slot`, if any.
    pub fn entry(&self, slot: usize) -> Option<usize> {
        self.at.get(&slot).copied()
    }

    /// One past the last slot any entry sits on: how many slots the grid
    /// has to lay out.
    pub fn extent(&self) -> usize {
        self.of.iter().max().map_or(0, |last| last + 1)
    }
}

impl GridSections {
    /// The unsectioned grid: what every directory listing uses.
    pub const FLAT: &'static GridSections = &GridSections {
        sections: Vec::new(),
        slots: None,
    };

    /// Whether the grid has no sections: no headings break it up.
    pub fn is_flat(&self) -> bool {
        self.sections.is_empty()
    }

    /// Entry `index`'s cell in content coordinates, `width` across: its own
    /// slot, or the one the free placement gives it.
    fn cell_rect(&self, index: usize, width: f32) -> Rect {
        match &self.slots {
            Some(slots) => match slots.slot(index) {
                Some(slot) => self.layout(usize::MAX).cell_rect(slot, width),
                None => Rect::new_empty(),
            },
            None => self.layout(usize::MAX).cell_rect(index, width),
        }
    }

    /// The grid's geometry in content coordinates, over `count` cells: the
    /// kit's layout, which everything below maps into the file area. The
    /// headings' text stays here; the layout only needs to know which
    /// sections have one.
    fn layout(&self, count: usize) -> GridLayout {
        GridLayout::new(Size::new(cell_w(), cell_h()), count)
            .with_pad(GRID_PAD)
            .with_sections(
                GRID_HEADER_H,
                self.sections
                    .iter()
                    .map(|section| KitGridSection {
                        first: section.first,
                        count: section.count,
                        headed: section.header.is_some(),
                    })
                    .collect(),
            )
    }
}

/// How much of a cell has to fit past the last whole column before the grid
/// takes that column too, cut off at the window's edge, and scrolls sideways
/// to show the rest. Under it the room is left as margin.
const GRID_PARTIAL_COLUMN: f32 = 0.4;

/// How wide the icon grid is laid out for a file area `visible` wide: as wide
/// as the area while the columns fit, or wide enough for one more column when
/// [`GRID_PARTIAL_COLUMN`] of it fits, which the grid pans sideways to show.
/// The desk never pans and is always its panel's width.
pub fn grid_content_width(visible: f32) -> f32 {
    if is_desk() {
        return visible;
    }
    let cell = cell_w();
    let room = visible - GRID_PAD * 2.0;
    let whole = (room / cell).floor().max(1.0);
    if room - whole * cell >= cell * GRID_PARTIAL_COLUMN {
        GRID_PAD * 2.0 + (whole + 1.0) * cell
    } else {
        visible
    }
}

/// The icon grid in window coordinates: [`grid_content_width`] wide, slid
/// left by the pan. Wider than the file area when the last column only partly
/// fits; what can be seen of it is still [`content_viewport`].
pub fn grid_area(width: f32, height: f32, pan: f32) -> Rect {
    let shown = content_viewport(width, height, ViewMode::Grid);
    let left = shown.left - pan;
    Rect::from_ltrb(
        left,
        shown.top,
        left + grid_content_width(shown.width()),
        shown.bottom,
    )
}

/// How many cells fit across `area`. Never zero, so a very narrow window
/// degrades to one column rather than dividing by it.
pub fn grid_columns(area: Rect) -> usize {
    grid_columns_in(area, GridSections::FLAT)
}

/// [`grid_columns`] for a grid of its own size.
pub fn grid_columns_in(area: Rect, sections: &GridSections) -> usize {
    sections.layout(0).columns(area.width())
}

/// The cell rect for `index`, in `area`, scrolled by `scroll`.
pub fn grid_cell_rect(area: Rect, index: usize, scroll: f32) -> Rect {
    grid_cell_rect_in(area, GridSections::FLAT, index, scroll)
}

/// [`grid_cell_rect`] against a sectioned grid.
///
/// An index past the end of every section is an empty rect: callers ask for a
/// cell rect while a listing is being replaced underneath them, and an empty
/// rect is a less surprising answer than a panic. A flat grid has no end to be
/// past — every index has a place on the lattice.
pub fn grid_cell_rect_in(area: Rect, sections: &GridSections, index: usize, scroll: f32) -> Rect {
    let cell = sections.cell_rect(index, area.width());
    if cell.is_empty() {
        return cell;
    }
    cell.with_offset((area.left, area.top - scroll))
}

/// Slot `slot` of a flat grid in `area`, scrolled by `scroll`: where an icon
/// placed there is drawn, whether or not one is.
pub fn grid_slot_rect(area: Rect, slot: usize, scroll: f32) -> Rect {
    GridSections::FLAT
        .layout(usize::MAX)
        .cell_rect(slot, area.width())
        .with_offset((area.left, area.top - scroll))
}

/// The slot of a flat grid in `area` whose cell's top-left corner is
/// nearest `(left, top)`, as a column and a row. Never before the first
/// column or row; past the last column it is the last one.
pub fn grid_slot_nearest(area: Rect, left: f32, top: f32, scroll: f32) -> crate::desk_slots::Cell {
    let columns = grid_columns(area);
    let col = ((left - area.left - GRID_PAD) / cell_w()).round().max(0.0) as usize;
    let row = ((top - area.top + scroll - GRID_PAD) / cell_h())
        .round()
        .max(0.0) as u32;
    crate::desk_slots::Cell::new(col.min(columns - 1) as u32, row)
}

/// The heading rects to draw, each with its text, in window coordinates.
///
/// Only sections with a heading appear. A heading whose section is entirely
/// scrolled past is still returned — the caller pins it to the top of the band
/// so it stays legible while its own tiles are being scrolled through.
pub fn grid_section_headers(
    area: Rect,
    sections: &GridSections,
    scroll: f32,
) -> Vec<(Rect, String)> {
    if sections.is_flat() {
        return Vec::new();
    }
    sections
        .layout(usize::MAX)
        .headers(area.width())
        .into_iter()
        .filter_map(|(index, rect)| {
            let header = sections.sections.get(index)?.header.clone()?;
            Some((rect.with_offset((area.left, area.top - scroll)), header))
        })
        .collect()
}

/// The cell index under `(x, y)` in a sectioned grid, if any.
pub fn grid_cell_at_in(
    area: Rect,
    sections: &GridSections,
    x: f32,
    y: f32,
    count: usize,
    scroll: f32,
) -> Option<usize> {
    if !area.contains(Point::new(x, y)) {
        return None;
    }
    // A heading, the padding and the air after a section's last cell are all
    // clicks on nothing, not on the cell below.
    let point = Point::new(x - area.left, y - area.top + scroll);
    match &sections.slots {
        Some(slots) => sections
            .layout(usize::MAX)
            .index_at(point, area.width())
            .and_then(|slot| slots.entry(slot))
            .filter(|index| *index < count),
        None => sections.layout(count).index_at(point, area.width()),
    }
}

/// The cells that intersect `band` — the visible strip of the grid, in the
/// same window coordinates [`grid_cell_rect`] places cells in.
///
/// Widened to whole rows of cells, so the answer is one contiguous range a
/// caller can walk without testing each cell again. As with [`RowStrip`], only
/// the vertical extent is compared: every column of the grid is on screen
/// whenever any of them is.
pub fn grid_visible_range(
    area: Rect,
    count: usize,
    scroll: f32,
    band: Rect,
) -> std::ops::Range<usize> {
    grid_visible_range_in(area, GridSections::FLAT, count, scroll, band)
}

/// [`grid_visible_range`] against a sectioned grid.
///
/// Still one contiguous range: sections partition the listing in order, so
/// everything between the first visible cell and the last is visible too, with
/// only the headings interleaved.
pub fn grid_visible_range_in(
    area: Rect,
    sections: &GridSections,
    count: usize,
    scroll: f32,
    band: Rect,
) -> std::ops::Range<usize> {
    if count == 0 || band.is_empty() {
        return 0..0;
    }
    // Placed icons are in no order down the grid: every one is a candidate,
    // and a cell outside the band is clipped like any other.
    if sections.slots.is_some() {
        return 0..count;
    }
    let top = area.top - scroll;
    sections
        .layout(count)
        .range(band.top - top, band.bottom - top, area.width())
}

/// The cells `band` touches — the rubber band's hit test, the counterpart of
/// [`grid_cell_at_in`] for a rectangle rather than a point.
///
/// Closed-form over the rows and columns the band spans, so sweeping a band
/// across a directory of ten thousand files costs what the band covers rather
/// than what the directory holds. A cell counts as caught the moment the band
/// touches its rect at all, which is what makes flicking a thin band through a
/// row of icons select them: requiring containment would mean drawing a box
/// carefully around each one.
pub fn grid_cells_in_rect(area: Rect, count: usize, scroll: f32, band: Rect) -> Vec<usize> {
    grid_cells_in_rect_in(area, GridSections::FLAT, count, scroll, band)
}

/// [`grid_cells_in_rect`] against a sectioned grid.
///
/// Costs what the band covers rather than what the listing holds, sectioned or
/// not: only the rows the band spans are looked at.
pub fn grid_cells_in_rect_in(
    area: Rect,
    sections: &GridSections,
    count: usize,
    scroll: f32,
    band: Rect,
) -> Vec<usize> {
    // A band with no extent at all catches nothing, even sitting squarely
    // over a cell: that band is a click on empty space, and a click on empty
    // space means nothing is selected. A band flat in *one* axis is still a
    // drag — a pointer swept straight across a row rarely moves a whole pixel
    // down — and catches what the line crosses; the layout sees to that.
    if count == 0 || (band.width() <= 0.0 && band.height() <= 0.0) {
        return Vec::new();
    }
    let band = band.with_offset((-area.left, scroll - area.top));
    match &sections.slots {
        Some(slots) => {
            let mut hit: Vec<usize> = sections
                .layout(slots.extent())
                .cells_in(band, area.width())
                .into_iter()
                .filter_map(|slot| slots.entry(slot))
                .filter(|index| *index < count)
                .collect();
            hit.sort_unstable();
            hit
        }
        None => sections.layout(count).cells_in(band, area.width()),
    }
}

/// How many whole cells fit in `area` without scrolling: every column,
/// times every row whose cells end inside it.
pub fn grid_capacity(area: Rect) -> usize {
    let columns = grid_columns(area);
    let mut rows = 0;
    // Half a point of slack: a panel sized to exactly a whole number of rows
    // must not lose its last one to rounding.
    while grid_cell_rect(area, rows * columns, 0.0).bottom <= area.bottom + 0.5 {
        rows += 1;
    }
    rows * columns
}

// --- The desk's overflow tile and overflow panel ----------------------------

/// The desk's overflow as a frame draws it: which entries the tile holds
/// and, while it is open, the overflow panel they are laid out in with the
/// panel's scroll. See [`crate::desk::overflow_tile`] and `specs/desk.md`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeskOverflow {
    pub tile: crate::desk::OverflowTile,
    pub panel: Option<(crate::desk::OverflowPanel, f32)>,
    /// The tile's own cell in the grid.
    tile_cell: Rect,
}

/// How far the overflow panel keeps from the edges of the desk's surface, in
/// points.
const PANEL_MARGIN: f32 = 12.0;

impl DeskOverflow {
    /// The overflow over `count` entries in the grid at `area`, laid out as
    /// `sections` says, if they make a tile. `panel_scroll` opens its panel,
    /// scrolled that far, somewhere inside `surface`: the panel is a surface
    /// of its own, so it is not held inside the grid.
    pub fn new(
        area: Rect,
        sections: &GridSections,
        surface: Rect,
        count: usize,
        panel_scroll: Option<f32>,
    ) -> Option<Self> {
        let tile = crate::desk::overflow_tile(count, grid_capacity(area))?;
        let tile_cell = grid_cell_rect_in(area, sections, tile.first, 0.0);
        let panel = panel_scroll.map(|scroll| {
            let panel = crate::desk::OverflowPanel::new(
                surface.with_inset((PANEL_MARGIN, PANEL_MARGIN)),
                tile_cell,
                tile.count,
                (cell_w(), cell_h()),
            );
            (panel, scroll)
        });
        Some(Self {
            tile,
            panel,
            tile_cell,
        })
    }

    /// Where entry `index` is drawn and hit, when the tile holds it: its cell
    /// in the panel while the panel is open, the tile's own cell while it is
    /// not. `None` for an entry in the grid.
    pub fn entry_rect(&self, index: usize) -> Option<Rect> {
        if !self.tile.contains(index) {
            return None;
        }
        Some(match self.panel {
            Some((panel, scroll)) => panel.cell_rect(index - self.tile.first, scroll),
            None => self.tile_cell,
        })
    }

    /// The tile's own cell in the grid.
    pub fn cell(&self) -> Rect {
        self.tile_cell
    }
}

/// How many of the tile's icons are drawn on top of one another. Enough to
/// read as a stack; more only adds edges.
pub const OVERFLOW_TILE_LAYERS: usize = 3;
/// How far each icon under the top one sits up and to the right, in points.
const TILE_OFFSET: f32 = 5.0;
/// How far each icon under the top one is turned, in degrees, alternating
/// sides so the stack looks put down by hand.
const TILE_TILT: f32 = 3.0;
/// The count badge's height, and its narrowest width.
const TILE_BADGE_H: f32 = 20.0;

/// The overflow tile in `cell`: its first few items' icons on top of one
/// another, the first on top, a badge with how many it holds, and its
/// caption.
fn draw_overflow_tile(
    canvas: &Canvas,
    f: &Frame,
    entries: &[&Entry],
    tile: crate::desk::OverflowTile,
    cell: Rect,
    selected: bool,
) {
    let icon = grid_icon();
    let icon_top = cell.top + 8.0;
    if selected {
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_color(f.theme.material_selection_focused);
        paint.set_alpha(60);
        canvas.draw_rrect(
            RRect::new_rect_xy(grid_icon_highlight_rect(cell, icon_top), 8.0, 8.0),
            &paint,
        );
    }
    let box_rect = Rect::from_xywh(cell.center_x() - icon / 2.0, icon_top, icon, icon);
    let layers = tile.count.min(OVERFLOW_TILE_LAYERS);
    for depth in (0..layers).rev() {
        let Some(entry) = entries.get(tile.first + depth) else {
            continue;
        };
        let step = depth as f32;
        let tilt = match depth {
            0 => 0.0,
            odd if odd % 2 == 1 => TILE_TILT,
            _ => -TILE_TILT,
        };
        canvas.save();
        canvas.translate((box_rect.center_x(), box_rect.center_y()));
        canvas.rotate(tilt, None);
        canvas.translate((
            TILE_OFFSET * step - box_rect.width() / 2.0,
            -TILE_OFFSET * step - box_rect.height() / 2.0,
        ));
        draw_grid_icon(
            canvas,
            entry,
            Rect::from_wh(box_rect.width(), box_rect.height()),
            f.thumbnail(entry),
        );
        canvas.restore();
    }
    draw_tile_badge(canvas, f.theme, box_rect, tile.count);
    draw_grid_caption(
        canvas,
        f.theme,
        otto_kit::t!("files-desk-overflow-caption"),
        cell,
        selected,
        false,
        None,
    );
}

/// The badge's text for `count` items: the number, capped at 999+.
fn tile_badge_text(count: usize) -> String {
    if count > 999 {
        "999+".to_string()
    } else {
        count.to_string()
    }
}

/// Where the badge's text goes so its ink is centred on (`cx`, `cy`): the
/// left end of its baseline. Centred on the glyphs' own bounds rather than
/// the line box, since digits have no descender and a line box centres them
/// visibly high.
fn tile_badge_origin(font: &otto_kit::skia::Font, text: &str, cx: f32, cy: f32) -> Point {
    let (_, ink) = font.measure_str(text, None);
    Point::new(cx - ink.center_x(), cy - ink.center_y())
}

/// The tile's count, in a pill of the accent colour over the icon's top
/// trailing corner.
fn draw_tile_badge(canvas: &Canvas, theme: &Theme, icon: Rect, count: usize) {
    let text = tile_badge_text(count);
    let font = styles::FOOTNOTE_EMPHASIZED.font();
    let text_w = font.measure_str(&text, None).0;
    let width = (text_w + 12.0).max(TILE_BADGE_H);
    let badge = Rect::from_xywh(
        icon.right - width + 6.0,
        icon.top - 6.0,
        width,
        TILE_BADGE_H,
    );
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_image_filter(otto_kit::skia::image_filters::drop_shadow(
        (0.0, 1.0),
        (2.0, 2.0),
        Color::from_argb(90, 0, 0, 0),
        None,
        None,
        None,
    ));
    paint.set_color(theme.accent);
    let radius = TILE_BADGE_H / 2.0;
    canvas.draw_rrect(RRect::new_rect_xy(badge, radius, radius), &paint);
    let mut ink = Paint::default();
    ink.set_anti_alias(true);
    ink.set_color(Color::WHITE);
    let origin = tile_badge_origin(&font, &text, badge.center_x(), badge.center_y());
    canvas.draw_str(&text, origin, &font, &ink);
}

/// The overflow panel's ground: dark, so the desk's white captions read on
/// it the way they do on the wallpaper, in either theme. Translucent over
/// the compositor's blur; nearly solid when frosting is off.
pub fn overflow_panel_ground() -> Color {
    otto_kit::frosting::popup_material(Color::from_argb(150, 24, 24, 28))
}

/// The overflow panel's corner radius, in points.
pub const OVERFLOW_PANEL_RADIUS: f32 = 14.0;

/// The open overflow panel: its ground, and the tile's items in their cells,
/// scrolled by `scroll`, whose viewport is the panel's rect. Drawn in the
/// desk's coordinates, onto the panel's own surface.
pub fn draw_overflow_panel(canvas: &Canvas, f: &Frame, scroll: &ScrollState) {
    let Some(overflow) = f.desk_overflow else {
        return;
    };
    let Some((panel, offset)) = overflow.panel else {
        return;
    };
    let Some(pane) = f.panes.last() else {
        return;
    };
    let rrect = RRect::new_rect_xy(panel.rect, OVERFLOW_PANEL_RADIUS, OVERFLOW_PANEL_RADIUS);
    let mut ground = Paint::default();
    ground.set_anti_alias(true);
    ground.set_color(overflow_panel_ground());
    canvas.draw_rrect(rrect, &ground);
    let mut edge = Paint::default();
    edge.set_anti_alias(true);
    edge.set_style(otto_kit::skia::paint::Style::Stroke);
    edge.set_stroke_width(1.0);
    edge.set_color(Color::from_argb(60, 255, 255, 255));
    canvas.draw_rrect(rrect.with_inset((0.5, 0.5)), &edge);

    canvas.save();
    canvas.clip_rrect(rrect, ClipOp::Intersect, true);
    let first = overflow.tile.first;
    let origin = (panel.rect.left, panel.rect.top);
    let depth = f.panes.len() - 1;
    ScrollRenderer::draw(canvas, scroll, f.theme, |canvas, _band| {
        for k in panel.visible(overflow.tile.count, offset) {
            let index = first + k;
            let Some(entry) = pane.entries.get(index).copied() else {
                continue;
            };
            // Content space: the panel's top-left corner, unscrolled.
            let cell = panel.cell_rect(k, 0.0).with_offset((-origin.0, -origin.1));
            draw_grid_cell_with(
                canvas,
                f.theme,
                entry,
                cell,
                pane.is_selected(index),
                f.renaming == Some((depth, index)),
                f.thumbnail(entry),
                None,
            );
        }
    });
    canvas.restore();
}

/// Total height `count` cells need in `area`.
pub fn grid_content_height(area: Rect, count: usize) -> f32 {
    grid_content_height_in(area, GridSections::FLAT, count)
}

/// [`grid_content_height`] against a sectioned grid — the cells plus every
/// heading between them.
pub fn grid_content_height_in(area: Rect, sections: &GridSections, count: usize) -> f32 {
    let laid_out = sections
        .slots
        .as_ref()
        .map_or(count, |slots| slots.extent());
    sections.layout(laid_out).length(area.width())
}

// --- Photos geometry --------------------------------------------------------
//
// The Photos view packs pictures at their own proportions into rows that fill
// the width — the kit's [`JustifiedLayout`] — under a heading per day or
// month, after a row of folder cards and before everything else. Unlike
// the grid the rows depend on every picture before them, so the layout is
// computed once per width and listing, held by the host, and handed to the
// frame; everything below reads that one result, so what is drawn and what is
// clicked cannot disagree.

use crate::photos::SectionKind;
use otto_kit::components::scroll::{Direction, JustifiedLayout, JustifiedSection};

/// The height a row of pictures aims at, unless the size slider says
/// otherwise. Rows come out at or a little under it, since a row takes as
/// many pictures as fit before it would be taller.
pub const PHOTOS_ROW_H: f32 = 190.0;
/// The size slider's range for the row height.
pub const PHOTOS_ROW_MIN: f32 = 120.0;
pub const PHOTOS_ROW_MAX: f32 = 300.0;
/// How far one Ctrl+= or Ctrl+- moves the row height.
pub const PHOTOS_ROW_STEP: f32 = 20.0;
/// A folder card: the mosaic of its newest pictures, and the caption under it
/// naming the folder and its date.
pub const FOLDER_CARD_W: f32 = 240.0;
pub const FOLDER_MOSAIC_H: f32 = 150.0;
const FOLDER_CAPTION_H: f32 = 46.0;
const FOLDER_RADIUS: f32 = 10.0;
/// Space between pictures, across a row and between rows.
pub const PHOTOS_GAP: f32 = 6.0;
/// Padding around the whole wall, clear of the file area's edges.
const PHOTOS_PAD: f32 = 16.0;
/// A day's heading band, with air above it to separate it from the day
/// before.
pub const PHOTOS_HEADER_H: f32 = 44.0;
/// The tiles' corner radius.
const PHOTOS_RADIUS: f32 = 6.0;

/// One heading and the run of tiles beneath it, in the pane's visible order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhotosSection {
    /// Empty for a section drawn with no heading — the one run of pictures
    /// when they are not grouped.
    pub title: String,
    /// Whether its tiles are folder cards, pictures or other files.
    pub kind: SectionKind,
    /// Index of the section's first entry.
    pub first: usize,
    pub count: usize,
}

/// The Photos view's rows, laid out for one width.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PhotosLayout {
    pub sections: Vec<PhotosSection>,
    layout: JustifiedLayout,
    /// How far the file area is panned toward the info panel, which trails
    /// the wall the way the preview column trails the Miller stack. Stays
    /// zero while the window is wide enough for both.
    pan: f32,
}

impl PhotosLayout {
    /// No tiles at all: what every other view carries.
    pub const EMPTY: &'static PhotosLayout = &PhotosLayout {
        sections: Vec::new(),
        layout: JustifiedLayout::empty(),
        pan: 0.0,
    };

    /// Lay `sections` out across `width` — the file area's — with `aspects`
    /// giving every entry's width over height, in the same order, and rows
    /// aiming at `row_h`. Folder sections are cards of one size and ignore
    /// their aspects.
    pub fn new(sections: Vec<PhotosSection>, aspects: &[f32], width: f32, row_h: f32) -> Self {
        let runs: Vec<JustifiedSection<'_>> = sections
            .iter()
            .map(|section| {
                let header = if section.title.is_empty() {
                    0.0
                } else {
                    PHOTOS_HEADER_H
                };
                match section.kind {
                    SectionKind::Folders => JustifiedSection::cells(
                        header,
                        Size::new(FOLDER_CARD_W, FOLDER_MOSAIC_H + FOLDER_CAPTION_H),
                        section.count,
                    ),
                    SectionKind::Photos | SectionKind::Other => JustifiedSection::justified(
                        header,
                        aspects
                            .get(section.first..section.first + section.count)
                            .unwrap_or_default(),
                    ),
                }
            })
            .collect();
        let layout = JustifiedLayout::new(&runs, width, row_h, PHOTOS_GAP, PHOTOS_PAD);
        Self {
            sections,
            layout,
            pan: 0.0,
        }
    }

    /// Pan the file area `pan` points toward the info panel.
    pub fn set_pan(&mut self, pan: f32) {
        self.pan = pan.clamp(0.0, PHOTOS_INFO_W);
    }

    /// The wall in window coordinates: [`photos_wall_width`] wide, slid left
    /// by the pan. Its left may lie under the sidebar; what can be seen of
    /// it is [`Self::shown`].
    pub fn area(&self, width: f32, height: f32) -> Rect {
        let full = content_viewport(width, height, ViewMode::Photos);
        let left = full.left - self.pan;
        Rect::from_ltrb(
            left,
            full.top,
            left + photos_wall_width(full.width()),
            full.bottom,
        )
    }

    /// The part of the wall that can be seen: the file area, less what the
    /// pan has slid behind the sidebar or given over to the panel.
    pub fn shown(&self, width: f32, height: f32) -> Rect {
        let full = content_viewport(width, height, ViewMode::Photos);
        let area = self.area(width, height);
        Rect::from_ltrb(full.left, full.top, area.right.max(full.left), full.bottom)
    }

    /// The info panel, just past the wall's right edge: off the window until
    /// the file area is panned toward it.
    pub fn panel_rect(&self, width: f32, height: f32) -> Rect {
        let left = self.area(width, height).right;
        Rect::from_ltrb(left, header_h(), left + PHOTOS_INFO_W, height)
    }

    /// Whether any of the info panel is in view.
    pub fn has_panel(&self, width: f32, height: f32) -> bool {
        let full = content_viewport(width, height, ViewMode::Photos);
        self.panel_rect(width, height).left < full.right - 1.0
    }

    /// Which kind of section tile `index` is in.
    pub fn kind_at(&self, index: usize) -> Option<SectionKind> {
        self.sections
            .iter()
            .find(|s| (s.first..s.first + s.count).contains(&index))
            .map(|s| s.kind)
    }

    pub fn len(&self) -> usize {
        self.layout.len()
    }

    pub fn is_empty(&self) -> bool {
        self.layout.is_empty()
    }

    /// The scroll view's content length.
    pub fn content_height(&self) -> f32 {
        self.layout.length()
    }

    /// Tile `index` in window coordinates, in `area` scrolled by `scroll`.
    /// Empty past the end.
    pub fn tile_rect(&self, area: Rect, index: usize, scroll: f32) -> Rect {
        let tile = self.layout.rect(index);
        if tile.is_empty() {
            return tile;
        }
        tile.with_offset((area.left, area.top - scroll))
    }

    /// The tile under `(x, y)`, if any.
    pub fn tile_at(&self, area: Rect, x: f32, y: f32, scroll: f32) -> Option<usize> {
        if !area.contains(Point::new(x, y)) {
            return None;
        }
        self.layout
            .index_at(Point::new(x - area.left, y - area.top + scroll))
    }

    /// The tiles whose rows intersect `band`, a strip in window coordinates.
    pub fn visible_range(&self, area: Rect, scroll: f32, band: Rect) -> std::ops::Range<usize> {
        if band.is_empty() {
            return 0..0;
        }
        let top = area.top - scroll;
        self.layout.range(band.top - top, band.bottom - top)
    }

    /// The tiles `band` touches — the rubber band's hit test. `band` is in
    /// window coordinates for a pane scrolled by `scroll`.
    pub fn tiles_in_rect(&self, area: Rect, scroll: f32, band: Rect) -> Vec<usize> {
        self.layout
            .cells_in(band.with_offset((-area.left, scroll - area.top)))
    }

    /// The tile one step from `index`, for the arrow keys.
    pub fn neighbor(&self, index: usize, direction: Direction) -> Option<usize> {
        self.layout.neighbor(index, direction)
    }

    /// Every heading's band in window coordinates, with its section.
    pub fn headers(&self, area: Rect, scroll: f32) -> Vec<(Rect, &PhotosSection)> {
        self.layout
            .headers()
            .iter()
            .zip(&self.sections)
            .filter(|(rect, _)| !rect.is_empty())
            .map(|(rect, section)| (rect.with_offset((area.left, area.top - scroll)), section))
            .collect()
    }
}

/// Where an in-place rename's field sits over tile `index`: along its foot,
/// where the hover caption puts the name.
pub fn photos_rename_rect(
    width: f32,
    height: f32,
    photos: &PhotosLayout,
    scroll: f32,
    index: usize,
) -> Rect {
    let tile = photos.tile_rect(photos.area(width, height), index, scroll);
    Rect::from_ltrb(
        tile.left + 4.0,
        (tile.bottom - 30.0).max(tile.top),
        tile.right - 4.0,
        tile.bottom - 4.0,
    )
}

/// The distance from one sidebar place to the next.
pub const PLACE_STEP: f32 = 36.0;

pub fn place_rect(index: usize) -> Rect {
    const FIRST_Y: f32 = 78.0;
    Rect::from_xywh(
        10.0,
        FIRST_Y - sidebar_lift() + index as f32 * PLACE_STEP,
        sidebar_w() - 20.0,
        26.0,
    )
}

/// Where among the other rows a row being sorted would sit, carried `dy`
/// from row `index` of `count`: the position its ghost is over, counting the
/// rows that stay, so `index` itself means "where it was".
pub fn place_sort_position(index: usize, dy: f32, count: usize) -> usize {
    let center = place_rect(index).center_y() + dy;
    let position = ((center - place_rect(0).top) / PLACE_STEP).floor();
    (position.max(0.0) as usize).min(count.saturating_sub(1))
}

/// How far row `i` stands from its own place while row `index` is being
/// sorted to `position`: the rows after the dragged one close up, and the
/// ones from `position` on move down to leave it room.
pub fn place_sort_shift(i: usize, index: usize, position: usize) -> f32 {
    if i == index {
        return 0.0;
    }
    let among_others = if i < index { i } else { i - 1 };
    let shown = if among_others >= position {
        among_others + 1
    } else {
        among_others
    };
    (shown as f32 - i as f32) * PLACE_STEP
}

pub fn place_at(x: f32, y: f32, count: usize) -> Option<usize> {
    (0..count).find(|i| place_rect(*i).contains(Point::new(x, y)))
}

/// How far into a place's row, from its top or bottom edge, a drag counts as
/// aiming *between* rows rather than at the row. The rest of the row's height
/// is the row itself, which takes the files into its folder.
const PLACE_GAP_REACH: f32 = 6.0;

/// The gap a drag at `(x, y)` points into, as the index the new row would
/// take: `0` above the first row, `count` below the last.
///
/// `None` over a row's own middle — that is a drop into the folder — over the
/// heading above the rows, and outside the sidebar. Everything below the last
/// row is the gap after it, so there is always somewhere obvious to drop.
pub fn place_gap_at(x: f32, y: f32, count: usize) -> Option<usize> {
    let first = place_rect(0);
    if x < first.left || x >= first.right || y < first.top - PLACE_GAP_REACH {
        return None;
    }
    for index in 0..count {
        let row = place_rect(index);
        if y < row.top + PLACE_GAP_REACH {
            return Some(index);
        }
        if y < row.bottom - PLACE_GAP_REACH {
            return None;
        }
    }
    Some(count)
}

/// The line drawn for a drop into gap `slot`: centred in the space between
/// the two rows, the width of a row.
pub fn place_gap_rect(slot: usize) -> Rect {
    const THICKNESS: f32 = 2.0;
    let y = if slot == 0 {
        place_rect(0).top - 2.0
    } else {
        place_rect(slot - 1).bottom + 2.0
    };
    let row = place_rect(slot);
    Rect::from_xywh(row.left, y - THICKNESS / 2.0, row.width(), THICKNESS)
}

/// The split button holding both arrows, before the title.
///
/// On [`CONTROL_CY`] rather than on the title's own centre. The nav pair and
/// the view switcher are one row of controls spanning the header, and the eye
/// reads them against each other across the width of the window — where three
/// points of difference is plainly visible — rather than against the title
/// text beside them, whose optical centre sits lower than its box.
pub fn nav_group_rect() -> Rect {
    Rect::from_xywh(
        sidebar_w() + CONTENT_PAD,
        control_cy() - NAV_BTN_H / 2.0,
        NAV_GROUP_W,
        NAV_BTN_H,
    )
}

/// The Back half of the split button.
pub fn nav_back_rect() -> Rect {
    nav_pair::side_rect(nav_group_rect(), NavButton::Back)
}

/// The Forward half of the split button.
pub fn nav_forward_rect() -> Rect {
    nav_pair::side_rect(nav_group_rect(), NavButton::Forward)
}

/// Which nav arrow, if either, sits under `(x, y)`.
pub fn nav_button_at(x: f32, y: f32) -> Option<NavButton> {
    if nav_hidden() {
        return None;
    }
    nav_pair::side_at(nav_group_rect(), x, y)
}

pub use otto_kit::components::nav_pair::NavSide as NavButton;

/// The view-switcher segments, in the header's top right.
///
/// On a desktop that puts its window controls at the trailing edge the dots
/// land on the same band, so the switcher steps left far enough to clear them
/// — the header has the room, and the alternative is a switcher underneath
/// three dots.
pub fn switcher_rect(width: f32) -> Rect {
    let w = SWITCHER_SEG_W * SWITCHER_MODES.len() as f32;
    Rect::from_xywh(
        width - CONTENT_PAD - controls_clearance() - w,
        trailing_cy() - SWITCHER_H / 2.0,
        w,
        SWITCHER_H,
    )
}

/// One segment of the view switcher: room for a glyph with air either side.
const SWITCHER_SEG_W: f32 = 38.0;

/// The height of the header's controls, and the line they all sit on: the nav
/// pair at the leading edge, the view switcher at the trailing one, and the
/// traffic lights when they share that edge with the switcher.
///
/// One centre for all of them, because they are read as a row across the
/// header. It is not the title's centre — text is centred optically rather
/// than on its box — so a control lined up with the title's text is visibly
/// out of line with the controls at the other end of the window.
const SWITCHER_H: f32 = 26.0;
const CONTROL_CY: f32 = 27.0;

/// How much of the header's trailing edge the traffic lights claim — nothing
/// at all when they are over at the leading edge.
fn controls_clearance() -> f32 {
    match otto_kit::controls_side::side() {
        ControlsSide::Left => 0.0,
        ControlsSide::Right if controls_shown() => controls_group().width() + CONTENT_PAD,
        ControlsSide::Right => 0.0,
    }
}

/// The traffic lights, placed and ordered for the end of the header the
/// desktop puts them at. `width` is the window's, not the sidebar's: at the
/// trailing edge the group sits over the file area.
pub fn window_controls(width: f32) -> WindowControls {
    let controls = controls_group();
    let group_w = controls.width();
    let group_h = controls.size;
    match otto_kit::controls_side::side() {
        ControlsSide::Left => controls.at(controls_inset(), controls_top()),
        // Sharing the trailing edge with the view switcher, the dots sit on
        // its centre line rather than at the window's own corner inset —
        // two things side by side that don't line up read as a mistake.
        ControlsSide::Right => controls
            .at(width - CONTENT_PAD - group_w, trailing_cy() - group_h / 2.0)
            .with_reversed(true),
    }
}

/// The Trash window's two actions, in the header corner the browser gives to
/// its view switcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrashAction {
    /// Put the selection back where it came from.
    PutBack,
    /// Destroy everything in the trash, after asking.
    Empty,
}

/// How the Trash header's actions are lit: each is dead when there is
/// nothing for it to act on, which is what an empty trash looks like.
pub struct TrashChrome {
    pub can_put_back: bool,
    pub can_empty: bool,
    pub pressed: Option<TrashAction>,
}

const TRASH_BTN_W: [f32; 2] = [96.0, 112.0];
const TRASH_BTN_GAP: f32 = 8.0;
/// The pair sits a little further in from the window's trailing edge than the
/// content does: a filled button reads as wider than its box, and hard against
/// the corner it crowds the window's own rounding.
const TRASH_BTN_INSET: f32 = 12.0;
/// The least room the pair keeps above it — the gap a minimal tile's lights
/// keep from the same edge. The title row a minimal tile lifts to is centred
/// on 11pt dots, and a 26pt button on that centre nearly touches the top.
const TRASH_BTN_TOP_MIN: f32 = WindowDecoration::MINIMAL_CONTROL_INSET;

/// The row the Trash's actions sit on: the title's, so the header reads as
/// one line of chrome — except when the controls are at the trailing edge,
/// where the buttons share the corner with them and line up on the switcher's
/// centre the way the switcher itself does. Never so high that the buttons
/// crowd the window's top edge; see [`TRASH_BTN_TOP_MIN`].
fn trash_actions_cy() -> f32 {
    let cy = match otto_kit::controls_side::side() {
        ControlsSide::Left => title_cy(),
        ControlsSide::Right => trailing_cy(),
    };
    cy.max(TRASH_BTN_TOP_MIN + SWITCHER_H / 2.0)
}

/// Both buttons, right-aligned into the header's trailing edge and clearing
/// the traffic lights the same way the switcher does.
pub fn trash_action_rect(width: f32, action: TrashAction) -> Rect {
    let right = width - CONTENT_PAD - TRASH_BTN_INSET - controls_clearance();
    let empty = Rect::from_xywh(
        right - TRASH_BTN_W[1],
        trash_actions_cy() - SWITCHER_H / 2.0,
        TRASH_BTN_W[1],
        SWITCHER_H,
    );
    match action {
        TrashAction::Empty => empty,
        TrashAction::PutBack => Rect::from_xywh(
            empty.left - TRASH_BTN_GAP - TRASH_BTN_W[0],
            empty.top,
            TRASH_BTN_W[0],
            empty.height(),
        ),
    }
}

/// Which action, if either, is under `(x, y)`. A disabled button is not hit:
/// it is not something to press, and reporting it would put a pressed state
/// on a control that cannot act.
pub fn trash_action_at(x: f32, y: f32, width: f32, chrome: &TrashChrome) -> Option<TrashAction> {
    let point = Point::new(x, y);
    if chrome.can_put_back && trash_action_rect(width, TrashAction::PutBack).contains(point) {
        return Some(TrashAction::PutBack);
    }
    if chrome.can_empty && trash_action_rect(width, TrashAction::Empty).contains(point) {
        return Some(TrashAction::Empty);
    }
    None
}

fn draw_trash_actions(canvas: &Canvas, f: &Frame, chrome: &TrashChrome) {
    let theme = f.theme;
    draw_footer_button(
        canvas,
        trash_action_rect(f.width, TrashAction::PutBack),
        &otto_kit::t_owned!("files-put-back"),
        theme.fill_secondary,
        theme.text_primary,
        chrome.pressed == Some(TrashAction::PutBack),
        chrome.can_put_back,
    );
    // Emptying is what the window is for, so it is the accent — the warning
    // belongs on the confirmation that follows, not on a button sitting in
    // the header of every Trash window.
    draw_footer_button(
        canvas,
        trash_action_rect(f.width, TrashAction::Empty),
        &otto_kit::t_owned!("files-empty-trash"),
        accent(f.theme),
        Color::WHITE,
        chrome.pressed == Some(TrashAction::Empty),
        chrome.can_empty,
    );
}

/// The size slider and, in the Photos view, the grouping button, as the
/// frame carries them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhotosControls {
    /// What the slider is set to — the Photos row height, or the icon view's
    /// icon size — and its range.
    pub value: f32,
    pub min: f32,
    pub max: f32,
    /// The Photos view's grouping; `None` in the icon view, which has no
    /// grouping button.
    pub group: Option<crate::photos::Grouping>,
    /// The grouping menu is up.
    pub group_open: bool,
    /// The slider's knob is held.
    pub sliding: bool,
}

// --- The Photos info panel -------------------------------------------------
//
// A column trailing the Photos wall, the way the preview column trails the
// Miller stack: its edge shows in the file area's last fifteen percent, and
// the rest of it is panned to. It takes the same decode as the preview column and
// draws it with the same stage, and describes the one file, the one folder,
// how many are selected, or with nothing selected, the folder itself.

/// The info panel's width.
pub const PHOTOS_INFO_W: f32 = 320.0;
/// The share of the file area the wall keeps. The info panel starts in what
/// is left, showing its edge, and the rest of it is panned to.
pub const PHOTOS_WALL_SHARE: f32 = 0.85;

/// The narrowest wall the info panel sits beside in full. A file area with
/// room for this and the whole panel shows both and does not pan.
pub const PHOTOS_WALL_MIN: f32 = 800.0;

/// How wide the wall is in a file area `viewport` wide: all the info panel
/// leaves when that is at least [`PHOTOS_WALL_MIN`], else its share of it,
/// then widened to take one more column of folder cards when more than half
/// of one already fits. The panel slides further off to make the room, and
/// the wall never grows past the file area itself.
pub fn photos_wall_width(viewport: f32) -> f32 {
    let beside = viewport - PHOTOS_INFO_W;
    let wall = if beside >= PHOTOS_WALL_MIN {
        beside
    } else {
        viewport * PHOTOS_WALL_SHARE
    };
    let pitch = FOLDER_CARD_W + PHOTOS_GAP;
    let columns = (wall - 2.0 * PHOTOS_PAD + PHOTOS_GAP) / pitch;
    let spare = columns.fract();
    if columns < 1.0 || spare <= 0.5 {
        return wall;
    }
    let snapped = columns.ceil() * pitch - PHOTOS_GAP + 2.0 * PHOTOS_PAD;
    if snapped <= viewport {
        snapped
    } else {
        wall
    }
}

/// How far the Photos view reaches across: the wall, then the info panel.
pub fn photos_content_width(viewport: f32) -> f32 {
    photos_wall_width(viewport) + PHOTOS_INFO_W
}
const INFO_PAD: f32 = 16.0;
const INFO_STAGE_H: f32 = 220.0;
const INFO_SWATCH: f32 = 28.0;
const INFO_SWATCH_GAP: f32 = 12.0;
/// How much a swatch grows on each side under the pointer.
const INFO_SWATCH_GROW: f32 = 2.0;
const INFO_ROW_H: f32 = 24.0;
/// A turn or flip button under the picture, and the room between two.
const INFO_TOOL: f32 = 32.0;
const INFO_TOOL_GAP: f32 = 8.0;

/// The buttons under the Photos info panel's picture, left to right.
pub const PHOTOS_TOOLS: [crate::orient::Turn; 4] = [
    crate::orient::Turn::Left,
    crate::orient::Turn::Right,
    crate::orient::Turn::FlipHorizontal,
    crate::orient::Turn::FlipVertical,
];

/// The turn or flip button under `(x, y)`, when one picture is in the panel.
pub fn photos_info_tool_at(
    panel: Rect,
    data: &PhotosInfoData<'_>,
    x: f32,
    y: f32,
) -> Option<usize> {
    let PhotosInfoData::One { swatches, .. } = data else {
        return None;
    };
    photos_info_layout(panel, swatches.len())
        .tools
        .iter()
        .position(|rect| rect.contains(Point::new(x, y)))
}

/// What the info panel is showing.
pub enum PhotosInfoData<'a> {
    /// One file selected.
    One {
        entry: &'a Entry,
        /// The preview column's decode, once it lands.
        decoded: Option<&'a otto_kit::preview::Preview>,
        /// The picture's size, from the Photos view's size cache.
        dims: Option<(u32, u32)>,
        /// The picture's main colours; empty for anything not a picture.
        swatches: &'a [Color],
        /// The swatch whose colour was just copied.
        copied: Option<usize>,
        /// The swatch under the pointer, which grows and names its colour.
        hovered: Option<usize>,
        /// What the camera wrote down about it, once the decode lands.
        camera: Option<&'a crate::camera::Shot>,
        /// Whether its turn and flip buttons work: a JPEG. They are drawn
        /// either way, so the panel keeps its shape from file to file.
        turnable: bool,
        /// The turn or flip button under the pointer.
        tool_hover: Option<usize>,
        /// A video's player, which the stage plays in place of a picture —
        /// the same one the preview column plays.
        video: Option<&'a otto_peek::session::Video>,
    },
    /// Several things selected: how many, and how much they weigh.
    Many { count: usize, bytes: u64 },
    /// One folder selected: its name, how much is in it, when it changed
    /// and where it is. A folder has no picture of its own to show.
    Folder {
        entry: &'a Entry,
        /// How many entries it holds, once its card has been looked into.
        items: Option<usize>,
    },
    /// Nothing selected: the folder being shown, and what is in it.
    Here { name: &'a str, summary: String },
}

/// Where the parts of the info panel go, for drawing and hit testing alike.
pub struct InfoLayout {
    pub stage: Rect,
    /// The turn and flip buttons, in a row under the picture, in the order
    /// of [`PHOTOS_TOOLS`].
    pub tools: [Rect; 4],
    /// The baseline centre of the name, and of the kind line under it.
    pub name_cy: f32,
    pub kind_cy: f32,
    /// Up to five swatches, in a row under the kind line.
    pub swatches: Vec<Rect>,
    /// The first key/value row's centre line.
    pub rows_cy: f32,
}

/// Lay the panel out: the preview, the name and kind, `swatches` swatches,
/// and the facts under them.
pub fn photos_info_layout(panel: Rect, swatches: usize) -> InfoLayout {
    let inner = panel.with_inset((INFO_PAD, 0.0));
    let stage = Rect::from_xywh(
        inner.left,
        panel.top + INFO_PAD,
        inner.width(),
        INFO_STAGE_H,
    );
    let row = PHOTOS_TOOLS.len() as f32;
    let tools_w = row * INFO_TOOL + (row - 1.0) * INFO_TOOL_GAP;
    let tools_left = stage.center_x() - tools_w / 2.0;
    let tools_top = stage.bottom + 10.0;
    let tools = std::array::from_fn(|i| {
        Rect::from_xywh(
            tools_left + i as f32 * (INFO_TOOL + INFO_TOOL_GAP),
            tools_top,
            INFO_TOOL,
            INFO_TOOL,
        )
    });
    let name_cy = tools_top + INFO_TOOL + 22.0;
    let kind_cy = name_cy + 20.0;
    let count = swatches.min(5);
    // A fixed gap from the left, so two colours sit together rather than at
    // the two ends of the row.
    let gap = INFO_SWATCH_GAP;
    let swatch_top = kind_cy + 20.0;
    let swatch_rects = (0..count)
        .map(|i| {
            Rect::from_xywh(
                inner.left + i as f32 * (INFO_SWATCH + gap),
                swatch_top,
                INFO_SWATCH,
                INFO_SWATCH,
            )
        })
        .collect();
    let rows_cy = if count > 0 {
        swatch_top + INFO_SWATCH + 30.0
    } else {
        kind_cy + 32.0
    };
    InfoLayout {
        stage,
        tools,
        name_cy,
        kind_cy,
        swatches: swatch_rects,
        rows_cy,
    }
}

/// The swatch under `(x, y)`, if the panel is showing one there — the only
/// thing in it that takes a click.
pub fn photos_info_swatch_at(
    panel: Rect,
    data: &PhotosInfoData<'_>,
    x: f32,
    y: f32,
) -> Option<usize> {
    let PhotosInfoData::One { swatches, .. } = data else {
        return None;
    };
    let point = Point::new(x, y);
    photos_info_layout(panel, swatches.len())
        .swatches
        .iter()
        .position(|r| r.contains(point))
}

/// A colour as the swatches copy it: `#F2845C`.
pub fn hex_colour(colour: Color) -> String {
    format!("#{:02X}{:02X}{:02X}", colour.r(), colour.g(), colour.b())
}

/// The kind line: "JPEG image · 77 KB", or the kind's own name for a file
/// that is not a picture.
fn info_kind_line(entry: &Entry) -> String {
    let kind = if crate::photos::is_photo(entry) {
        let ext = entry
            .path
            .extension()
            .map(|e| e.to_string_lossy().to_uppercase())
            .unwrap_or_default();
        let format = match ext.as_str() {
            "JPG" | "JPE" => "JPEG".to_string(),
            "TIF" => "TIFF".to_string(),
            _ => ext,
        };
        otto_kit::t_owned!("files-photos-info-kind", format = format)
    } else {
        entry.kind_label().to_string()
    };
    match entry.size.filter(|_| !entry.is_dir) {
        Some(size) => format!("{kind} · {}", model::format_size(size)),
        None => kind,
    }
}

/// The info panel.
fn draw_photos_info(canvas: &Canvas, f: &Frame, data: &PhotosInfoData<'_>) {
    let theme = f.theme;
    let panel = f.photos.panel_rect(f.width, f.height);
    if !f.photos.has_panel(f.width, f.height) {
        return;
    }
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(content_ground());
    canvas.draw_rect(panel, &paint);
    // A full point wide, not a device hairline: a single physical pixel of
    // the edge tone reads as barely there on a HiDPI output.
    paint.set_anti_alias(false);
    paint.set_color(theme.control_edge);
    paint.set_stroke_width(1.0);
    canvas.draw_line(
        Point::new(panel.left + 0.5, panel.top),
        Point::new(panel.left + 0.5, panel.bottom),
        &paint,
    );
    paint.set_anti_alias(true);

    canvas.save();
    canvas.clip_rect(panel, ClipOp::Intersect, true);
    if let PhotosInfoData::One {
        entry,
        decoded,
        swatches,
        copied,
        hovered,
        turnable,
        tool_hover,
        video,
        ..
    } = data
    {
        let layout = photos_info_layout(panel, swatches.len());
        match video {
            // Played where the picture would be, transport and all, as the
            // preview column plays it.
            Some(video) => draw_preview_stage(
                canvas,
                theme,
                layout.stage,
                *decoded,
                Some(&video.snapshot()),
                false,
                &entry.icon_chain(),
                0,
            ),
            None => draw_info_stage(canvas, theme, layout.stage, entry, *decoded),
        }
        for (i, (rect, turn)) in layout.tools.iter().zip(PHOTOS_TOOLS).enumerate() {
            draw_photos_tool(
                canvas,
                theme,
                *rect,
                turn,
                *turnable,
                *tool_hover == Some(i),
            );
        }
        for (i, (rect, colour)) in layout.swatches.iter().zip(swatches.iter()).enumerate() {
            // The one under the pointer grows a little and wears a ring: it
            // is something to click, not only a colour to look at.
            let hot = *hovered == Some(i);
            let disc = if hot {
                rect.with_outset((INFO_SWATCH_GROW, INFO_SWATCH_GROW))
            } else {
                *rect
            };
            let mut fill = Paint::default();
            fill.set_anti_alias(true);
            fill.set_color(*colour);
            canvas.draw_oval(disc, &fill);
            let mut edge = Paint::default();
            edge.set_anti_alias(true);
            edge.set_style(otto_kit::skia::paint::Style::Stroke);
            edge.set_stroke_width(1.0);
            edge.set_color(theme.fill_secondary);
            canvas.draw_oval(disc.with_inset((0.5, 0.5)), &edge);
            if hot {
                edge.set_stroke_width(1.5);
                edge.set_color(theme.text_tertiary);
                canvas.draw_oval(disc.with_outset((2.5, 2.5)), &edge);
            }
            // Under it, what a click would copy — or, just after one, that
            // it did.
            let label = if *copied == Some(i) {
                Some(otto_kit::t!("files-photos-info-copied").to_string())
            } else {
                hot.then(|| hex_colour(*colour))
            };
            if let Some(label) = label {
                Label::new(label)
                    .with_style(styles::SUBHEADLINE)
                    .with_color(theme.text_secondary)
                    .centered_at(rect.center_x(), rect.bottom + 12.0)
                    .render(canvas);
            }
        }
    }
    let runs = photos_info_runs(panel, data, theme);
    if let Some(selection) = f.photos_info_selection {
        selection.draw_highlight(canvas, &runs, text_selection_colour(theme));
    }
    for run in &runs {
        run.draw(canvas);
    }
    canvas.restore();
}

/// The highlight behind selected text in the info panels.
pub fn text_selection_colour(theme: &Theme) -> Color {
    accent(theme).with_a(70)
}

/// Every piece of text the Photos info panel shows, placed — what it draws,
/// and what a press or a drag selects from. The swatches' labels are not
/// among them: they are the swatches' own feedback, not facts to copy.
pub fn photos_info_runs(panel: Rect, data: &PhotosInfoData<'_>, theme: &Theme) -> Vec<TextRun> {
    let room = panel.width() - INFO_PAD * 2.0;
    let left = panel.left + INFO_PAD;
    let title = |text: &str, cy: f32| {
        TextRun::at(
            ellipsize(&styles::HEADLINE.font(), text, room),
            styles::HEADLINE,
            theme.text_primary,
            left,
            cy,
        )
        .with_full(text)
    };
    let line = |text: &str, cy: f32| {
        TextRun::at(
            ellipsize(&styles::SUBHEADLINE.font(), text, room),
            styles::SUBHEADLINE,
            theme.text_secondary,
            left,
            cy,
        )
        .with_full(text)
    };
    let mut runs = Vec::new();
    let rows = |runs: &mut Vec<TextRun>, top: f32, rows: Vec<(&str, String)>| {
        let mut cy = top;
        for (key, value) in rows {
            runs.extend(info_row_runs(panel, cy, key, &value, theme));
            cy += INFO_ROW_H;
        }
    };
    let facts = |entry: &Entry, dims: Option<(u32, u32)>| {
        let mut out: Vec<(&str, String)> = Vec::new();
        if let Some((w, h)) = dims {
            out.push((
                otto_kit::t!("files-photos-info-dimensions"),
                format!("{w} × {h}"),
            ));
        }
        if let Some(modified) = entry.modified {
            out.push((
                otto_kit::t!("files-photos-info-modified"),
                model::format_time(modified),
            ));
        }
        if let Some(parent) = entry.path.parent() {
            out.push((
                otto_kit::t!("files-photos-info-where"),
                model::abbreviate_home(parent),
            ));
        }
        out
    };
    match data {
        PhotosInfoData::One {
            entry,
            dims,
            swatches,
            camera,
            ..
        } => {
            let layout = photos_info_layout(panel, swatches.len());
            runs.push(title(&entry.name, layout.name_cy));
            runs.push(line(&info_kind_line(entry), layout.kind_cy));
            // How it was taken goes after its size, before what the disk
            // says about the file.
            let mut all = facts(entry, *dims);
            let at = usize::from(dims.is_some());
            all.splice(at..at, camera.map(shot_rows).unwrap_or_default());
            // When the camera says when it was taken, that is the date that
            // means something: a copy, an unzip or a sync resets the file's
            // own, and a zip stamps 1980.
            if let Some(taken) = camera.and_then(|shot| shot.taken_at) {
                let modified = otto_kit::t!("files-photos-info-modified");
                let row = (
                    otto_kit::t!("files-photos-info-taken"),
                    model::format_wall_time(taken),
                );
                match all.iter().position(|(key, _)| *key == modified) {
                    Some(i) => all[i] = row,
                    None => all.push(row),
                }
            }
            rows(&mut runs, layout.rows_cy, all);
        }
        PhotosInfoData::Many { count, bytes } => {
            let cy = panel.top + INFO_PAD + 24.0;
            runs.push(title(
                &otto_kit::t_owned!("files-photos-info-many", count = *count as i64),
                cy,
            ));
            runs.push(line(&model::format_size(*bytes), cy + 22.0));
        }
        PhotosInfoData::Folder { entry, items } => {
            let cy = panel.top + INFO_PAD + 24.0;
            runs.push(title(&entry.name, cy));
            if let Some(items) = items {
                runs.push(line(
                    &otto_kit::t_owned!("files-photos-info-many", count = *items as i64),
                    cy + 22.0,
                ));
            }
            rows(&mut runs, cy + 56.0, facts(entry, None));
        }
        PhotosInfoData::Here { name, summary } => {
            let cy = panel.top + INFO_PAD + 24.0;
            runs.push(title(name, cy));
            runs.push(line(summary, cy + 22.0));
        }
    }
    runs
}

/// The info panel's rows for what the camera wrote down: with what, how,
/// and where.
fn shot_rows(shot: &crate::camera::Shot) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    if let Some(camera) = &shot.camera {
        out.push((otto_kit::t!("files-photos-info-camera"), camera.clone()));
    }
    if let Some(lens) = &shot.lens {
        out.push((otto_kit::t!("files-photos-info-lens"), lens.clone()));
    }
    if let Some(exposure) = shot.exposure_line() {
        out.push((otto_kit::t!("files-photos-info-exposure"), exposure));
    }
    if let Some(location) = shot.location_line() {
        out.push((otto_kit::t!("files-photos-info-location"), location));
    }
    out
}

/// One key/value line: the key on the left in the quieter ink, the value
/// right-aligned and cut short with an ellipsis if it does not fit — which
/// copies whole all the same.
fn info_row_runs(panel: Rect, cy: f32, key: &str, value: &str, theme: &Theme) -> [TextRun; 2] {
    let left = panel.left + INFO_PAD;
    let right = panel.right - INFO_PAD;
    let font = styles::CALLOUT.font();
    let key_run = TextRun::at(key, styles::CALLOUT, theme.text_secondary, left, cy);
    let shown = ellipsize(
        &font,
        value,
        (right - left - key_run.width() - 16.0).max(20.0),
    );
    let mut value_run =
        TextRun::at(shown, styles::CALLOUT, theme.text_primary, right, cy).with_full(value);
    value_run.left = right - value_run.width();
    [key_run, value_run]
}

impl PhotosInfoData<'_> {
    /// What the panel is about, so a text selection made over one file is
    /// not carried onto the next one's facts.
    pub fn subject(&self) -> String {
        match self {
            PhotosInfoData::One { entry, .. } | PhotosInfoData::Folder { entry, .. } => {
                entry.path.to_string_lossy().into_owned()
            }
            PhotosInfoData::Many { count, bytes } => format!("many:{count}:{bytes}"),
            PhotosInfoData::Here { name, .. } => format!("here:{name}"),
        }
    }
}

/// The panel's picture: the decode fitted into a rounded stage, or the
/// file's icon until it lands.
fn draw_info_stage(
    canvas: &Canvas,
    theme: &Theme,
    stage: Rect,
    entry: &Entry,
    decoded: Option<&otto_kit::preview::Preview>,
) {
    let image = match decoded {
        Some(otto_kit::preview::Preview::Pixels { pixels, .. }) => pixels.to_image(),
        _ => None,
    };
    let Some(image) = image else {
        let mut ground = Paint::default();
        ground.set_anti_alias(true);
        ground.set_color(theme.fill_quaternary);
        canvas.draw_rrect(RRect::new_rect_xy(stage, 10.0, 10.0), &ground);
        draw_preview_stage(
            canvas,
            theme,
            stage,
            None,
            None,
            false,
            &entry.icon_chain(),
            0,
        );
        return;
    };
    // Contained, not cropped: this is the one place the whole picture is
    // shown, square-cornered like a print, lifted off the panel by a shadow.
    let (w, h) = (image.width() as f32, image.height() as f32);
    let scale = (stage.width() / w).min(stage.height() / h);
    let fitted = Rect::from_xywh(
        stage.center_x() - w * scale / 2.0,
        stage.center_y() - h * scale / 2.0,
        w * scale,
        h * scale,
    );
    draw_picture_shadow(canvas, fitted);
    canvas.save();
    canvas.clip_rect(fitted, ClipOp::Intersect, true);
    canvas.draw_image_rect_with_sampling_options(
        &image,
        None,
        fitted,
        otto_kit::skia::sampling_options::SamplingOptions::from(
            otto_kit::skia::sampling_options::CubicResampler::mitchell(),
        ),
        &Paint::default(),
    );
    canvas.restore();
    draw_picture_edge(canvas, fitted, 0.0, false);
}

/// One turn or flip button: its glyph, on a rounded ground while the pointer
/// is over it. Dimmed, and with no ground, for a file it cannot turn.
fn draw_photos_tool(
    canvas: &Canvas,
    theme: &Theme,
    rect: Rect,
    turn: crate::orient::Turn,
    enabled: bool,
    hovered: bool,
) {
    if enabled && hovered {
        let mut ground = Paint::default();
        ground.set_anti_alias(true);
        ground.set_color(theme.fill_tertiary);
        canvas.draw_rrect(RRect::new_rect_xy(rect, 8.0, 8.0), &ground);
    }
    let ink = if enabled {
        theme.text_secondary
    } else {
        fade(theme.text_tertiary, 0.5)
    };
    draw_turn_glyph(
        canvas,
        Point::new(
            rect.center_x() - TURN_GLYPH / 2.0,
            rect.center_y() - TURN_GLYPH / 2.0,
        ),
        turn,
        ink,
    );
}

/// The edge of the square a turn or flip glyph is drawn in.
const TURN_GLYPH: f32 = 16.0;

/// A turn or flip glyph, drawn rather than taken from the icon theme: few
/// themes have `object-rotate-*` and `object-flip-*` at all, so the four
/// buttons came from whichever inherited theme did and did not match each
/// other or anything else in the window. Stroked like the breadcrumb chevron.
///
/// Two shapes make all four: the picture with an arrow over its corner,
/// mirrored for the other way round, and two triangles either side of an
/// axis — the original filled, its mirror image outlined — turned on its side
/// for the other flip.
fn draw_turn_glyph(canvas: &Canvas, origin: Point, turn: crate::orient::Turn, ink: Color) {
    use crate::orient::Turn;

    let mut stroke = Paint::default();
    stroke.set_anti_alias(true);
    stroke.set_style(otto_kit::skia::paint::Style::Stroke);
    stroke.set_stroke_width(1.3);
    stroke.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    stroke.set_stroke_join(otto_kit::skia::paint::Join::Round);
    stroke.set_color(ink);

    canvas.save();
    canvas.translate(origin);
    match turn {
        Turn::Left | Turn::FlipHorizontal => {}
        Turn::Right => {
            canvas.translate((TURN_GLYPH, 0.0));
            canvas.scale((-1.0, 1.0));
        }
        // x and y exchanged: the horizontal flip, on its side.
        Turn::FlipVertical => {
            canvas.concat(&otto_kit::skia::Matrix::new_all(
                0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ));
        }
    }

    match turn {
        Turn::Left | Turn::Right => {
            // The picture.
            canvas.draw_rrect(
                RRect::new_rect_xy(Rect::from_ltrb(6.0, 7.0, 14.5, 14.5), 1.8, 1.8),
                &stroke,
            );
            // The arrow, sweeping back over its top-left corner.
            let mut arc = PathBuilder::new();
            arc.move_to(Point::new(11.5, 3.0));
            arc.quad_to(Point::new(3.0, 2.5), Point::new(3.0, 9.5));
            arc.move_to(Point::new(1.0, 7.5));
            arc.line_to(Point::new(3.0, 9.5));
            arc.line_to(Point::new(5.0, 7.5));
            canvas.draw_path(&arc.detach(), &stroke);
        }
        Turn::FlipHorizontal | Turn::FlipVertical => {
            let triangle = |tip: f32, base: f32| {
                let mut path = PathBuilder::new();
                path.move_to(Point::new(tip, 3.5));
                path.line_to(Point::new(tip, 12.5));
                path.line_to(Point::new(base, 12.5));
                path.close();
                path.detach()
            };
            let original = triangle(6.5, 1.5);
            let mut fill = stroke.clone();
            fill.set_style(otto_kit::skia::paint::Style::StrokeAndFill);
            canvas.draw_path(&original, &fill);
            canvas.draw_path(&triangle(9.5, 14.5), &stroke);

            let mut axis = stroke.clone();
            axis.set_stroke_width(1.0);
            axis.set_path_effect(otto_kit::skia::PathEffect::dash(&[1.5, 2.0], 0.0));
            canvas.draw_line((8.0, 1.5), (8.0, 14.5), &axis);
        }
    }
    canvas.restore();
}

/// The soft shadow a picture casts on the panel it is shown in: a blurred
/// dark copy of its rect, dropped a little, drawn before the picture so the
/// picture covers all but what falls outside its edges.
fn draw_picture_shadow(canvas: &Canvas, picture: Rect) {
    if picture.width() < 1.0 || picture.height() < 1.0 {
        return;
    }
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(Color::from_argb(0x55, 0, 0, 0));
    paint.set_mask_filter(otto_kit::skia::MaskFilter::blur(
        otto_kit::skia::BlurStyle::Normal,
        PICTURE_SHADOW_BLUR,
        None,
    ));
    canvas.draw_rect(picture.with_offset((0.0, PICTURE_SHADOW_DROP)), &paint);
}

/// How soft a picture's shadow is, as a blur sigma, and how far it falls.
const PICTURE_SHADOW_BLUR: f32 = 6.0;
const PICTURE_SHADOW_DROP: f32 = 3.0;

const PHOTOS_GROUP_W: f32 = 150.0;
const PHOTOS_SLIDER_W: f32 = 100.0;
/// Room either end of the slider for the small and large picture glyphs
/// that say which way is bigger.
const PHOTOS_SLIDER_GLYPH: f32 = 22.0;
const PHOTOS_CONTROLS_GAP: f32 = 12.0;
/// The room the title keeps past its leading edge. A trailing control that
/// would reach into it is hidden: the size slider first, then the grouping
/// button. Ctrl+=, Ctrl+- and a pinch still size the tiles, and the View
/// menu still groups them.
const HEADER_TITLE_ROOM: f32 = 240.0;

/// Whether a control starting at `left` leaves the title its room.
fn clears_title(left: f32) -> bool {
    left - PHOTOS_CONTROLS_GAP >= title_x() + HEADER_TITLE_ROOM
}

/// The grouping button, left of the view switcher. `None` when it would
/// crowd the title.
pub fn photos_group_rect(width: f32) -> Option<Rect> {
    let switcher = switcher_rect(width);
    let rect = Rect::from_xywh(
        switcher.left - PHOTOS_CONTROLS_GAP - PHOTOS_GROUP_W,
        switcher.top,
        PHOTOS_GROUP_W,
        switcher.height(),
    );
    clears_title(rect.left).then_some(rect)
}

/// The Photos view's size slider's track, left of the grouping button, when
/// the window is wide enough to have one.
pub fn photos_slider_rect(width: f32) -> Option<Rect> {
    zoom_slider_rect(width, true)
}

/// The size slider's track: left of the grouping button when the view has
/// one (`grouped`), left of the view switcher when it does not. `None` when
/// it would crowd the title, and whenever the grouping button it sits beside
/// is hidden.
pub fn zoom_slider_rect(width: f32, grouped: bool) -> Option<Rect> {
    let beside = if grouped {
        photos_group_rect(width)?
    } else {
        switcher_rect(width)
    };
    let right = beside.left - PHOTOS_CONTROLS_GAP - PHOTOS_SLIDER_GLYPH;
    let rect = Rect::from_xywh(
        right - PHOTOS_SLIDER_W,
        beside.top,
        PHOTOS_SLIDER_W,
        beside.height(),
    );
    clears_title(rect.left - PHOTOS_SLIDER_GLYPH).then_some(rect)
}

/// The slider and the grouping button, with the glyphs either side of the
/// slider: a small picture at the small end, a large one at the large end.
fn draw_photos_controls(canvas: &Canvas, f: &Frame, controls: PhotosControls) {
    use otto_kit::components::slider::{self, SliderInteraction};

    let theme = f.theme;
    if let Some(track) = zoom_slider_rect(f.width, controls.group.is_some()) {
        slider::draw(
            canvas,
            track,
            controls.value,
            controls.min,
            controls.max,
            None,
            if controls.sliding {
                SliderInteraction::Pressed
            } else {
                SliderInteraction::Normal
            },
            theme,
        );
        let mut glyph = Paint::default();
        glyph.set_anti_alias(true);
        glyph.set_style(otto_kit::skia::paint::Style::Stroke);
        glyph.set_stroke_width(1.2);
        glyph.set_color(theme.text_secondary);
        let cy = track.center_y();
        for (cx, edge) in [
            (track.left - PHOTOS_SLIDER_GLYPH / 2.0 - 2.0, 8.0),
            (track.right + PHOTOS_SLIDER_GLYPH / 2.0 + 2.0, 13.0),
        ] {
            canvas.draw_rrect(
                RRect::new_rect_xy(
                    Rect::from_xywh(cx - edge / 2.0, cy - edge * 0.4, edge, edge * 0.8),
                    1.5,
                    1.5,
                ),
                &glyph,
            );
        }
    }
    if let (Some(group), Some(rect)) = (controls.group, photos_group_rect(f.width)) {
        field::draw_placed(
            canvas,
            rect,
            group.label(),
            if controls.group_open {
                DropdownInteraction::Open
            } else {
                DropdownInteraction::Normal
            },
            GROUP_PLACEMENT,
            theme,
        );
    }
}

/// Where the picker's location menu opens: under its capsule, a list of
/// places rather than a value.
pub const LOCATION_PLACEMENT: field::Placement = field::Placement::Below;
/// Where the picker's filter menu opens: on the current filter.
pub const FILTER_PLACEMENT: field::Placement = field::Placement::OnValue;
/// Where the Photos view's grouping menu opens: on the current grouping.
pub const GROUP_PLACEMENT: field::Placement = field::Placement::OnValue;

pub const SWITCHER_MODES: [ViewMode; 4] = [
    ViewMode::List,
    ViewMode::Grid,
    ViewMode::Columns,
    ViewMode::Photos,
];

/// Which view the switcher segment at `(x, y)` selects, if any.
pub fn switcher_at(x: f32, y: f32, width: f32) -> Option<ViewMode> {
    if is_desk() {
        return None;
    }
    segmented::segment_at(switcher_rect(width), SWITCHER_MODES.len(), x, y)
        .and_then(|index| SWITCHER_MODES.get(index).copied())
}

pub(crate) fn column_edges(width: f32, widths: ListColumnWidths) -> (f32, f32, f32) {
    let content_w = width - sidebar_w();
    let modified_x = width - CONTENT_PAD - widths.modified;
    let kind_x = modified_x - widths.kind;
    let size_x = kind_x - widths.size;
    let min_name = sidebar_w() + CONTENT_PAD + 120.0;
    if size_x < min_name {
        let spread = (content_w - 140.0).max(90.0) / 3.0;
        let base = sidebar_w() + CONTENT_PAD + 120.0;
        (base, base + spread, base + spread * 2.0)
    } else {
        (size_x, kind_x, modified_x)
    }
}

/// Where the column-name strip draws its dividers, in the gap before the
/// Size, Kind and Modified columns — `None` once the layout has fallen back
/// to the narrow-window spread, whose edges are not real column widths.
fn column_dividers(width: f32, widths: ListColumnWidths) -> Option<[f32; 3]> {
    let (size_x, kind_x, modified_x) = column_edges(width, widths);
    let modified_x_stored = width - CONTENT_PAD - widths.modified;
    if (modified_x - modified_x_stored).abs() > 0.5 {
        return None;
    }
    Some([size_x, kind_x, modified_x].map(|x| x - COLUMN_DIVIDER_GAP))
}

/// The divider the pointer is over, in the column-name strip — `None` once
/// the layout has fallen back to the narrow-window spread (those edges are
/// not draggable, since they are not real column widths).
pub fn column_boundary_at(
    x: f32,
    y: f32,
    width: f32,
    widths: ListColumnWidths,
) -> Option<ColumnBoundary> {
    if !(header_h()..=header_h() + COLUMNS_H).contains(&y) || x < sidebar_w() {
        return None;
    }
    let [size_x, kind_x, modified_x] = column_dividers(width, widths)?;
    for (edge, boundary) in [
        (size_x, ColumnBoundary::Size),
        (kind_x, ColumnBoundary::Kind),
        (modified_x, ColumnBoundary::Modified),
    ] {
        if (x - edge).abs() <= COLUMN_GRAB {
            return Some(boundary);
        }
    }
    None
}

/// The Name column's left edge, in list-view row coordinates — where the
/// text starts, past the icon.
pub(crate) fn name_text_x() -> f32 {
    sidebar_w() + CONTENT_PAD + ICON_SIZE + 10.0
}

/// The `size` width that makes the Name column exactly wide enough for
/// `longest_name` (measured in points), for a double-click on the Name/Size
/// divider — Finder's "fit to content" gesture.
pub fn fit_size_column(width: f32, widths: ListColumnWidths, longest_name: f32) -> f32 {
    let kind_x = width - CONTENT_PAD - widths.modified - widths.kind;
    let desired_size_x = name_text_x() + longest_name + 12.0;
    let max_w = (kind_x - sidebar_w() - CONTENT_PAD).max(COLUMN_MIN_W);
    (kind_x - desired_size_x).clamp(COLUMN_MIN_W, max_w)
}

/// Where an in-place rename's text field sits over row `index` of the list —
/// the same span the name label would otherwise occupy.
pub fn list_rename_rect(
    width: f32,
    list_columns: ListColumnWidths,
    count: usize,
    scroll: f32,
    index: usize,
) -> Rect {
    let row = RowStrip::list(width, count, scroll).rect(index);
    let (size_x, ..) = column_edges(width, list_columns);
    let name_x = name_text_x();
    Rect::from_ltrb(name_x - 4.0, row.top + 3.0, size_x - 8.0, row.bottom - 3.0)
}

/// Where an in-place rename's text field sits over row `index` of Miller
/// pane `depth` — the same span the name label would otherwise occupy.
pub fn miller_rename_rect(
    height: f32,
    pan: f32,
    miller: &MillerWidths,
    depth: usize,
    count: usize,
    scroll: f32,
    index: usize,
    is_dir: bool,
) -> Rect {
    let pane = miller_pane_rect(depth, height, pan, miller);
    let row = RowStrip::miller(pane, count, scroll).rect(index);
    let name_x = row.left + 14.0 + MILLER_ICON_SIZE + MILLER_ICON_GAP;
    let trailing = if is_dir { 24.0 } else { 8.0 };
    Rect::from_ltrb(
        name_x - 4.0,
        row.top + 3.0,
        row.right - trailing,
        row.bottom - 3.0,
    )
}

/// Where an in-place rename's text field sits over grid cell `index` — over
/// the caption, sized like the selection pill it replaces so the cell does not
/// visibly change shape when the field appears.
pub fn grid_rename_rect(area: Rect, sections: &GridSections, scroll: f32, index: usize) -> Rect {
    grid_rename_rect_over(grid_cell_rect_in(area, sections, index, scroll))
}

/// [`grid_rename_rect`] over a cell already placed: the caption of `cell`.
pub fn grid_rename_rect_over(cell: Rect) -> Rect {
    let center_y = cell.top + 8.0 + grid_icon() + GRID_LABEL_GAP;
    Rect::from_ltrb(
        cell.left + 2.0,
        center_y - GRID_LABEL_INSET - 2.0,
        cell.right - 2.0,
        center_y + GRID_LABEL_LINE + GRID_LABEL_INSET + 2.0,
    )
}

/// A pane's rows, as a uniform-pitch strip in window coordinates with the
/// pane's scroll already subtracted.
///
/// Every consumer of row geometry is derived from this one description — the
/// render walk, the hit test, the keyboard's idea of where a row is, and the
/// Peek anchor — so what is painted and what is clickable cannot drift
/// apart. Because the pitch is fixed the walk is closed-form rather than a
/// fold over the entries, which is what lets a directory of ten thousand
/// files cost a frame no more than one of ten.
#[derive(Debug, Clone, Copy)]
pub struct RowStrip {
    /// Where the rows' content coordinates start in the window: the pane's
    /// top-left, scroll already applied.
    origin: Point,
    width: f32,
    rows: RowLayout,
}

impl RowStrip {
    /// The list view's single strip: full content width, flush under the
    /// column-name band.
    pub fn list(width: f32, count: usize, scroll: f32) -> Self {
        Self {
            origin: Point::new(sidebar_w(), header_h() + COLUMNS_H - scroll),
            width: width - sidebar_w(),
            rows: RowLayout::new(ROW_H, count),
        }
    }

    /// One Miller pane's strip. Rows start a little way down the pane so the
    /// first one does not touch the header hairline.
    pub(crate) fn miller(pane: Rect, count: usize, scroll: f32) -> Self {
        Self {
            origin: Point::new(pane.left, pane.top - scroll),
            width: pane.width(),
            rows: RowLayout::new(ROW_H, count).with_insets(MILLER_ROW_INSET, 0.0),
        }
    }

    pub fn rect(&self, index: usize) -> Rect {
        self.rows
            .rect(index, self.width)
            .with_offset((self.origin.x, self.origin.y))
    }

    /// The row `y` falls on, if any. Rows above the strip and past its last
    /// entry are both misses.
    pub fn index_at(&self, y: f32) -> Option<usize> {
        self.rows.index_at(y - self.origin.y)
    }

    /// The rows that intersect `band` — the visible band of the pane, in the
    /// same window coordinates the rows are placed in.
    ///
    /// Only the vertical extent is compared: a row always spans its pane's
    /// full width, so a horizontal test would reject nothing while risking
    /// rejecting something (a chevron, a date column) that reaches past the
    /// nominal edge. The comparison is inclusive at both ends so a row
    /// resting exactly on an edge survives, along with the stripe or hairline
    /// it contributes there.
    ///
    /// An empty band — a Miller pane panned off screen — yields no rows at
    /// all, which is the whole point: that pane costs nothing.
    pub fn visible(&self, band: Rect) -> std::ops::Range<usize> {
        if band.is_empty() {
            return 0..0;
        }
        self.rows
            .range(band.top - self.origin.y, band.bottom - self.origin.y)
    }
}

/// The entry index under `(x, y)` in list view.
pub fn row_at(x: f32, y: f32, width: f32, height: f32, count: usize, scroll: f32) -> Option<usize> {
    if !content_viewport(width, height, ViewMode::List).contains(Point::new(x, y)) {
        return None;
    }
    RowStrip::list(width, count, scroll).index_at(y)
}

/// The untruncated pane rect, for laying rows out — drawing clips it, but a row
/// must not shift because its pane is half off-screen.
pub fn miller_pane_rect(depth: usize, height: f32, pan: f32, miller: &MillerWidths) -> Rect {
    let left = sidebar_w() + miller.left(depth) - pan;
    Rect::from_ltrb(left, header_h(), left + miller.width(depth), height)
}

/// The preview pane's untruncated rect — a trailing member of the stack, just
/// past the last real column, and its own [`PREVIEW_W`] wide.
pub fn preview_pane_rect(columns_len: usize, height: f32, pan: f32, miller: &MillerWidths) -> Rect {
    let left = sidebar_w() + miller.left(columns_len) - pan;
    Rect::from_ltrb(left, header_h(), left + PREVIEW_W, height)
}

/// What a drag hovering the window would drop onto, so it can be outlined.
///
/// Carries only what the view needs to find the rect again — the path the drop
/// would land in is the application's business, not the drawing's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropHighlight {
    /// A directory row or cell, which the files would go *into*.
    Row { depth: usize, index: usize },
    /// A pane's own directory: the drag is over its background, not any row.
    Pane { depth: usize },
    /// A sidebar place.
    Place { index: usize },
    /// A gap between sidebar places, where a dropped folder would be added.
    PlaceGap { slot: usize },
    /// The desk's free placement: the slot the dragged icon would land on.
    Slot { slot: usize },
}

/// `rect` cut down to `clip`, or `None` when the two do not meet.
fn clipped_to(rect: Rect, clip: Rect) -> Option<Rect> {
    let mut out = rect;
    out.intersect(clip).then_some(out)
}

/// Where [`DropHighlight`] should be outlined, in window coordinates.
///
/// Runs the hit tests backwards — same strips, same pane rects — so the
/// outline lands exactly on the thing the drop will act on, in every view.
pub fn drop_highlight_rect(f: &Frame, target: DropHighlight) -> Option<Rect> {
    match target {
        DropHighlight::Place { index } => (index < f.places.len()).then(|| place_rect(index)),
        DropHighlight::PlaceGap { slot } => (slot <= f.places.len()).then(|| place_gap_rect(slot)),
        DropHighlight::Slot { slot } => {
            let grid = grid_area(f.width, f.height, f.pan);
            let scroll = f.panes.first().map_or(0.0, |pane| pane.scroll);
            let cell = grid_slot_rect(grid, slot, scroll);
            let icon = entry_icon_rect(cell, ViewMode::Grid);
            clipped_to(grid_icon_highlight_rect(cell, icon.top), grid)
        }
        DropHighlight::Pane { depth } => {
            let viewport = content_viewport(f.width, f.height, f.mode);
            let pane = match f.mode {
                ViewMode::Columns => miller_pane_rect(depth, f.height, f.pan, &f.miller),
                // One pane fills the content area in the flat views.
                _ => viewport,
            };
            // On the pane's own edges, where the divider between columns runs.
            // Held inside them the ring crosses the rows instead of bounding
            // them, which reads as a box drawn over the content rather than as
            // the column being picked out. Square corners need no room to
            // curve, so there is nothing to hold it off the edge for.
            clipped_to(pane, viewport)
        }
        DropHighlight::Row { depth, index } => {
            let pane = f.panes.get(depth)?;
            let grid = grid_area(f.width, f.height, f.pan);
            let rect = match f.mode {
                ViewMode::Grid => f
                    .desk_overflow
                    .and_then(|overflow| overflow.entry_rect(index))
                    .unwrap_or_else(|| {
                        grid_cell_rect_in(grid, f.grid_sections, index, pane.scroll)
                    }),
                ViewMode::Photos => {
                    f.photos
                        .tile_rect(f.photos.area(f.width, f.height), index, pane.scroll)
                }
                ViewMode::List => {
                    RowStrip::list(f.width, pane.entries.len(), pane.scroll).rect(index)
                }
                ViewMode::Columns => {
                    let full = miller_pane_rect(depth, f.height, f.pan, &f.miller);
                    RowStrip::miller(full, pane.entries.len(), pane.scroll).rect(index)
                }
            };
            // A row scrolled out from under the pointer has no outline rather
            // than one drawn over the header.
            clipped_to(rect, content_viewport(f.width, f.height, f.mode))
        }
    }
}

/// Outline what the drop would land in.
///
/// Drawn on the window canvas after the panes, which puts it over the rows in
/// the list and the grid. In column view the rows are the columns' own
/// surfaces, over this canvas; their bands are transparent between rows, so
/// the outline shows through everywhere a row does not cover it.
fn draw_drop_highlight(canvas: &Canvas, f: &Frame) {
    let Some(target) = f.drop_target else {
        return;
    };
    let Some(rect) = drop_highlight_rect(f, target) else {
        return;
    };
    if rect.is_empty() {
        return;
    }

    // Where a new sidebar row will go: an insertion line in the accent, with
    // a small ring at its leading end so it reads as "here" rather than as a
    // divider that was always there.
    if let DropHighlight::PlaceGap { .. } = target {
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_color(accent_light(f.theme));
        let radius = rect.height() / 2.0;
        canvas.draw_rrect(RRect::new_rect_xy(rect, radius, radius), &paint);
        paint.set_style(otto_kit::skia::paint::Style::Stroke);
        paint.set_stroke_width(2.0);
        canvas.draw_circle(Point::new(rect.left, rect.center_y()), 3.5, &paint);
        return;
    }

    // Where a placed icon will land: a faint wash in the icon's own shape,
    // a hint rather than a target, since nothing goes into it.
    if let DropHighlight::Slot { .. } = target {
        let mut wash = Paint::default();
        wash.set_anti_alias(true);
        wash.set_color(Color::WHITE.with_a(46));
        let radius = drop_ring_radius(f.mode, target);
        canvas.draw_rrect(RRect::new_rect_xy(rect, radius, radius), &wash);
        return;
    }

    // The ring alone. A wash inside it as well says the same thing twice, and
    // over a pane it tints a whole column of rows to point at one target.
    let mut ring = Paint::default();
    ring.set_anti_alias(true);
    ring.set_style(otto_kit::skia::paint::Style::Stroke);
    // Inset by half the stroke: a centred stroke on the rect's own edge would
    // spill a pixel outside it, over the neighbouring row.
    ring.set_stroke_width(2.0);
    ring.set_color(accent_light(f.theme));

    let radius = drop_ring_radius(f.mode, target);
    if radius > 0.0 {
        canvas.draw_rrect(
            RRect::new_rect_xy(rect.with_inset((1.0, 1.0)), radius, radius),
            &ring,
        );
    } else {
        canvas.draw_rect(rect.with_inset((1.0, 1.0)), &ring);
    }
}

/// The corner radius of the drop ring: the shape of the thing it outlines.
///
/// A Miller column and a pane have square edges, and a rounded ring drawn
/// around one reads as a different object floating over it rather than as that
/// column being picked out — those stay square. A grid cell and a sidebar place
/// are rounded shapes with a rounded highlight of their own, and a square ring
/// around either reads as a box that missed.
fn drop_ring_radius(mode: ViewMode, target: DropHighlight) -> f32 {
    match target {
        // The same radius the place's own selection is drawn with.
        DropHighlight::Place { .. } => 6.0,
        // Drawn as a line of its own, never as a ring.
        DropHighlight::PlaceGap { .. } => 0.0,
        // A cell in the grid; a band abutting its neighbours anywhere else.
        DropHighlight::Row { .. } if mode == ViewMode::Grid => 8.0,
        DropHighlight::Row { .. } if mode == ViewMode::Photos => PHOTOS_RADIUS,
        DropHighlight::Row { .. } | DropHighlight::Pane { .. } => 0.0,
        // The icon's own selection shape, where the icon will land.
        DropHighlight::Slot { .. } => 8.0,
    }
}

/// One list-view row's rect, in window coordinates.
///
/// The strip the hit test uses, read forwards — so a caller that knows which
/// row was hit can find out where it is without rebuilding a frame.
pub fn list_row_rect(width: f32, count: usize, index: usize, scroll: f32) -> Rect {
    RowStrip::list(width, count, scroll).rect(index)
}

/// One Miller row's rect, in window coordinates.
pub fn miller_row_rect(
    depth: usize,
    height: f32,
    pan: f32,
    miller: &MillerWidths,
    count: usize,
    index: usize,
    scroll: f32,
) -> Rect {
    let pane = miller_pane_rect(depth, height, pan, miller);
    RowStrip::miller(pane, count, scroll).rect(index)
}

/// The picture carried under the cursor while files are being dragged.
///
/// Sized for one row's worth of content: an icon, the name beside it, and a
/// count when more than one file is travelling. Its top-left corner is where
/// the pointer is, so the card reads as something held rather than something
/// the cursor is inside.
pub const DRAG_IMAGE_W: f32 = 240.0;
pub const DRAG_IMAGE_H: f32 = 36.0;

/// One file travelling in a drag: where its picture starts, and what to draw.
///
/// The start is where the entry actually is on screen, as an offset inside the
/// drag image. The end is the pile under the cursor. Between the two is the
/// gather — see [`draw_drag_gather`].
#[derive(Clone)]
pub struct DragItem {
    pub entry: Entry,
    pub thumb: Option<otto_kit::skia::Image>,
    /// Top-left of this item's picture at the moment the drag began, relative
    /// to the drag image's own origin.
    pub start: (f32, f32),
}

/// How many pictures a drag shows at most.
///
/// The cap is about the surface as much as the clutter: the drag image is one
/// surface whose size is the bounding box of the pictures, so an uncapped
/// selection would ask for one as tall as the listing. Since the ones shown
/// are those nearest the grab, the box stays within this many rows of it
/// however large the selection is. The badge counts them all.
pub const DRAG_ITEMS_MAX: usize = 50;

/// The count badge's box, and how far it sits off the cursor.
const DRAG_BADGE_H: f32 = 20.0;
const DRAG_BADGE_GAP: f32 = 6.0;

/// The width of a badge showing `count`.
pub fn drag_badge_width(count: usize) -> f32 {
    18.0 + count.to_string().len() as f32 * 8.0
}

/// The drag image: the files being carried, each drawn where it sits in the
/// listing, and a count at the cursor.
///
/// No pile and no gathering. The files keep the places and the alignment they
/// have in the view they came from, so what lifts off the listing looks like
/// the rows that were selected — which is what says *which* files are moving.
/// The badge is the only thing added, and it rides the cursor rather than the
/// files, at its bottom right where it covers neither the names nor whatever
/// the drag is being held over.
pub fn draw_drag_image(
    canvas: &Canvas,
    theme: &Theme,
    mode: ViewMode,
    items: &[DragItem],
    anchor: (f32, f32),
    count: usize,
) {
    canvas.clear(Color::TRANSPARENT);

    for item in items {
        canvas.save();
        canvas.translate(item.start);
        draw_drag_entry(canvas, theme, mode, &item.entry, item.thumb.as_ref());
        canvas.restore();
    }

    if count > 1 {
        let width = drag_badge_width(count);
        let badge = Rect::from_xywh(
            anchor.0 + DRAG_BADGE_GAP,
            anchor.1 + DRAG_BADGE_GAP,
            width,
            DRAG_BADGE_H,
        );
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        // Red, not the accent: the names travelling under it are highlighted
        // in the accent, and a badge in the same colour reads as one more of
        // them instead of as the count of them.
        paint.set_color(theme.accent_red);
        canvas.draw_rrect(
            RRect::new_rect_xy(badge, DRAG_BADGE_H / 2.0, DRAG_BADGE_H / 2.0),
            &paint,
        );

        Label::new(count.to_string())
            .with_style(styles::FOOTNOTE_EMPHASIZED)
            .with_color(Color::WHITE)
            .centered_on(badge.center_x(), badge.center_y())
            .render(canvas);
    }
}

/// One travelling file: its icon, and its name on a highlight.
///
/// The highlight is behind the *name* only. The icon carries its own shape and
/// a block of colour behind it just muddies it; the name is text over whatever
/// the drag is passing across, and it needs the ground to stay readable.
fn draw_drag_entry(
    canvas: &Canvas,
    theme: &Theme,
    mode: ViewMode,
    entry: &Entry,
    thumb: Option<&otto_kit::skia::Image>,
) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    let font = styles::BODY_EMPHASIZED.font();

    match mode {
        // A picture picked up out of the wall travels as a grid cell: the
        // tile's own shape is the row it sat in, not the thing in hand.
        ViewMode::Grid | ViewMode::Photos => {
            let cell = Rect::from_wh(cell_w(), cell_h());
            let icon_top = cell.top + 8.0;
            let icon_box = Rect::from_xywh(
                cell.center_x() - grid_icon() / 2.0,
                icon_top,
                grid_icon(),
                grid_icon(),
            );
            if let Some(image) = thumb {
                draw_thumbnail(canvas, image, icon_box, false);
            } else {
                let chain = entry.icon_chain();
                let refs: Vec<&str> = chain.iter().map(String::as_str).collect();
                if let Some(image) = icons::cached_icon_chain_at(
                    &refs,
                    device_px(canvas, grid_icon()),
                    icons::FULL_COLOUR_SIZE,
                ) {
                    icons::draw_icon(canvas, &image, icon_box, &Paint::default());
                }
            }
            if entry.is_symlink {
                draw_link_badge(canvas, icon_box, false);
            }

            // The caption on its pill, the way a selected cell wears it.
            let center_y = icon_top + grid_icon() + GRID_LABEL_GAP;
            let (first, second) = split_label(&entry.name, 13);
            let caption = grid_label_style().font();
            let text_w = caption
                .measure_str(&first, None)
                .0
                .max(caption.measure_str(&second, None).0);
            let width = (text_w + 12.0).min(cell.width() - 4.0);
            let lines = if second.is_empty() {
                0.0
            } else {
                GRID_LABEL_LINE
            };
            paint.set_color(accent(theme));
            canvas.draw_rrect(
                RRect::new_rect_xy(
                    Rect::from_xywh(
                        cell.center_x() - width / 2.0,
                        center_y - GRID_LABEL_INSET,
                        width,
                        lines + GRID_LABEL_INSET * 2.0,
                    ),
                    5.0,
                    5.0,
                ),
                &paint,
            );
            for (line, offset) in [(first.as_str(), 0.0), (second.as_str(), GRID_LABEL_LINE)] {
                if line.is_empty() {
                    continue;
                }
                Label::new(line)
                    .with_style(grid_label_style())
                    .with_color(Color::WHITE)
                    .centered_at(cell.center_x(), center_y + offset)
                    .render(canvas);
            }
        }
        ViewMode::List | ViewMode::Columns => {
            // The row's own alignment: the icon where the listing puts it, and
            // the name the same distance after it.
            let lead = row_icon_lead(mode);
            let center_y = ROW_H / 2.0;
            let side = if mode == ViewMode::Columns {
                MILLER_ICON_SIZE
            } else {
                ICON_SIZE
            };
            draw_row_icon(
                canvas,
                &entry.icon_chain(),
                Rect::from_xywh(lead, center_y - side / 2.0, side, side),
                false,
                entry.is_symlink,
                thumb,
                mode == ViewMode::Columns,
            );

            let name_x = lead
                + side
                + if mode == ViewMode::List {
                    10.0
                } else {
                    MILLER_ICON_GAP
                };
            let name = ellipsize(&font, &entry.name, DRAG_IMAGE_W - name_x);
            let width = font.measure_str(&name, None).0;

            paint.set_color(accent(theme));
            canvas.draw_rrect(
                RRect::new_rect_xy(
                    Rect::from_xywh(name_x - 6.0, center_y - 9.0, width + 12.0, 18.0),
                    5.0,
                    5.0,
                ),
                &paint,
            );

            Label::new(name)
                .with_style(styles::BODY_EMPHASIZED)
                .with_color(Color::WHITE)
                .centered_on(name_x, center_y)
                .render(canvas);
        }
    }
}

/// Where the icon starts inside a row of `mode`, measured from the row's left
/// edge — the same inset the listing draws it at, so a travelling row lines up
/// with the one it lifted off.
fn row_icon_lead(mode: ViewMode) -> f32 {
    match mode {
        ViewMode::List => CONTENT_PAD,
        ViewMode::Columns => 14.0,
        ViewMode::Grid | ViewMode::Photos => 0.0,
    }
}

/// Where the icon starts inside a row-shaped travelling picture.
/// The size of the drag image for `mode`. What the cursor carries is the thing
/// that was picked up, so the icon grid carries a cell and the row views carry
/// a row-shaped card.
pub fn drag_image_size(mode: ViewMode) -> (f32, f32) {
    match mode {
        ViewMode::Grid | ViewMode::Photos => (cell_w(), cell_h()),
        ViewMode::List | ViewMode::Columns => (DRAG_IMAGE_W, DRAG_IMAGE_H),
    }
}

/// Which pane and row is under `(x, y)` in Miller view.
pub fn miller_at(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    columns: &[Column],
    counts: &[usize],
    pan: f32,
    miller: &MillerWidths,
) -> Option<(usize, Option<usize>)> {
    if !content_viewport(width, height, ViewMode::Columns).contains(Point::new(x, y)) {
        return None;
    }
    for depth in 0..columns.len() {
        let pane = miller_pane_rect(depth, height, pan, miller);
        if x < pane.left || x >= pane.right {
            continue;
        }
        let strip = RowStrip::miller(pane, counts[depth], columns[depth].scroll.offset());
        return Some((depth, strip.index_at(y)));
    }
    None
}

/// How far the stack must be panned to bring the pane spanning
/// `[left, left + pane_w)` fully into a `width`-wide viewport.
fn pan_for(left: f32, pane_w: f32, width: f32, current: f32) -> f32 {
    let visible = width - sidebar_w();
    let right = left + pane_w;
    if right - current > visible {
        (right - visible).max(0.0)
    } else if left < current {
        left
    } else {
        current
    }
}

/// How far the Miller stack must be panned to keep pane `depth` in view.
pub fn miller_pan_for(depth: usize, width: f32, current: f32, miller: &MillerWidths) -> f32 {
    pan_for(miller.left(depth), miller.width(depth), width, current)
}

/// How far the stack must be panned to bring the preview pane — sitting
/// right after the last of `columns_len` real columns — fully into view.
/// The same gesture [`miller_pan_for`] performs for a freshly opened column.
pub fn preview_pan_for(columns_len: usize, width: f32, current: f32, miller: &MillerWidths) -> f32 {
    pan_for(miller.left(columns_len), PREVIEW_W, width, current)
}

/// Total width the whole stack wants: every real column, plus the preview
/// pane's own width when one is showing.
pub fn miller_content_width(depth: usize, miller: &MillerWidths, preview_w: f32) -> f32 {
    miller.left(depth) + preview_w
}

/// Is the pointer on the draggable edge between two Miller panes? Returns the
/// depth of the pane whose right edge was grabbed, the one pane a drag of
/// that divider resizes.
pub fn miller_boundary_at(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    pan: f32,
    pane_count: usize,
    miller: &MillerWidths,
) -> Option<usize> {
    if !(header_h()..=height).contains(&y) || x < sidebar_w() {
        return None;
    }
    let viewport_right = width;
    (0..pane_count).find(|&depth| {
        let pane = miller_pane_rect(depth, height, pan, miller);
        pane.right >= sidebar_w()
            && pane.right <= viewport_right
            && (x - pane.right).abs() <= COLUMN_GRAB
    })
}

pub fn column_at(x: f32, y: f32, width: f32, widths: ListColumnWidths) -> Option<SortKey> {
    if !(header_h()..=header_h() + COLUMNS_H).contains(&y) || x < sidebar_w() {
        return None;
    }
    let (size_x, kind_x, modified_x) = column_edges(width, widths);
    Some(if x >= modified_x {
        SortKey::Modified
    } else if x >= kind_x {
        SortKey::Kind
    } else if x >= size_x {
        SortKey::Size
    } else {
        SortKey::Name
    })
}

pub fn content_height(count: usize) -> f32 {
    RowLayout::new(ROW_H, count).length()
}

/// The scrolling viewport of one pane, whichever view is on.
///
/// In list and grid views there is one pane and it is the whole content area;
/// in Miller view each column scrolls on its own, so each gets its own strip.
/// This is what a pane's [`ScrollView`](otto_kit::components::scroll::ScrollView)
/// is given as its viewport, so it clamps, bands and reveals against the pane
/// the pointer is actually over.
pub fn pane_viewport(
    width: f32,
    height: f32,
    mode: ViewMode,
    depth: usize,
    pan: f32,
    miller: &MillerWidths,
) -> Rect {
    match mode {
        ViewMode::List | ViewMode::Grid | ViewMode::Photos => content_viewport(width, height, mode),
        ViewMode::Columns => {
            let mut pane = miller_pane_rect(depth, height, pan, miller);
            // Clipped to what is actually on screen: a pane panned half out of
            // the window must not put its scrollbar under the sidebar.
            if !pane.intersect(content_viewport(width, height, mode)) {
                return Rect::new_empty();
            }
            pane
        }
    }
}

// ---------------------------------------------------------------------------
// The path bar
// ---------------------------------------------------------------------------
//
// A breadcrumb strip along the bottom of the window, spelling out where the
// selection actually is. The header says where the *window* is, and in Miller
// view — where the thing selected can be three columns back — that is not the
// same answer. Geometry first, drawing second, and the hit test reads the same
// rects the paint does, like every other control in this file.

/// The strip's height. Small: it is a caption on the window, not a control
/// surface, and every point it takes is a point of listing.
pub const PATH_BAR_H: f32 = 28.0;
/// What the trail keeps from the strip's leading and trailing edges.
const PATH_BAR_PAD: f32 = 12.0;
const PATH_BAR_ICON: f32 = 15.0;
/// Icon to its own label.
const PATH_BAR_GAP: f32 = 5.0;
/// The chevron cell between one crumb and the next.
const PATH_BAR_SEP: f32 = 16.0;

/// One component of the path the bar spells out.
pub struct PathCrumb {
    pub label: String,
    /// Icon names, best first — the entry's own chain for the leaf, the plain
    /// folder icon for every directory above it.
    pub icon: Vec<String>,
    /// Where a click on this crumb goes. Only directories are clickable; the
    /// leaf of a file's path is a label and nothing more.
    pub path: std::path::PathBuf,
    pub is_dir: bool,
    /// The leaf file's modification time, which its thumbnail is keyed on;
    /// `None` on every directory crumb.
    pub modified: Option<std::time::SystemTime>,
}

/// The strip itself, beside the sidebar and above the picker's action row —
/// the sidebar is one column of material running the full height of the
/// window, so the bar starts where it ends, the way the header does.
pub fn path_bar_rect(width: f32, window_height: f32, footer: f32) -> Rect {
    let bottom = window_height - footer;
    Rect::from_ltrb(sidebar_w(), bottom - PATH_BAR_H, width, bottom)
}

/// One crumb's width: its icon, the gap, and its name.
fn crumb_w(crumb: &PathCrumb) -> f32 {
    PATH_BAR_ICON + PATH_BAR_GAP + styles::SUBHEADLINE.font().measure_str(&crumb.label, None).0
}

/// Where each crumb sits, in window coordinates.
///
/// Laid out from the left, and shifted left by the overflow when the trail is
/// longer than the strip: what the eye needs is the *end* of the path — the
/// file and the folder holding it — so it is the root that runs off the edge,
/// under the clip [`draw_path_bar`] takes.
pub fn path_crumb_rects(
    crumbs: &[PathCrumb],
    width: f32,
    window_height: f32,
    footer: f32,
) -> Vec<Rect> {
    let bar = path_bar_rect(width, window_height, footer);
    let total: f32 = crumbs.iter().map(crumb_w).sum::<f32>()
        + PATH_BAR_SEP * crumbs.len().saturating_sub(1) as f32;
    let room = (bar.width() - PATH_BAR_PAD * 2.0).max(0.0);
    let mut x = bar.left + PATH_BAR_PAD + (room - total).min(0.0);

    crumbs
        .iter()
        .map(|crumb| {
            let w = crumb_w(crumb);
            let rect = Rect::from_ltrb(x, bar.top + 2.0, x + w, bar.bottom - 2.0);
            x += w + PATH_BAR_SEP;
            rect
        })
        .collect()
}

/// Which crumb is under `(x, y)`, if it is one that leads anywhere.
pub fn path_crumb_at(
    x: f32,
    y: f32,
    crumbs: &[PathCrumb],
    width: f32,
    window_height: f32,
    footer: f32,
) -> Option<usize> {
    let point = Point::new(x, y);
    if !path_bar_rect(width, window_height, footer).contains(point) {
        return None;
    }
    path_crumb_rects(crumbs, width, window_height, footer)
        .iter()
        .position(|rect| rect.contains(point))
        .filter(|&index| crumbs[index].is_dir)
}

/// Where the strip's caption ends and the trail must stop: the bar's right
/// edge less the caption and its padding, or the bar's right edge when there
/// is no caption.
pub fn path_bar_trail_right(bar: Rect, note: Option<&str>) -> f32 {
    match note {
        Some(note) => {
            let width = styles::SUBHEADLINE_EMPHASIZED
                .font()
                .measure_str(note, None)
                .0;
            bar.right - PATH_BAR_PAD - width - PATH_BAR_PAD
        }
        None => bar.right,
    }
}

fn draw_path_bar(canvas: &Canvas, f: &Frame) {
    if f.path_bar.is_empty() && f.path_bar_note.is_none() {
        return;
    }
    let theme = f.theme;
    let bar = path_bar_rect(f.width, f.window_h(), f.footer);
    let rects = path_crumb_rects(&f.path_bar, f.width, f.window_h(), f.footer);

    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    // The hairline is what separates the strip from the file area; the strip's
    // own ground is the scene layer's material, the same one the header sits
    // on.
    paint.set_color(theme.fill_tertiary);
    paint.set_stroke_width(1.0);
    canvas.draw_line(
        Point::new(bar.left, bar.top),
        Point::new(bar.right, bar.top),
        &paint,
    );

    // The selection count, at the trailing end, in the trail's quieter tone:
    // a fact about the listing, not a step through it.
    if let Some(note) = f.path_bar_note.as_deref() {
        let width = styles::SUBHEADLINE_EMPHASIZED
            .font()
            .measure_str(note, None)
            .0;
        Label::new(note)
            .with_style(styles::SUBHEADLINE_EMPHASIZED)
            .with_color(theme.text_secondary)
            .centered_on(bar.right - PATH_BAR_PAD - width, bar.center_y())
            .render(canvas);
    }
    if f.path_bar.is_empty() {
        return;
    }

    canvas.save();
    // The trail stops short of the caption rather than running under it.
    let trail = Rect::from_ltrb(
        bar.left,
        bar.top,
        path_bar_trail_right(bar, f.path_bar_note.as_deref()),
        bar.bottom,
    );
    canvas.clip_rect(trail, ClipOp::Intersect, true);

    let last = f.path_bar.len() - 1;
    for (index, (crumb, rect)) in f.path_bar.iter().zip(&rects).enumerate() {
        // The leaf is what the bar is about; everything above it is the way
        // there, and reads one step quieter.
        let leading = index < last;
        let tone = if leading {
            theme.text_secondary
        } else {
            theme.text_primary
        };

        if f.path_crumb_hover == Some(index) {
            paint.set_style(otto_kit::skia::paint::Style::Fill);
            paint.set_color(theme.material_highlight);
            let pad = Rect::from_ltrb(rect.left - 5.0, rect.top, rect.right + 5.0, rect.bottom);
            canvas.draw_rrect(RRect::new_rect_xy(pad, 5.0, 5.0), &paint);
        }

        let names: Vec<&str> = crumb.icon.iter().map(String::as_str).collect();
        let dst = Rect::from_xywh(
            rect.left,
            rect.center_y() - PATH_BAR_ICON / 2.0,
            PATH_BAR_ICON,
            PATH_BAR_ICON,
        );
        // A file with a preview shows it, as the listing does.
        let thumb = (!crumb.is_dir)
            .then(|| f.thumbs?.image(&crumb.path, crumb.modified))
            .flatten();
        let file_icon = (!crumb.is_dir && thumb.is_none())
            .then(|| {
                icons::cached_icon_chain_at(
                    &names,
                    device_px(canvas, PATH_BAR_ICON),
                    icons::FULL_COLOUR_SIZE,
                )
            })
            .flatten();
        if let Some(image) = thumb {
            draw_thumbnail(canvas, image, dst, false);
        } else if let Some(image) = file_icon {
            // A file is shown as the listing shows it, in its own colours:
            // its icon says what kind of file it is, which a monochrome
            // outline loses.
            icons::draw_icon(canvas, &image, dst, &Paint::default());
        } else if let Some(image) =
            icons::cached_glyph_chain(&names, device_px(canvas, PATH_BAR_ICON), Color::BLACK)
        {
            // Otto's own glyph where it has one. Recoloured the way the
            // sidebar's places are, and for the same reason: at this size the
            // theme's art is a monochrome outline baked at whatever tone its
            // author chose, which is rarely one that survives both colour
            // schemes.
            let mut icon_paint = Paint::default();
            icon_paint.set_color_filter(otto_kit::skia::color_filters::blend(
                tone,
                otto_kit::skia::BlendMode::SrcIn,
            ));
            icons::draw_icon(canvas, &image, dst, &icon_paint);
        }

        Label::new(&crumb.label)
            .with_style(if leading {
                styles::SUBHEADLINE
            } else {
                styles::SUBHEADLINE_EMPHASIZED
            })
            .with_color(tone)
            .centered_on(rect.left + PATH_BAR_ICON + PATH_BAR_GAP, rect.center_y())
            .render(canvas);

        if leading {
            draw_crumb_chevron(
                canvas,
                rect.right + PATH_BAR_SEP / 2.0,
                bar.center_y(),
                theme,
            );
        }
    }

    canvas.restore();
}

/// The light shadow a bar casts down onto what scrolls under it, from `edge`.
///
/// Painted over the files rather than by the bar's layer: the files are drawn
/// after the panels, and would cover a shadow the layer cast.
fn draw_edge_shadow(canvas: &Canvas, left: f32, right: f32, edge: f32) {
    let Some(shader) = otto_kit::skia::gradient_shader::linear(
        (Point::new(0.0, edge), Point::new(0.0, edge + 6.0)),
        [Color::from_argb(10, 0, 0, 0), Color::from_argb(0, 0, 0, 0)].as_slice(),
        None,
        otto_kit::skia::TileMode::Clamp,
        None,
        None,
    ) else {
        return;
    };
    let mut shade = Paint::default();
    shade.set_shader(shader);
    canvas.draw_rect(Rect::from_ltrb(left, edge, right, edge + 6.0), &shade);
}

/// The separator: a chevron rather than a slash, so the trail reads as steps
/// taken rather than as a path typed out.
fn draw_crumb_chevron(canvas: &Canvas, cx: f32, cy: f32, theme: &Theme) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(otto_kit::skia::paint::Style::Stroke);
    paint.set_stroke_width(1.2);
    paint.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    paint.set_stroke_join(otto_kit::skia::paint::Join::Round);
    paint.set_color(theme.text_tertiary);

    let mut path = PathBuilder::new();
    path.move_to(Point::new(cx - 2.0, cy - 3.5));
    path.line_to(Point::new(cx + 1.5, cy));
    path.line_to(Point::new(cx - 2.0, cy + 3.5));
    canvas.draw_path(&path.detach(), &paint);
}

// ---------------------------------------------------------------------------
// The picker's action row
// ---------------------------------------------------------------------------
//
// Geometry first, drawing second, and the hit test reads the same rects the
// paint does — the shape every other control in this file takes.

const FOOTER_PAD: f32 = 20.0;
const FOOTER_BTN_H: f32 = 30.0;
const FOOTER_BTN_MIN_W: f32 = 92.0;
const FOOTER_BTN_RADIUS: f32 = 8.0;
const FOOTER_FILTER_W: f32 = 220.0;

/// The action row's own strip, below the file area.
pub fn footer_rect(width: f32, window_height: f32) -> Rect {
    Rect::from_ltrb(0.0, window_height - FOOTER_H, width, window_height)
}

/// The accept button, hard against the right edge.
pub fn footer_accept_rect(width: f32, window_height: f32) -> Rect {
    let cy = window_height - FOOTER_H / 2.0;
    Rect::from_ltrb(
        width - FOOTER_PAD - FOOTER_BTN_MIN_W,
        cy - FOOTER_BTN_H / 2.0,
        width - FOOTER_PAD,
        cy + FOOTER_BTN_H / 2.0,
    )
}

/// Cancel, to the accept button's left.
pub fn footer_cancel_rect(width: f32, window_height: f32) -> Rect {
    let accept = footer_accept_rect(width, window_height);
    Rect::from_ltrb(
        accept.left - 10.0 - FOOTER_BTN_MIN_W,
        accept.top,
        accept.left - 10.0,
        accept.bottom,
    )
}

/// The filter control, on the left where the sidebar ends: the kit's
/// pop-up button at its own height, centred on the row like the buttons.
pub fn footer_filter_rect(window_height: f32) -> Rect {
    let cy = window_height - FOOTER_H / 2.0;
    Rect::from_ltrb(
        sidebar_w() + FOOTER_PAD,
        cy - field::HEIGHT / 2.0,
        sidebar_w() + FOOTER_PAD + FOOTER_FILTER_W,
        cy + field::HEIGHT / 2.0,
    )
}

/// What the action row has under `(x, y)`, if anything.
///
/// `window_height` is the whole window, not the file area. Takes the facts
/// it needs rather than a [`FooterData`], so a caller can hit-test without
/// holding a borrow of the state it is about to mutate.
pub fn footer_at(
    x: f32,
    y: f32,
    width: f32,
    window_height: f32,
    filter_count: usize,
) -> Option<FooterButton> {
    let point = Point::new(x, y);

    if footer_accept_rect(width, window_height).contains(point) {
        return Some(FooterButton::Accept);
    }
    if footer_cancel_rect(width, window_height).contains(point) {
        return Some(FooterButton::Cancel);
    }
    if filter_count > 0 && footer_filter_rect(window_height).contains(point) {
        return Some(FooterButton::Filter);
    }
    None
}

/// The name row's band, above the buttons: a labelled field and, under it,
/// room for the one line that says why accept is disabled.
pub const FOOTER_NAME_H: f32 = 58.0;
const FOOTER_NAME_LABEL_W: f32 = 76.0;
const FOOTER_NAME_FIELD_H: f32 = 30.0;

/// What the name row's label keeps between itself and the field, once it is
/// wide enough to push it.
const FOOTER_NAME_LABEL_GAP: f32 = 10.0;

/// How far the field starts from the label's own left edge.
///
/// `FOOTER_NAME_LABEL_W` was measured off "Save As:" and left at that, so
/// every longer translation ran under the field — "Salva con nome:" is half as
/// wide again. The label now buys its own room, and the constant stays as a
/// floor: a locale short enough to fit lands the field exactly where it always
/// did, and only a long one moves it.
fn footer_name_label_w() -> f32 {
    let label = otto_kit::t!("files-picker-save-as-field");
    label_gutter(styles::BODY.font().measure_str(label, None).0)
}

/// The width [`footer_name_label_w`] settles on for a label of this width.
/// Split out from the measuring so the rule can be tested without a font.
fn label_gutter(label_width: f32) -> f32 {
    (label_width + FOOTER_NAME_LABEL_GAP).max(FOOTER_NAME_LABEL_W)
}

/// The whole name band. Only ever asked for in `Save` mode; in every other
/// mode the window has no such band and the caller does not draw one.
pub fn footer_name_band(width: f32, window_height: f32) -> Rect {
    let bottom = window_height - FOOTER_H;
    Rect::from_ltrb(0.0, bottom - FOOTER_NAME_H, width, bottom)
}

/// The text field itself, which the [`TextInput`] is rendered into.
///
/// [`TextInput`]: otto_kit::components::text_input::TextInput
pub fn footer_name_rect(width: f32, window_height: f32) -> Rect {
    let band = footer_name_band(width, window_height);
    let left = sidebar_w() + FOOTER_PAD + footer_name_label_w();
    Rect::from_ltrb(
        left,
        band.top + 8.0,
        (width - FOOTER_PAD).max(left + 40.0),
        band.top + 8.0 + FOOTER_NAME_FIELD_H,
    )
}

/// The name row's ground and label. The value is drawn afterwards, by the
/// text input that owns it.
fn draw_name_row(canvas: &Canvas, f: &Frame, footer: &FooterData<'_>, window_h: f32) {
    let theme = f.theme;
    let field = footer_name_rect(f.width, window_h);

    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(content_ground());
    canvas.draw_rrect(RRect::new_rect_xy(field, 6.0, 6.0), &paint);
    paint.set_style(otto_kit::skia::paint::Style::Stroke);
    paint.set_stroke_width(1.0);
    paint.set_color(theme.fill_tertiary);
    canvas.draw_rrect(RRect::new_rect_xy(field, 6.0, 6.0), &paint);

    Label::new(otto_kit::t!("files-picker-save-as-field"))
        .with_style(styles::BODY)
        .with_color(theme.text_secondary)
        .centered_on(sidebar_w() + FOOTER_PAD, field.center_y())
        .render(canvas);

    if let Some(problem) = footer.save_problem {
        Label::new(problem)
            .with_style(styles::CALLOUT)
            .with_color(warning_color())
            .centered_on(field.left, field.bottom + 11.0)
            .render(canvas);
    }
}

/// The tone a blocking message is written in. Not on [`Theme`] because
/// nothing else in the picker needs it yet; the day a second caller does, it
/// moves there rather than being copied.
fn warning_color() -> Color {
    if matches!(current_color_scheme(), ColorScheme::Dark) {
        Color::from_argb(0xFF, 0xFF, 0x45, 0x3A)
    } else {
        Color::from_argb(0xFF, 0xD7, 0x00, 0x15)
    }
}

fn draw_footer(canvas: &Canvas, f: &Frame) {
    let Some(footer) = &f.action_row else {
        return;
    };
    let theme = f.theme;
    let window_h = f.window_h();

    // A hairline, not a filled strip: the row sits on the same material the
    // rest of the window does, and only needs separating from the listing.
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(theme.fill_tertiary);
    paint.set_stroke_width(1.0);
    canvas.draw_line(
        Point::new(0.0, window_h - f.footer),
        Point::new(f.width, window_h - f.footer),
        &paint,
    );

    if footer.save_name {
        draw_name_row(canvas, f, footer, window_h);
    }

    if !footer.filters.is_empty() {
        draw_filter_control(canvas, f, footer, window_h);
    }

    draw_footer_button(
        canvas,
        footer_cancel_rect(f.width, window_h),
        "Cancel",
        theme.fill_secondary,
        theme.text_primary,
        footer.pressed == Some(FooterButton::Cancel),
        true,
    );
    draw_footer_button(
        canvas,
        footer_accept_rect(f.width, window_h),
        footer.accept_label,
        accent(theme),
        Color::WHITE,
        footer.pressed == Some(FooterButton::Accept),
        footer.accept_enabled,
    );
}

/// The accent, lightened towards white.
///
/// A drop outline is a hint about where something would land, not a selection —
/// which is painted in the accent at full strength — so it says the same colour
/// more quietly.
fn accent_light(theme: &Theme) -> Color {
    let base = accent(theme);
    let lift = |channel: u8| (channel as f32 + (255.0 - channel as f32) * 0.45) as u8;
    Color::from_argb(base.a(), lift(base.r()), lift(base.g()), lift(base.b()))
}

/// The user's accent colour.
///
/// Read from the theme rather than from `otto_kit::accent` directly: the theme
/// is where a background window's muted accent lives, and a call that went
/// around it would paint one window's chrome in the front window's colour.
fn accent(theme: &Theme) -> Color {
    theme.accent
}

fn draw_footer_button(
    canvas: &Canvas,
    rect: Rect,
    label: &str,
    background: Color,
    text: Color,
    pressed: bool,
    enabled: bool,
) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    // Disabled and pressed are both expressed as alpha, so a themed accent
    // stays itself rather than being replaced by a grey that ignores the
    // user's colour. The fill's *own* alpha is scaled, never replaced: the
    // theme's secondary fill is 8% black, and forcing it opaque would draw a
    // black slab where a barely-there button belongs.
    let scale = match (enabled, pressed) {
        (false, _) => 0.35,
        (true, true) => 0.70,
        (true, false) => 1.0,
    };
    paint.set_color(Color::from_argb(
        (background.a() as f32 * scale) as u8,
        background.r(),
        background.g(),
        background.b(),
    ));
    canvas.draw_rrect(
        RRect::new_rect_xy(rect, FOOTER_BTN_RADIUS, FOOTER_BTN_RADIUS),
        &paint,
    );

    Label::new(label)
        .with_style(styles::BODY_EMPHASIZED)
        .with_color(if enabled {
            text
        } else {
            Color::from_argb(0x80, text.r(), text.g(), text.b())
        })
        .centered_at(rect.center_x(), rect.center_y())
        .render(canvas);
}

fn draw_filter_control(canvas: &Canvas, f: &Frame, footer: &FooterData<'_>, window_h: f32) {
    let label = footer
        .filters
        .get(footer.current_filter)
        .map(String::as_str)
        .unwrap_or_else(|| otto_kit::t!("files-picker-all-files"));
    // The kit's pop-up button, as Settings draws it: its menu opens on the
    // current filter, in the same text as the field.
    let interaction = if footer.filter_open {
        DropdownInteraction::Open
    } else if footer.pressed == Some(FooterButton::Filter) {
        DropdownInteraction::Pressed
    } else if footer.hovered == Some(FooterButton::Filter) {
        DropdownInteraction::Hovered
    } else {
        DropdownInteraction::Normal
    };
    field::draw_placed(
        canvas,
        footer_filter_rect(window_h),
        label,
        interaction,
        FILTER_PLACEMENT,
        f.theme,
    );
}

/// Whether the current colour scheme is the dark one — what the materials
/// below switch on, and what the scene keys its styles on.
pub fn is_dark() -> bool {
    matches!(current_color_scheme(), ColorScheme::Dark)
}

/// How tall one pane's content is, for the same three views.
pub fn pane_content_height(width: f32, height: f32, mode: ViewMode, count: usize) -> f32 {
    pane_content_height_in(
        width,
        height,
        mode,
        count,
        GridSections::FLAT,
        PhotosLayout::EMPTY,
    )
}

/// [`pane_content_height`] against a sectioned grid and the Photos view's
/// rows — what the scroll view has to be told, or the headings' height is
/// scrolled off the bottom.
pub fn pane_content_height_in(
    width: f32,
    height: f32,
    mode: ViewMode,
    count: usize,
    sections: &GridSections,
    photos: &PhotosLayout,
) -> f32 {
    match mode {
        ViewMode::Grid => grid_content_height_in(grid_area(width, height, 0.0), sections, count),
        ViewMode::Photos => photos.content_height(),
        // Miller rows start a little way down the pane; the list starts flush.
        ViewMode::Columns => content_height(count) + MILLER_ROW_INSET,
        ViewMode::List => content_height(count),
    }
}

/// Where item `index` sits in its pane's content coordinates — its top and its
/// height, before the pane's scroll offset is taken off. This is the half of
/// the geometry a "scroll the cursor into view" needs; the other half is the
/// pane's viewport height, from [`pane_viewport`].
pub fn item_span(width: f32, height: f32, mode: ViewMode, index: usize) -> (f32, f32) {
    item_span_in(
        width,
        height,
        mode,
        GridSections::FLAT,
        PhotosLayout::EMPTY,
        index,
    )
}

/// [`item_span`] against a sectioned grid — Recent, whose day headings push
/// every tile below them further down than the flat lattice says — and the
/// Photos view's rows.
pub fn item_span_in(
    width: f32,
    height: f32,
    mode: ViewMode,
    sections: &GridSections,
    photos: &PhotosLayout,
    index: usize,
) -> (f32, f32) {
    match mode {
        ViewMode::List => (index as f32 * ROW_H, ROW_H),
        // Miller rows start a little way down the pane.
        ViewMode::Columns => (MILLER_ROW_INSET + index as f32 * ROW_H, ROW_H),
        ViewMode::Grid => {
            let area = grid_area(width, height, 0.0);
            let cell = sections.cell_rect(index, area.width());
            (cell.top, cell.height())
        }
        ViewMode::Photos => {
            let tile = photos.layout.rect(index);
            (tile.top, tile.height())
        }
    }
}

pub fn is_drag_area(x: f32, y: f32, width: f32) -> bool {
    // Nothing moves the desk: it has no frame to grab.
    if is_desk() || y > header_base_h() || x > width {
        return false;
    }
    if switcher_rect(width).contains(Point::new(x, y)) {
        return false;
    }
    if nav_group_rect().contains(Point::new(x, y)) {
        return false;
    }
    !controls_shown()
        || !window_controls(width)
            .bounds()
            .with_outset((4.0, 4.0))
            .contains(Point::new(x, y))
}

pub fn control_at(x: f32, y: f32, width: f32) -> Option<WindowControl> {
    if !controls_shown() {
        return None;
    }
    window_controls(width).control_at(x, y)
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// One pane's worth of already-filtered, already-sorted entries.
pub struct PaneData<'a> {
    pub entries: Vec<&'a Entry>,
    /// The column's selection, by [`Entry::selection_key`]. Looked up per row
    /// as rows are drawn rather than expanded into a mask over every entry,
    /// which on a large directory was most of what building a frame cost.
    pub selection: Option<&'a std::collections::BTreeSet<String>>,
    /// Where the keyboard is. Drawn as a ring when it is not itself selected,
    /// so extending a selection with Ctrl+Arrow stays legible.
    pub cursor: Option<usize>,
    pub scroll: f32,
    /// The pane's scroll view state, for drawing its bar. `None` where there
    /// is no live view to read — the anchor tests, which care only about row
    /// geometry.
    pub bar: Option<&'a ScrollState>,
    /// Points per second the pane is gliding at, positive scrolling down. A
    /// column on its own surfaces paints ahead of the glide with it.
    pub velocity: f32,
    pub loading: bool,
    pub error: Option<&'a str>,
}

impl PaneData<'_> {
    /// Draw this pane's scrollbar over whatever has been painted.
    ///
    /// The content is drawn by the pane itself, in window coordinates with
    /// `scroll` already applied, so the renderer is handed an empty closure:
    /// what is wanted here is the bar, the fade and the hover width, not the
    /// clipping.
    fn draw_scrollbar(&self, canvas: &Canvas, theme: &Theme) {
        if let Some(state) = self.bar {
            ScrollRenderer::draw(canvas, state, theme, |_, _| {});
        }
    }

    /// The band of this pane that can be seen, in the window coordinates its
    /// rows are laid out in — what the render walk is allowed to restrict
    /// itself to.
    ///
    /// This is the scroll view's own content rect, read back off the state so
    /// the two cannot disagree about where the pane is. `ScrollRenderer`
    /// reports the band in content-local coordinates, `(0, offset)` to
    /// `(width, offset + height)`; the rows here are placed in window
    /// coordinates with that same offset already subtracted, so the two are
    /// one band written from two origins, and mapping either way is just the
    /// viewport's own rect. That holds during a rubber-band overscroll too:
    /// the offset both sides read carries the overscroll, so the band and the
    /// rows move together and the pulled-past rows stay drawn.
    ///
    /// `fallback` is the viewport the pane would have been given, for callers
    /// with no live scroll view to ask — the anchor tests, which care only
    /// about row geometry.
    fn band(&self, fallback: Rect) -> Rect {
        match self.bar {
            Some(state) => {
                let viewport = state.viewport();
                let content = ScrollRenderer::visible_content_rect(state);
                content.with_offset((viewport.left, viewport.top - state.offset()))
            }
            None => fallback,
        }
    }
}

impl PaneData<'_> {
    pub fn is_selected(&self, index: usize) -> bool {
        let (Some(selection), Some(entry)) = (self.selection, self.entries.get(index)) else {
            return false;
        };
        // The common case while scrolling is an empty selection, which answers
        // without touching the path at all.
        !selection.is_empty() && selection.contains(entry.path.to_string_lossy().as_ref())
    }
}

/// Everything the view needs for one frame. Rebuilt each frame; owns nothing.
pub struct Frame<'a> {
    /// The desk's overflow tile, and its panel while open, when it stacks
    /// and has more icons than cells.
    pub desk_overflow: Option<DeskOverflow>,
    pub width: f32,
    pub height: f32,
    pub theme: &'a Theme,
    pub title: &'a str,
    pub subtitle: String,
    pub places: &'a [Place],
    pub selected_place: Option<usize>,
    /// The sidebar row being dragged to a new place in the list, drawn as
    /// its ghost under the pointer while the other rows make room.
    pub dragging_place: Option<PlaceDragFrame>,
    /// How far each sidebar row stands from its own place, easing toward
    /// where a sort in progress wants it. Missing rows stand still.
    pub place_shifts: &'a [f32],
    pub mode: ViewMode,
    /// One per column in the path stack. In list view only the last is drawn.
    pub panes: Vec<PaneData<'a>>,
    /// Which pane has the keyboard, and whose selection is "the" selection.
    pub active: usize,
    /// How far the Miller stack is panned left, in points.
    pub pan: f32,
    /// The Miller pan's scroll view state, for drawing the horizontal bar
    /// along the bottom of the stack. `None` outside Miller view, and in
    /// tests with no live view to read.
    pub pan_bar: Option<&'a ScrollState>,
    /// Each Miller pane's draggable width.
    pub miller: MillerWidths,
    pub sort: SortKey,
    pub ascending: bool,
    /// The list view's draggable Size/Kind/Modified column widths.
    pub list_columns: ListColumnWidths,
    /// How far through the open pulse the entry being opened is, 0 to 1, and
    /// which pane it is in. `None` when nothing is opening. The entry itself is
    /// that pane's cursor — opening acts on the selection — so only the pane
    /// and the progress are needed here.
    pub opening: Option<(usize, f32)>,
    /// The picture an open pulse rises from when the file was opened from
    /// its preview, in place of its row or tile.
    pub opening_stage: Option<Rect>,
    /// Depth and row index of an in-place rename in progress. That row's
    /// name label is skipped so the host's text field shows through instead.
    pub renaming: Option<(usize, usize)>,
    /// Paths marked by a cut, drawn dimmed until the paste happens.
    pub cut: Vec<std::path::PathBuf>,
    /// Hover and press state of the traffic lights.
    pub controls: WindowControlsState,
    /// Whether this is the focused window. An unfocused one steps back: gray
    /// traffic lights and a lighter title, the same depth cue the compositor's
    /// own decoration uses.
    pub focused: bool,
    /// Whether the compositor is blurring behind the window right now — which
    /// it does only for a focused window, and only where it can blur at all.
    /// The panel materials are translucent when it is and filled in when it is
    /// not; see [`opaque`].
    pub blurred: bool,
    /// Whether the back/forward arrows have anywhere to go.
    pub can_go_back: bool,
    pub can_go_forward: bool,
    /// The nav half being held down, drawn filled until it is released.
    pub nav_pressed: Option<NavButton>,
    /// The preview pane — a trailing member of the Miller stack, panned into
    /// and out of view the same as any real column — when one is showing.
    /// `None` outside Miller view or with no single file selected; drawn at
    /// [`PREVIEW_W`] on its own surface in the stack, the same way [`miller`]
    /// sizes every other pane rather than being carried on `Frame` itself.
    ///
    /// [`miller`]: Frame::miller
    pub preview: Option<PreviewData<'a>>,
    /// The picker's action row, when this is a picker window. `None` in the
    /// browser.
    ///
    /// Note that [`Frame::height`] is the *file area's* bottom, not the
    /// window's: the footer is subtracted from it before the frame is built,
    /// so every piece of geometry below already stops short of the action
    /// row without knowing the row exists. Chrome that genuinely spans the
    /// whole window adds [`Frame::footer`] back on.
    pub action_row: Option<FooterData<'a>>,
    /// How much of the window height the footer takes. `0.0` in the browser.
    pub footer: f32,
    /// Pointer is over Peek's close button, so it lights up — the same
    /// hover behaviour the sheet's close dot has.
    pub peek_close_hovered: bool,
    /// Pointer is over Peek's expand button.
    pub peek_expand_hovered: bool,
    /// Whether the open panel is expanded, which flips the expand button's
    /// glyph to the collapse one.
    pub peek_expanded: bool,
    /// Thumbnails for the entries on screen, where any have been found. A
    /// file with one is drawn as itself instead of as its type's icon.
    ///
    /// `None` where there is no store to ask — the geometry tests, and any
    /// host drawing a listing without one. Every entry then falls back to its
    /// icon, which is what an entry with no thumbnail does anyway, so nothing
    /// downstream has to care which case it is in.
    pub thumbs: Option<&'a crate::thumbnails::Store>,
    /// What a drag now over the window would drop onto, outlined while it is
    /// over one. `None` when there is no drag, or it is over nothing that
    /// takes files.
    pub drop_target: Option<DropHighlight>,
    /// The path entry is open, so the header draws its field in place of the
    /// title. The text is not here — the [`TextInput`] paints itself over
    /// the rect afterwards, the way an in-place rename does.
    ///
    /// [`TextInput`]: otto_kit::components::text_input::TextInput
    pub path_entry: bool,
    /// The Trash window's chrome, and the flag that this *is* the Trash
    /// window: the header shows Put Back and Empty Trash where the browser
    /// shows its view switcher, and the third list column reads out where
    /// each row came from instead of what kind of file it is.
    pub trash: Option<TrashChrome>,
    /// How the icon grid is broken into day-headed sections. Empty — which is
    /// [`GridSections::FLAT`] — for every directory listing; filled only by
    /// the Recent place.
    pub grid_sections: &'a GridSections,
    /// The Photos view's rows, laid out for the current width and listing.
    /// [`PhotosLayout::EMPTY`] outside that view.
    pub photos: &'a PhotosLayout,
    /// The Photos tile under the pointer, which wears its caption.
    pub photo_hover: Option<usize>,
    /// The pictures found for the Photos view's folder cards. `None` where
    /// there is no store to ask, and every card draws as a plain folder.
    pub photo_folders: Option<&'a crate::photos::FolderPreviews>,
    /// The Photos view's header controls: the size slider and the grouping
    /// button. `None` in every other view.
    pub photos_controls: Option<PhotosControls>,
    /// The Photos info panel's content. `None` outside the Photos view.
    pub photos_info: Option<PhotosInfoData<'a>>,
    /// Text selected in the Photos info panel, to be highlighted.
    pub photos_info_selection: Option<&'a TextSelection>,
    /// Whether a grid tile names the folder it came from under its caption.
    /// True only where the listing has no single parent, which is Recent.
    pub show_folders: bool,
    /// The search query, when the field has been opened. `None` closes the
    /// filter strip altogether: nothing about search is on screen until Ctrl+F
    /// asks for it.
    pub search: Option<&'a str>,
    /// The path bar's segments, outermost folder first, ending in the thing
    /// the bar is describing. Empty hides the bar — a pane with no path to
    /// show, which is a search that has not landed yet.

    /// Whether the pane's contents could be looked up at all. False only for
    /// Recent and search results when the desktop's file indexer is not
    /// running — an ordinary directory listing needs nothing but the disk and
    /// is always available.
    pub index_available: bool,
    /// Whether the query field holds the keyboard. Separate from
    /// [`Self::search`] because the strip stays open after a click on the
    /// listing: the results are still worth looking at, but the keys have gone
    /// back to them, and only the field that is actually taking them wears the
    /// ring.
    pub search_focused: bool,
    /// What the empty field says — "Filter Documents", naming the listing the
    /// strip is sitting over.
    pub search_placeholder: &'a str,
    /// Which scope pill is lit.
    pub search_scope: SearchScope,
    /// The view switcher is showing the only view this listing has. Recent is
    /// a grid or it is nothing: a list of it would be the same rows the list
    /// view already gives a folder, and Miller columns need a hierarchy. The
    /// other two segments are drawn dimmed rather than hidden, so the switcher
    /// keeps its shape and it is visible *why* they cannot be picked.
    pub mode_locked: bool,
    /// The rubber band being dragged out over the icon grid, in window
    /// coordinates. Grid view only: rows span their pane's whole width, so a
    /// band over a list or a Miller column could only ever say what dragging
    /// down the rows already says.
    pub marquee: Option<Rect>,
    /// The breadcrumb trail along the window's bottom edge, root first. Empty
    /// where there is no path bar at all — the picker, which already has an
    /// action row down there.
    ///
    /// Like [`Frame::footer`], the strip is *below* [`Frame::height`]: the
    /// file area stops short of it before the frame is built, so no geometry
    /// below has to know it exists. Chrome that spans the whole window uses
    /// [`Frame::window_h`].
    pub path_bar: Vec<PathCrumb>,
    /// How much of the window the path bar takes.
    ///
    /// Handed over rather than worked out from [`Self::path_bar`], because an
    /// empty trail means two different things: the picker and the Trash have
    /// no bar at all, while a search with nothing selected has a bar with
    /// nothing to say — and that one still holds its line, or every tile in
    /// the grid would move as the selection did. Only the host knows which it
    /// is, and its answer is what the file area was measured against.
    pub path_bar_h: f32,
    /// The crumb under the pointer, drawn lit — it leads somewhere, and a
    /// thing that can be clicked should say so before it is.
    pub path_crumb_hover: Option<usize>,
    /// A caption at the strip's trailing end: how much is selected, while
    /// anything is. The trail gives way to it rather than running under it.
    pub path_bar_note: Option<String>,
}

impl Frame<'_> {
    /// The whole window's height: the file area, plus the chrome under it.
    ///
    /// [`Self::height`] is the *file area's* bottom, which is the window less
    /// the path bar and less the picker's action row. Anything that runs the
    /// full height of the window — the sidebar, the divider beside it — has to
    /// add both back, and adding only one of them leaves a strip of the
    /// desktop showing along the bottom.
    pub fn window_h(&self) -> f32 {
        self.height + self.path_bar_h + self.footer
    }

    /// The third list column's heading. It is the Kind column everywhere but
    /// the Trash, where what a file *is* matters much less than where it came
    /// from — that is the one thing a row in the trash carries that a row
    /// anywhere else does not.
    fn column_label(&self, key: SortKey) -> &'static str {
        match (key, self.trash.is_some()) {
            (SortKey::Kind, true) => otto_kit::t!("files-column-original-location"),
            _ => key.label(),
        }
    }

    /// That column's text for one row. An item whose sidecar was lost has no
    /// origin to show; the cell is left empty rather than filled with a guess.
    fn third_column(&self, entry: &Entry) -> String {
        if self.trash.is_none() {
            return entry.kind_label().to_string();
        }
        entry
            .origin
            .as_deref()
            .and_then(|origin| origin.parent())
            .map(model::abbreviate_home)
            .unwrap_or_default()
    }

    /// The thumbnail to draw for an entry, if one is ready.
    fn thumbnail(&self, entry: &Entry) -> Option<&otto_kit::skia::Image> {
        self.thumbs?.image(&entry.path, entry.modified)
    }
}

/// The picker's action row.
pub struct FooterData<'a> {
    pub accept_label: &'a str,
    pub accept_enabled: bool,
    /// The filter control's labels. Empty hides the control entirely.
    pub filters: &'a [String],
    pub current_filter: usize,
    /// The filter menu is open, so the control draws as pressed. The menu
    /// itself is a popup — see `show_filter_menu` — above the window and
    /// everything painted into it, the save field included.
    pub filter_open: bool,
    /// The toolbar's location menu is up, so its capsule draws held.
    pub location_open: bool,
    /// The capsule's icon, most specific first: the same one the location
    /// menu gives the directory being viewed.
    pub location_icon: Vec<String>,
    pub hovered: Option<FooterButton>,
    pub pressed: Option<FooterButton>,
    /// Save mode: draw the name row above the buttons. The field's own text
    /// is not here — the [`TextInput`] renders itself over this rect after
    /// the chrome, the way an in-place rename does.
    ///
    /// [`TextInput`]: otto_kit::components::text_input::TextInput
    pub save_name: bool,
    /// Why accept is disabled, shown under the name field. `None` when there
    /// is nothing to explain.
    pub save_problem: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FooterButton {
    Accept,
    Cancel,
    Filter,
}

/// What the preview pane shows for the current selection.
pub struct PreviewData<'a> {
    pub name: &'a str,
    pub icon_chain: Vec<String>,
    /// The decode, once it lands. `None` while it is still in flight, which
    /// is the big icon's cue to stand in for it.
    pub decoded: Option<&'a otto_kit::preview::Preview>,
    /// A player, when the decode said video and one could be started. The
    /// column then shows its frame and transport in the stage.
    pub video: Option<&'a otto_peek::session::Video>,
    /// Whether that video is presented on its own subsurface, so the scene
    /// layer leaves the stage to the column ground rather than drawing frames.
    pub video_on_surface: bool,
    pub first_row: usize,
    /// What the column says about the file underneath its name — kind, size,
    /// when it was last written. Already formatted, because the listing has
    /// the same facts in the same words and they are formatted once.
    pub info: Vec<String>,
    /// Text selected in the caption, to be highlighted.
    pub caption_selection: Option<TextSelection>,
}

pub fn draw(canvas: &Canvas, f: &Frame) {
    let theme = f.theme;

    // No clear: the surface's buffer is cleared by otto-kit before this runs,
    // and [`crate::scene`] has already composited the panels into it.
    //
    // The panels' grounds are not painted here. The sidebar's frosted
    // material, the header's fainter version of it and the content area's
    // sheet of opaque paper are all *styles* on layers the engine composites
    // under this canvas — see [`crate::scene`]. What is left below is the
    // chrome drawn on top of them.
    // The desk is the grid and nothing else, on a transparent surface.
    if is_desk() {
        draw_grid(canvas, f);
        draw_drop_highlight(canvas, f);
        draw_open_pulse(canvas, f);
        if let Some(edit) = desk_edit() {
            draw_desk_edit(canvas, f.theme, Rect::from_wh(f.width, f.height), edit);
        }
        return;
    }

    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    if sidebar_w() > 0.0 {
        draw_sidebar(canvas, f);
    }
    draw_header(canvas, f);

    // The filter strip, when Ctrl+F has opened it. Everything below already
    // measures from [`header_h`], so it has the band to itself.
    if search_band_h() > 0.0 {
        draw_search_band(canvas, f);
    }

    // The traffic lights ride over both, because with the controls at the
    // trailing edge they sit above the header rather than above the sidebar.
    //
    // The picker has no traffic lights. It is a dialog, not a document
    // window: it is dismissed with Cancel, and a close control beside it
    // would be a second, worse way to say the same thing — one that skips
    // the request's answer.
    if f.action_row.is_none() && controls_shown() {
        f.controls
            .apply(
                window_controls(f.width)
                    .with_active(f.focused)
                    .with_dark(is_dark()),
            )
            .render(canvas);
    }

    match f.mode {
        ViewMode::List => {
            draw_list(canvas, f);
            draw_column_strip(canvas, f);
        }
        // The column stack is on surfaces of its own; see
        // [`crate::pane_surfaces`].
        ViewMode::Columns => {}
        ViewMode::Grid => {
            draw_grid(canvas, f);
            let shown = content_viewport(f.width, f.height, ViewMode::Grid);
            draw_edge_shadow(canvas, shown.left, shown.right, shown.top);
            if let Some(pan) = f.pan_bar {
                ScrollRenderer::draw(canvas, pan, f.theme, |_, _| {});
            }
        }
        ViewMode::Photos => {
            draw_photos(canvas, f);
            let shown = content_viewport(f.width, f.height, ViewMode::Photos);
            draw_edge_shadow(canvas, shown.left, shown.right, shown.top);
            if let Some(data) = f.photos_info.as_ref() {
                draw_photos_info(canvas, f, data);
            }
            if let Some(pan) = f.pan_bar {
                ScrollRenderer::draw(canvas, pan, f.theme, |_, _| {});
            }
        }
    }

    // After the panes and before the chrome: over the rows it points at, under
    // the sidebar divider and the footer.
    draw_drop_highlight(canvas, f);

    // Over the rows, for the same reason: it is a ghost of one of them.
    draw_open_pulse(canvas, f);

    paint.set_color(theme.fill_tertiary);
    paint.set_stroke_width(1.0);
    canvas.draw_line(
        Point::new(sidebar_w(), 0.0),
        Point::new(sidebar_w(), f.window_h()),
        &paint,
    );

    draw_path_bar(canvas, f);

    if f.action_row.is_some() {
        draw_footer(canvas, f);
    }
}

// ---------------------------------------------------------------------------
// The replace confirmation
// ---------------------------------------------------------------------------
//
// A card over a dimmed window, drawn after everything else — it is modal, and
// the dim is what says so. Geometry first, drawing second, and the hit test
// reads the same rects the paint does.

const CONFIRM_W: f32 = 396.0;
const CONFIRM_H: f32 = 172.0;
const CONFIRM_PAD: f32 = 20.0;
const CONFIRM_BTN_H: f32 = 30.0;
const CONFIRM_BTN_W: f32 = 104.0;

/// What the sheet says and how its buttons are lit.
pub struct ConfirmData<'a> {
    pub message: &'a str,
    pub detail: &'a str,
    /// The affirmative button's own words — Replace, Delete, Empty Trash.
    /// The sheet asks more than one question now, and a button labelled for
    /// the wrong one is how a user empties their trash by accident.
    pub accept_label: &'a str,
    pub pressed: Option<ConfirmButton>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmButton {
    Accept,
    Cancel,
}

/// The card, centred on the whole window rather than the file area: it is a
/// question about the dialog, not about the listing.
pub fn confirm_card_rect(width: f32, window_height: f32) -> Rect {
    let w = CONFIRM_W.min(width - 32.0);
    let left = ((width - w) / 2.0).max(0.0);
    let top = ((window_height - CONFIRM_H) / 2.0).max(0.0);
    Rect::from_ltrb(left, top, left + w, top + CONFIRM_H)
}

/// The affirmative answer, hard against the card's bottom-right — the
/// position every other accept button in the picker takes.
pub fn confirm_accept_rect(width: f32, window_height: f32) -> Rect {
    let card = confirm_card_rect(width, window_height);
    Rect::from_ltrb(
        card.right - CONFIRM_PAD - CONFIRM_BTN_W,
        card.bottom - CONFIRM_PAD - CONFIRM_BTN_H,
        card.right - CONFIRM_PAD,
        card.bottom - CONFIRM_PAD,
    )
}

pub fn confirm_cancel_rect(width: f32, window_height: f32) -> Rect {
    let replace = confirm_accept_rect(width, window_height);
    Rect::from_ltrb(
        replace.left - 10.0 - CONFIRM_BTN_W,
        replace.top,
        replace.left - 10.0,
        replace.bottom,
    )
}

/// What the sheet has under `(x, y)`.
///
/// Returns `Some` for the two buttons only. The caller still has to treat a
/// click anywhere else as swallowed rather than falling through to the
/// listing: the sheet is modal, and a stray click must not select a file
/// behind it.
pub fn confirm_at(x: f32, y: f32, width: f32, window_height: f32) -> Option<ConfirmButton> {
    let point = Point::new(x, y);
    if confirm_accept_rect(width, window_height).contains(point) {
        return Some(ConfirmButton::Accept);
    }
    if confirm_cancel_rect(width, window_height).contains(point) {
        return Some(ConfirmButton::Cancel);
    }
    None
}

/// Draw the sheet over the finished window.
pub fn draw_confirm(
    canvas: &Canvas,
    theme: &Theme,
    width: f32,
    window_height: f32,
    data: &ConfirmData<'_>,
) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    // The dim, not a blur: the window behind is already on its own surfaces
    // and a blur here would cost a full read-back every frame the sheet is up.
    paint.set_color(Color::from_argb(0x66, 0, 0, 0));
    canvas.draw_rect(Rect::from_ltrb(0.0, 0.0, width, window_height), &paint);

    let card = confirm_card_rect(width, window_height);
    paint.set_color(panel_material());
    canvas.draw_rrect(RRect::new_rect_xy(card, 14.0, 14.0), &paint);

    Label::new(data.message)
        .with_style(styles::BODY_EMPHASIZED)
        .with_color(theme.text_primary)
        .with_width(card.width() - CONFIRM_PAD * 2.0)
        .centered_on(card.left + CONFIRM_PAD, card.top + CONFIRM_PAD + 10.0)
        .render(canvas);

    Label::new(data.detail)
        .with_style(styles::CALLOUT)
        .with_color(theme.text_secondary)
        .with_width(card.width() - CONFIRM_PAD * 2.0)
        .centered_on(card.left + CONFIRM_PAD, card.top + CONFIRM_PAD + 40.0)
        .render(canvas);

    draw_footer_button(
        canvas,
        confirm_cancel_rect(width, window_height),
        otto_kit::t!("common-cancel"),
        theme.fill_secondary,
        theme.text_primary,
        data.pressed == Some(ConfirmButton::Cancel),
        true,
    );
    // Every question this sheet asks has a destructive answer, so it is never
    // the accent — the accent means "the safe thing you probably want", and
    // here that is always Cancel.
    draw_footer_button(
        canvas,
        confirm_accept_rect(width, window_height),
        data.accept_label,
        warning_color(),
        Color::WHITE,
        data.pressed == Some(ConfirmButton::Accept),
        true,
    );
}

// ---------------------------------------------------------------------------
// The command palette
// ---------------------------------------------------------------------------
//
// A card near the top of the window: a field, and under it either the
// commands on offer or the answers to the argument being typed. Geometry
// first, drawing second, so the hit test reads the same rects the paint does.
// See `specs/file-command-palette.md`.

pub const PALETTE_W: f32 = 560.0;
pub const PALETTE_FIELD_H: f32 = 52.0;
pub const PALETTE_ROW_H: f32 = 32.0;
pub const PALETTE_HEADING_H: f32 = 28.0;
/// What is typed in the field, and the prompt in front of it: the largest
/// text on the card, since it is what is being looked at.
const PALETTE_FIELD_TEXT: TextStyle = styles::TITLE_2;
/// The prompt before the field, the field's size a weight up.
pub const PALETTE_PROMPT: TextStyle = styles::TITLE_2_EMPHASIZED;
/// A row's title, and the message in place of the rows.
const PALETTE_TEXT: TextStyle = styles::TITLE_3;
const PALETTE_TEXT_EMPHASIZED: TextStyle = styles::TITLE_3_EMPHASIZED;
/// A group's name over its rows.
const PALETTE_HEADING: TextStyle = styles::CALLOUT_EMPHASIZED;
/// A row's shortcut and the dimmer facts beside its title.
const PALETTE_DETAIL: TextStyle = styles::CALLOUT;
pub const PALETTE_PAD: f32 = 8.0;
/// How far down the window the card's top edge rests, before any drag. Over
/// the lower part of the header rather than clear of it: the panel belongs to
/// this window, and tucking it under the title says so. Near the top rather
/// than centred, so what is being typed does not move when the list under it
/// grows.
fn palette_top() -> f32 {
    header_base_h() - 30.0
}
/// How far the card's right edge sits from the window's. Nearly flush: the
/// panel belongs to this window, and hanging it off the right keeps the
/// sidebar and the first column in view beside it.
pub const PALETTE_RIGHT_INSET: f32 = 12.0;
/// The most rows on screen at once. Past this the list scrolls under the
/// highlight — a card taller than this stops reading as a card.
pub const PALETTE_MAX_ROWS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteRowKind {
    /// A group's name, in the resting list. Never highlighted.
    Heading,
    /// Something that can be picked — a command, or an answer to an argument.
    Item,
    /// One line of a dry run: the row's title is what a thing would become,
    /// its subtitle what it is now. Not picked, but toggled: a click or Space
    /// leaves the thing out of the run. `conflict` says the outcome is not
    /// possible as things stand, `excluded` that the line has been toggled
    /// off; each is drawn to say so.
    Preview { conflict: bool, excluded: bool },
}

/// One line of the palette's list, ready to draw.
pub struct PaletteRow<'a> {
    pub kind: PaletteRowKind,
    pub title: &'a str,
    /// The group a ranked row came from, or the argument a command will ask
    /// for. Dim, right after the title.
    pub badge: Option<&'a str>,
    /// A second, dimmer fact — a place's path. Right-aligned.
    pub subtitle: Option<&'a str>,
    /// The chord this is also bound to. Right-aligned, dimmest.
    pub shortcut: Option<&'a str>,
    pub highlighted: bool,
}

/// What the palette is showing.
pub struct PaletteData<'a> {
    /// The non-editable prefix in front of the field, while an argument is
    /// being answered.
    pub prompt: Option<&'a str>,
    pub rows: Vec<PaletteRow<'a>>,
    /// Shown in place of the list: why the last attempt did not work, or that
    /// nothing matches.
    pub message: Option<&'a str>,
    /// The list's scroll view, when the host runs one: where the rows have
    /// scrolled to, how far past an end they are stretched, and how much of
    /// the bar to show. `None` draws the rows where they lie.
    pub scroll: Option<ScrollState>,
}

fn palette_row_h(kind: PaletteRowKind) -> f32 {
    match kind {
        PaletteRowKind::Heading => PALETTE_HEADING_H,
        PaletteRowKind::Item | PaletteRowKind::Preview { .. } => PALETTE_ROW_H,
    }
}

/// The palette card's corner radius.
///
/// One number for everything that has to agree about the card's shape: its
/// fill, its hairline, the shadow painted when it is in the window's buffer,
/// and the rounded clip the compositor frosts and shadows it with when it is
/// on a surface of its own. Kept in step by hand they drifted, and a hairline
/// a fraction off the edge it outlines is exactly the flaw the eye goes to.
///
/// Square on a desktop configured without rounded corners, like every other
/// piece of chrome.
pub fn palette_radius() -> f32 {
    otto_kit::corners::radius(14.0)
}

/// The card. Its height follows what is in it, so an empty query and a
/// one-match query are not the same box.
pub fn palette_rect(width: f32, rows: &[PaletteRow<'_>], message: bool) -> Rect {
    let w = PALETTE_W.min(width - 48.0).max(240.0);
    // Whole points: the card is its own surface, placed at an integer
    // position, and a fractional edge would sit a fraction off the clip.
    let left = (width - w - PALETTE_RIGHT_INSET).max(0.0).round();
    let mut height = PALETTE_FIELD_H;
    let body = palette_list_h(rows);
    if body > 0.0 || message {
        height += PALETTE_PAD * 2.0 + body + palette_footer_h(message);
    }
    Rect::from_xywh(left, palette_top(), w, height)
}

/// The line the message takes: the whole body when there are no rows — it
/// stands in for the list — and a footer under the list when there are, so a
/// dry run can be summed up beneath its lines.
pub fn palette_footer_h(message: bool) -> f32 {
    if message {
        PALETTE_ROW_H
    } else {
        0.0
    }
}

/// How tall the whole list is, laid out end to end.
pub fn palette_content_h(rows: &[PaletteRow<'_>]) -> f32 {
    rows.iter().map(|row| palette_row_h(row.kind)).sum()
}

/// How tall the list's *viewport* is: the whole list up to
/// [`PALETTE_MAX_ROWS`] rows' worth, past which it scrolls.
pub fn palette_list_h(rows: &[PaletteRow<'_>]) -> f32 {
    palette_content_h(rows).min(PALETTE_MAX_ROWS as f32 * PALETTE_ROW_H)
}

/// The list's viewport: the band under the field the rows scroll through.
pub fn palette_list_rect(width: f32, rows: &[PaletteRow<'_>], message: bool) -> Rect {
    let card = palette_rect(width, rows, message);
    Rect::from_xywh(
        card.left + PALETTE_PAD,
        card.top + PALETTE_FIELD_H + PALETTE_PAD,
        card.width() - PALETTE_PAD * 2.0,
        palette_list_h(rows),
    )
}

/// The least the list has to scroll from `offset` for `row` — a rect in the
/// list's own, unscrolled coordinates — to be wholly inside `viewport`.
///
/// By the least, so arrowing through a long list moves it one row at a time
/// rather than jumping a page; a row already in view leaves it where it is.
pub fn palette_reveal(row: Rect, viewport: Rect, offset: f32) -> f32 {
    let top = row.top - viewport.top;
    let bottom = row.bottom - viewport.top;
    if top < offset {
        top
    } else if bottom > offset + viewport.height() {
        bottom - viewport.height()
    } else {
        offset
    }
}

/// The field, inset in the card's top band.
///
/// Independent of what is in the list: the card grows downwards, so the field
/// does not move when the list under it does.
pub fn palette_field_rect(width: f32) -> Rect {
    let card = palette_rect(width, &[], false);
    Rect::from_ltrb(
        card.left + 14.0,
        card.top,
        card.right - 14.0,
        card.top + PALETTE_FIELD_H,
    )
}

/// Where row `index` of `rows` is drawn.
pub fn palette_row_rect(width: f32, rows: &[PaletteRow<'_>], index: usize) -> Rect {
    let card = palette_rect(width, rows, false);
    let top: f32 = rows[..index]
        .iter()
        .map(|row| palette_row_h(row.kind))
        .sum();
    let y = card.top + PALETTE_FIELD_H + PALETTE_PAD + top;
    Rect::from_xywh(
        card.left + PALETTE_PAD,
        y,
        card.width() - PALETTE_PAD * 2.0,
        palette_row_h(rows[index].kind),
    )
}

/// Which row of the palette is under `(x, y)`, if any.
///
/// `None` covers both "the card, but not a row" and "outside the card
/// altogether" — the caller tells them apart with [`palette_rect`], because
/// only one of them closes the palette.
pub fn palette_row_at(x: f32, y: f32, width: f32, rows: &[PaletteRow<'_>]) -> Option<usize> {
    let point = Point::new(x, y);
    (0..rows.len()).find(|&index| {
        matches!(
            rows[index].kind,
            PaletteRowKind::Item | PaletteRowKind::Preview { .. }
        ) && palette_row_rect(width, rows, index).contains(point)
    })
}

/// Draw the card over the finished window.
///
/// The field's *text* is not painted here — the text input owns its caret and
/// selection and paints them itself, the same two-step the rename and path
/// fields take. This draws the box it goes in.
pub fn draw_palette(canvas: &Canvas, theme: &Theme, width: f32, data: &PaletteData<'_>) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    let message = data.message.is_some();
    let card = palette_rect(width, &data.rows, message);

    // A surface of its own: the compositor frosts behind it and casts its
    // shadow, so the card draws its material and lit edge.
    let radius = palette_radius();
    floating_card::draw(
        canvas,
        card,
        radius,
        floating_card::Frost::Compositor,
        theme,
    );

    let field = palette_field_rect(width);
    if let Some(prompt) = data.prompt {
        Label::new(prompt)
            .with_style(PALETTE_PROMPT)
            .with_color(theme.text_secondary)
            .centered_on(field.left, field.center_y())
            .render(canvas);
    }

    // The hairline under the field, drawn only when there is something below
    // it to be separated from.
    if !data.rows.is_empty() || message {
        paint.set_color(theme.fill_tertiary);
        paint.set_stroke_width(1.0);
        canvas.draw_line(
            Point::new(card.left, card.top + PALETTE_FIELD_H),
            Point::new(card.right, card.top + PALETTE_FIELD_H),
            &paint,
        );
    }

    if let Some(message) = data.message {
        // Under the rows when there are rows, in their place when there are
        // none: either way the last line of the card.
        Label::new(message)
            .with_style(PALETTE_TEXT)
            .with_color(theme.text_secondary)
            .centered_on(
                card.left + PALETTE_PAD + 8.0,
                card.bottom - PALETTE_PAD - PALETTE_ROW_H / 2.0,
            )
            .render(canvas);
    }
    // The rows are not the card's: they are a scroll pane of their own inside
    // it, so scrolling the list moves that and repaints nothing here. See
    // `PaneSurfaces::sync_palette`.
}

/// The palette's rows, in window points where the card rests.
pub(crate) fn draw_palette_rows(
    canvas: &Canvas,
    theme: &Theme,
    width: f32,
    data: &PaletteData<'_>,
) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    for (index, row) in data.rows.iter().enumerate() {
        let rect = palette_row_rect(width, &data.rows, index);
        if row.kind == PaletteRowKind::Heading {
            Label::new(row.title)
                .with_style(PALETTE_HEADING)
                .with_color(theme.text_tertiary)
                .centered_on(rect.left + 8.0, rect.center_y() + 3.0)
                .render(canvas);
            continue;
        }
        if let PaletteRowKind::Preview { conflict, excluded } = row.kind {
            // "● old → new": what it is, dimmed, then what it would become —
            // in the palette's red when it cannot, so the one line that would
            // stop the whole batch is the one that stands out. A line toggled
            // out keeps only its name, struck through, behind a hollow mark.
            if row.highlighted {
                paint.set_color(accent(theme));
                canvas.draw_rrect(RRect::new_rect_xy(rect, 7.0, 7.0), &paint);
            }
            let (strong, dim, red) = if row.highlighted {
                (
                    Color::WHITE,
                    Color::from_argb(0xC8, 0xFF, 0xFF, 0xFF),
                    Color::WHITE,
                )
            } else {
                (theme.text_primary, theme.text_tertiary, theme.accent_red)
            };
            let font = PALETTE_TEXT.font();
            let mut x = rect.left + 8.0;

            // The mark: a disc for a line in the run, a ring for one left out.
            let mark = Point::new(x + 4.0, rect.center_y());
            let mut mark_paint = Paint::default();
            mark_paint.set_anti_alias(true);
            mark_paint.set_color(if excluded { dim } else { strong });
            if excluded {
                mark_paint.set_style(otto_kit::skia::PaintStyle::Stroke);
                mark_paint.set_stroke_width(1.5);
                canvas.draw_circle(mark, 3.5, &mark_paint);
            } else {
                canvas.draw_circle(mark, 4.0, &mark_paint);
            }
            x += 8.0 + 10.0;

            if excluded {
                let name = row.subtitle.unwrap_or(row.title);
                Label::new(name)
                    .with_style(PALETTE_TEXT)
                    .with_color(dim)
                    .centered_on(x, rect.center_y())
                    .render(canvas);
                let advance = font.measure_str(name, None).0;
                let mut strike = Paint::default();
                strike.set_color(dim);
                strike.set_stroke_width(1.0);
                canvas.draw_line(
                    Point::new(x, rect.center_y()),
                    Point::new(x + advance, rect.center_y()),
                    &strike,
                );
                continue;
            }
            if let Some(from) = row.subtitle {
                Label::new(from)
                    .with_style(PALETTE_TEXT)
                    .with_color(dim)
                    .centered_on(x, rect.center_y())
                    .render(canvas);
                x += font.measure_str(from, None).0 + 8.0;
                Label::new("→")
                    .with_style(PALETTE_TEXT)
                    .with_color(dim)
                    .centered_on(x, rect.center_y())
                    .render(canvas);
                x += font.measure_str("→", None).0 + 8.0;
            }
            Label::new(row.title)
                .with_style(if conflict {
                    PALETTE_TEXT_EMPHASIZED
                } else {
                    PALETTE_TEXT
                })
                .with_color(if conflict { red } else { strong })
                .centered_on(x, rect.center_y())
                .render(canvas);
            continue;
        }

        if row.highlighted {
            paint.set_color(accent(theme));
            canvas.draw_rrect(RRect::new_rect_xy(rect, 7.0, 7.0), &paint);
        }
        let (title_color, dim_color) = if row.highlighted {
            (Color::WHITE, Color::from_argb(0xC8, 0xFF, 0xFF, 0xFF))
        } else {
            (theme.text_primary, theme.text_tertiary)
        };

        let title_x = rect.left + 8.0;
        Label::new(row.title)
            .with_style(PALETTE_TEXT)
            .with_color(title_color)
            .centered_on(title_x, rect.center_y())
            .render(canvas);

        if let Some(badge) = row.badge {
            // The row's own size, not a footnote: it is part of the same
            // phrase as the title — "Go to Path › path" — and a smaller run
            // reads as an annotation about the row rather than as the rest of
            // what the row says.
            let advance = PALETTE_TEXT.font().measure_str(row.title, None).0;
            Label::new(badge)
                .with_style(PALETTE_TEXT)
                .with_color(dim_color)
                .centered_on(title_x + advance + 10.0, rect.center_y())
                .render(canvas);
        }

        // The right edge, filled from the outside in: the shortcut hard
        // against it, then whatever second fact the row has.
        let mut right = rect.right - 8.0;
        if let Some(shortcut) = row.shortcut {
            let advance = PALETTE_DETAIL.font().measure_str(shortcut, None).0;
            Label::new(shortcut)
                .with_style(PALETTE_DETAIL)
                .with_color(dim_color)
                .centered_on(right - advance, rect.center_y() + 1.0)
                .render(canvas);
            right -= advance + 12.0;
        }
        if let Some(subtitle) = row.subtitle {
            let font = PALETTE_DETAIL.font();
            let available = right - title_x - 120.0;
            if available > 40.0 {
                let text = ellipsize(&font, subtitle, available);
                let advance = font.measure_str(&text, None).0;
                Label::new(text)
                    .with_style(PALETTE_DETAIL)
                    .with_color(dim_color)
                    .centered_on(right - advance, rect.center_y() + 1.0)
                    .render(canvas);
            }
        }
    }
}

/// The preview pane's content, as a closure the scene records into its own
/// layer's cached picture.
///
/// The panel is the surface's own box, so this draws from `(0, 0)` rather than
/// in window coordinates: the column's position on screen is the surface's,
/// and panning the Miller stack moves it without touching what was painted.
///
/// Nothing here paints the pane's ground. That is `content_ground` — and *not*
/// `otto_kit::preview::background`, which is the translucent material Quick
/// View floats over a dimmed window with. This pane is not a card laid over
/// the browser; it reads as one more column on the same opaque paper the
/// listing sits on. The surface is cleared to it first.
///
/// The decode is cloned in, because the picture outlives the frame that
/// recorded it. That only happens when the selection changes or a decode
/// lands, which is exactly when the picture had to be rebuilt anyway.
pub fn preview_content(
    data: &PreviewData<'_>,
    theme: Theme,
) -> impl Fn(&Canvas, f32, f32) + Send + Sync + 'static {
    let name = data.name.to_string();
    let icon_chain = data.icon_chain.clone();
    let decoded = data.decoded.cloned();
    let video = data.video.map(otto_peek::session::Video::snapshot);
    let video_on_surface = data.video_on_surface;
    let first_row = data.first_row;
    let info = data.info.clone();
    let selection = data.caption_selection.clone();

    move |canvas: &Canvas, width: f32, height: f32| {
        let panel = Rect::from_wh(width, height);
        // The caption is laid out from the bottom up — the facts, then the
        // name above them — and whatever is left over is the preview's. That
        // way the name and the facts sit on the same line whatever the file
        // is, instead of riding up and down with the size of the thing above
        // them, and the preview gets every point that is not spoken for.
        draw_preview_caption(canvas, &theme, panel, &name, &info, selection.as_ref());
        let stage = preview_stage_rect(panel, info.len());
        draw_preview_stage(
            canvas,
            &theme,
            stage,
            decoded.as_ref(),
            video.as_ref(),
            video_on_surface,
            &icon_chain,
            first_row,
        );
    }
}

/// The drag image for a file picked up by its preview: the picture the
/// column is already showing, and nothing else.
///
/// A drag out of the listing carries rows because rows are what the eye was
/// looking at. Out of the preview column, what the eye was looking at is the
/// picture — so that is what lifts off, at the size it is on screen, and the
/// file travels under it looking like itself rather than like a row it is
/// nowhere near.
pub fn preview_drag_picture(
    data: &PreviewData<'_>,
    theme: Theme,
) -> impl Fn(&Canvas, f32, f32) + Send + Sync + 'static {
    let icon_chain = data.icon_chain.clone();
    let decoded = data.decoded.cloned();
    let first_row = data.first_row;

    move |canvas: &Canvas, width: f32, height: f32| {
        canvas.clear(Color::TRANSPARENT);
        let stage = Rect::from_wh(width, height);
        draw_preview_stage(
            canvas,
            &theme,
            stage,
            decoded.as_ref(),
            None,
            false,
            &icon_chain,
            first_row,
        );
    }
}

/// The player's box within the preview column's stage: the video's own
/// shape, not the whole stage. The picture fills the box's width and the
/// transport rides under it, so the box is `width / aspect + transport`,
/// capped to the stage and centred in what is left. Until the aspect is
/// known the box is the stage and the fitted draw letterboxes — one frame,
/// then it snaps to shape. Drawing and hit-testing both measure against this,
/// so they cannot disagree about where the controls are.
pub fn preview_video_box(stage: Rect, aspect: Option<f32>) -> Rect {
    match aspect {
        Some(aspect) if aspect > 0.0 => {
            let width = stage.width();
            let height = (width / aspect + otto_media_kit::transport::HEIGHT).min(stage.height());
            let top = (stage.center_y() - height / 2.0).max(stage.top);
            Rect::from_xywh(stage.left, top, width, height)
        }
        _ => stage,
    }
}

/// The part of the preview column the previewed thing itself occupies: the
/// panel less the caption band at its foot.
///
/// Public because it is a *target* as well as a layout: pressing on the
/// picture picks the file up (see [`crate::app`]), so the hit test and the
/// drawing have to agree on where the picture is.
pub fn preview_stage_rect(panel: Rect, info_lines: usize) -> Rect {
    let caption = preview_caption_rect(panel, info_lines);
    Rect::from_ltrb(
        panel.left,
        panel.top,
        panel.right,
        (caption.top - PREVIEW_GAP).max(panel.top),
    )
}

/// The previewed thing, drawn into `stage` — a decode when one has landed,
/// and the file's own icon drawn large when one has not.
fn draw_preview_stage(
    canvas: &Canvas,
    theme: &Theme,
    stage: Rect,
    decoded: Option<&otto_kit::preview::Preview>,
    video: Option<&otto_peek::session::VideoSnapshot>,
    // Whether a video is drawn on its own subsurface over this stage, in
    // which case the stage is left to the column ground here.
    on_surface: bool,
    icon_chain: &[String],
    first_row: usize,
) {
    // A song shows what the column shows for any card, its cover art or
    // the file's icon, with the transport along the foot of the stage. It
    // has no frames, so it is drawn here rather than on the video's
    // subsurface, which `pane_surfaces::sync_preview_video` keeps hidden
    // for it. A player that failed leaves the stage as it was.
    if let Some(song) = video
        .filter(|video| video.audio && video.state.playback != otto_media_kit::Playback::Failed)
    {
        draw_preview_stage(
            canvas,
            theme,
            otto_media_kit::view::stage_rect(stage),
            decoded,
            None,
            false,
            icon_chain,
            first_row,
        );
        otto_media_kit::view::draw_transport(
            canvas,
            stage,
            &song.state,
            otto_media_kit::view::Interaction {
                scrubbing: song.scrubbing,
                transport_opacity: 1.0,
            },
            theme,
        );
        return;
    }
    // A video plays in the stage, transport and all, the same view Quick
    // View draws in its panel. The card the decoder produced is its poster.
    if let Some(video) = video.filter(|video| !video.audio) {
        // On its own subsurface the player draws itself; the scene layer
        // leaves the stage to the column's ground so it is not re-recorded on
        // every frame. See `pane_surfaces::sync_preview_video`.
        if on_surface {
            return;
        }
        let poster = video
            .poster
            .as_ref()
            .and_then(otto_kit::preview::Pixels::to_image);
        let box_rect = preview_video_box(stage, video.aspect());
        canvas.save();
        canvas.clip_rect(stage, None, false);
        otto_media_kit::view::draw_frame(
            canvas,
            box_rect,
            video.frame.as_ref(),
            poster.as_ref(),
            &video.state,
            otto_media_kit::view::Interaction {
                scrubbing: video.scrubbing,
                transport_opacity: 1.0,
            },
            theme,
        );
        canvas.restore();
        return;
    }
    // Nothing the previewer produced may leave the stage. The decoders
    // bound what they return, and each drawing path lays itself out to
    // fit, but the content is a *file's* — an archive with hundreds of
    // long entry names, a text file with no line breaks — and the one
    // place that must not depend on the file being reasonable is the one
    // where overflow would draw over the caption below it.
    //
    // A picture's shadow is the exception: it falls just outside the
    // picture, and is drawn first so the picture sits on it.
    if let Some(picture) = preview_picture_rect(stage, decoded, first_row) {
        draw_picture_shadow(canvas, picture);
    }
    canvas.save();
    canvas.clip_rect(stage, None, false);
    match decoded {
        // A decoder that gave up (an unreadable archive, a format with no
        // previewer) is not a blank panel, and neither is one still
        // running: the file's own icon is still true, and drawn large it
        // is a preview of a kind rather than a placeholder apologising
        // for itself.
        Some(otto_kit::preview::Preview::Unavailable { .. }) | None => {
            draw_preview_icon(canvas, stage, icon_chain);
        }
        // A card is a description — a title, a subtitle and a table of
        // facts — and this column already carries every one of those in
        // the caption below. Drawn here it says the same things twice, in
        // the space meant for the thing itself. What the card was carrying
        // that the caption is not is its artwork: cover art, an embedded
        // thumbnail, an mp4's poster frame. That is shown as the picture
        // it is, and a card with none falls back to the file's own icon.
        Some(otto_kit::preview::Preview::Card { hero, .. }) => match hero {
            Some(pixels) => {
                let hero = otto_kit::preview::Preview::Pixels {
                    pixels: pixels.clone(),
                    pages: 1,
                    page: 1,
                };
                otto_kit::preview::draw(
                    canvas,
                    stage,
                    &hero,
                    theme,
                    first_row,
                    otto_kit::preview::Zoom::FIT,
                    &|name, size| {
                        icons::cached_icon_chain_at(&[name], size, icons::FULL_COLOUR_SIZE)
                    },
                );
                stroke_image_frame(canvas, theme, stage, &hero, first_row);
            }
            None => draw_preview_icon(canvas, stage, icon_chain),
        },
        Some(preview) => {
            otto_kit::preview::draw(
                canvas,
                stage,
                preview,
                theme,
                first_row,
                // The docked column is a glance, not a viewer: zooming
                // belongs to Peek, which is the panel the user
                // opened deliberately. A document shows its top.
                otto_kit::preview::Zoom::resting(preview),
                &|name, size| icons::cached_icon_chain_at(&[name], size, icons::FULL_COLOUR_SIZE),
            );
            stroke_image_frame(canvas, theme, stage, preview, first_row);
        }
    }
    canvas.restore();
}

/// Where the preview column draws a picture in `stage`: the decode's own,
/// or a card's artwork. `None` for anything that is not a picture.
fn preview_picture_rect(
    stage: Rect,
    decoded: Option<&otto_kit::preview::Preview>,
    first_row: usize,
) -> Option<Rect> {
    let pixels = match decoded? {
        otto_kit::preview::Preview::Pixels { pixels, .. } => pixels,
        otto_kit::preview::Preview::Card {
            hero: Some(pixels), ..
        } => pixels,
        _ => return None,
    };
    // Laid out from its size alone: the frames are not copied for it.
    let picture = otto_kit::preview::Preview::Pixels {
        pixels: otto_kit::preview::Pixels {
            width: pixels.width,
            height: pixels.height,
            intrinsic_width: pixels.intrinsic_width,
            intrinsic_height: pixels.intrinsic_height,
            data: Vec::new(),
            frame_delays: Vec::new(),
            words: Vec::new(),
        },
        pages: 1,
        page: 1,
    };
    let content =
        otto_kit::preview::layout(stage, &picture, first_row, otto_kit::preview::Zoom::FIT).content;
    (content.width() >= 1.0 && content.height() >= 1.0).then_some(content)
}

/// A hairline around the picture's own edges — the fitted rect, not the
/// stage. An image rarely has the column's aspect ratio, so it is drawn
/// centred in a band of empty column, and a photograph with pale corners or
/// a screenshot on a white ground simply dissolves into that emptiness with
/// nothing to say where the file ends. The frame is the file's outline, so
/// it is drawn only for pictures: text and listings fill the stage they are
/// given and have no edges of their own to trace.
fn stroke_image_frame(
    canvas: &Canvas,
    theme: &Theme,
    stage: Rect,
    preview: &otto_kit::preview::Preview,
    first_row: usize,
) {
    if !matches!(preview, otto_kit::preview::Preview::Pixels { .. }) {
        return;
    }
    let content =
        otto_kit::preview::layout(stage, preview, first_row, otto_kit::preview::Zoom::FIT).content;
    if content.width() < 1.0 || content.height() < 1.0 {
        return;
    }
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(otto_kit::skia::paint::Style::Stroke);
    paint.set_stroke_width(1.0);
    paint.set_color(theme.fill_primary);
    // Inset by half the stroke so the line lands *on* the picture's edge
    // rather than straddling it, which at a fractional scale reads as two
    // half-lit pixels instead of one crisp one.
    canvas.draw_rect(content.with_inset((0.5, 0.5)), &paint);
}

/// Room between the preview and the name below it.
const PREVIEW_GAP: f32 = 14.0;
/// How far the caption's side margins hold its text off the column's edges.
const PREVIEW_PAD: f32 = 16.0;
/// The gap under the last line of facts, along the foot of the column. Wider
/// than the side margins: the column ends there, and text that stops as close
/// to the bottom edge as it does to the sides reads as having run out of
/// room rather than as having been placed.
const PREVIEW_FOOT: f32 = 32.0;
const PREVIEW_NAME_H: f32 = 22.0;
const PREVIEW_INFO_H: f32 = 18.0;

/// The band at the foot of the preview column: the name, and the facts under
/// it. Sized for however many facts there are, and pinned to the bottom.
fn preview_caption_rect(panel: Rect, lines: usize) -> Rect {
    let height = PREVIEW_NAME_H + lines as f32 * PREVIEW_INFO_H + PREVIEW_FOOT;
    Rect::from_ltrb(
        panel.left,
        (panel.bottom - height).max(panel.top),
        panel.right,
        panel.bottom,
    )
}

/// The file's name, and the facts about it, along the bottom of the column,
/// with whatever of them is selected highlighted behind.
fn draw_preview_caption(
    canvas: &Canvas,
    theme: &Theme,
    panel: Rect,
    name: &str,
    info: &[String],
    selection: Option<&TextSelection>,
) {
    let runs = preview_caption_runs(panel, name, info, theme);
    if let Some(selection) = selection {
        selection.draw_highlight(canvas, &runs, text_selection_colour(theme));
    }
    for run in &runs {
        run.draw(canvas);
    }
}

/// The preview column's caption as text runs, in `panel`'s coordinates: the
/// name, then a line per fact, centred. What it draws and what a press in it
/// selects from.
pub fn preview_caption_runs(
    panel: Rect,
    name: &str,
    info: &[String],
    theme: &Theme,
) -> Vec<TextRun> {
    let caption = preview_caption_rect(panel, info.len());
    let room = (panel.width() - PREVIEW_PAD * 2.0).max(40.0);
    let mut runs = vec![TextRun::centered(
        ellipsize(&styles::BODY_EMPHASIZED.font(), name, room),
        styles::BODY_EMPHASIZED,
        theme.text_primary,
        panel.center_x(),
        caption.top + PREVIEW_NAME_H / 2.0,
    )
    .with_full(name)];
    let mut y = caption.top + PREVIEW_NAME_H + PREVIEW_INFO_H / 2.0;
    for line in info {
        runs.push(
            TextRun::centered(
                ellipsize(&styles::CALLOUT.font(), line, room),
                styles::CALLOUT,
                theme.text_tertiary,
                panel.center_x(),
                y,
            )
            .with_full(line.as_str()),
        );
        y += PREVIEW_INFO_H;
    }
    runs
}

/// The file's icon, as large as the space above the caption allows.
///
/// It stands in for a preview that has not landed or cannot be made. Sized to
/// the stage rather than fixed at the listing's 16 points: this is the one
/// place the browser has room to show what a file *is* at a glance, and a
/// small icon marooned in a wide column reads as something missing.
fn draw_preview_icon(canvas: &Canvas, stage: Rect, icon_chain: &[String]) {
    const MAX: f32 = 128.0;
    let side = stage.width().min(stage.height()).min(MAX);
    if side < 16.0 {
        return;
    }
    let refs: Vec<&str> = icon_chain.iter().map(String::as_str).collect();
    let Some(image) =
        icons::cached_icon_chain_at(&refs, device_px(canvas, side), icons::FULL_COLOUR_SIZE)
    else {
        return;
    };
    let dst = Rect::from_xywh(
        stage.center_x() - side / 2.0,
        stage.center_y() - side / 2.0,
        side,
        side,
    );
    icons::draw_icon(canvas, &image, dst, &Paint::default());
}

fn device_px(canvas: &Canvas, size: f32) -> i32 {
    icons::device_px(canvas, size)
}

fn draw_solar_glyph(canvas: &Canvas, name: &str, center: Point, size: f32, color: Color) -> bool {
    icons::draw_solar_glyph(
        canvas,
        name,
        center,
        size,
        color,
        icons::LINEAR_STROKE_WIDTH,
    )
}

fn draw_sidebar(canvas: &Canvas, f: &Frame) {
    let theme = f.theme;

    // Set like the header's subtitle, the item count, so the two quiet
    // lines at the top of the window read as one voice.
    Label::new(otto_kit::t!("files-places"))
        .with_style(styles::SUBHEADLINE_EMPHASIZED)
        .with_color(if f.focused {
            theme.text_secondary
        } else {
            theme.text_tertiary
        })
        .centered_on(20.0, 54.0 - sidebar_lift())
        .render(canvas);

    // The sidebar's edge, with the content pane's shadow cast across it.
    otto_kit::components::source_list::draw_trailing_edge(
        canvas,
        sidebar_w(),
        0.0,
        f.window_h(),
        theme,
    );

    let dragging = f.dragging_place.map(|drag| drag.index);
    for (i, place) in f.places.iter().enumerate() {
        // The row being sorted is its ghost until it is let go; the others
        // stand aside to leave it the room it will land in.
        if dragging == Some(i) {
            continue;
        }
        let shift = f.place_shifts.get(i).copied().unwrap_or(0.0);
        let rect = place_rect(i).with_offset((0.0, shift));
        let selected = f.selected_place == Some(i);

        if selected {
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            paint.set_color(theme.fill_secondary);
            canvas.draw_rrect(RRect::new_rect_xy(rect, 6.0, 6.0), &paint);
        }
        draw_place_content(canvas, theme, place, rect, selected);
    }

    if let Some(drag) = f.dragging_place {
        if let Some(place) = f.places.get(drag.index) {
            draw_place_ghost(canvas, theme, place, place_ghost_rect(drag, f.places.len()));
        }
    }
}

/// A sidebar row being sorted, and how far the pointer has carried it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaceDragFrame {
    pub index: usize,
    /// The pointer's travel since the press, down positive.
    pub dy: f32,
}

/// Where the ghost of a row being sorted is drawn: the row, carried by the
/// pointer's travel, held inside the sidebar's column of rows so it reads as
/// the row moving along its list rather than as something torn off it.
///
/// Held at both ends, by the first row and the last of `count`: past either,
/// the row would still land at that end, and the ghost says so.
pub fn place_ghost_rect(drag: PlaceDragFrame, count: usize) -> Rect {
    let rect = place_rect(drag.index);
    let top = place_rect(0).top - PLACE_GAP_REACH;
    let bottom = place_rect(count.saturating_sub(1)).top + PLACE_GAP_REACH;
    let dy = drag
        .dy
        .clamp(top - rect.top, (bottom - rect.top).max(top - rect.top));
    rect.with_offset((0.0, dy))
}

/// A place's icon and label, in `rect`.
fn draw_place_content(canvas: &Canvas, theme: &Theme, place: &Place, rect: Rect, selected: bool) {
    // Quiet navigation leaves the file selection as the primary emphasis.
    let icon_tone = if selected {
        theme.accent
    } else if theme.is_dark() {
        theme.text_secondary
    } else {
        Color::from_argb(0x78, 0, 0, 0)
    };
    let text_tone = if selected {
        theme.text_primary
    } else {
        icon_tone
    };
    if let Some(image) = icons::cached_glyph_chain(
        &[place.icon.as_str(), "folder"],
        device_px(canvas, SIDEBAR_ICON_SIZE),
        Color::BLACK,
    ) {
        let dst = Rect::from_xywh(
            rect.left + 8.0,
            rect.center_y() - SIDEBAR_ICON_SIZE / 2.0,
            SIDEBAR_ICON_SIZE,
            SIDEBAR_ICON_SIZE,
        );
        // Otto's own glyph where it has one, otherwise the theme's
        // small-size art: a monochrome outline baked at whatever colour
        // the theme authored it in. Either way SrcIn gives it the tone
        // once, keeping its alpha, the way a symbolic icon is drawn.
        let mut paint = Paint::default();
        paint.set_color_filter(otto_kit::skia::color_filters::blend(
            icon_tone,
            otto_kit::skia::BlendMode::SrcIn,
        ));
        icons::draw_icon(canvas, &image, dst, &paint);
    }

    Label::new(&place.label)
        .with_style(SIDEBAR_LABEL_STYLE)
        .with_color(text_tone)
        .centered_on(rect.left + 40.0, rect.center_y())
        .render(canvas);
}

/// The row being sorted, lifted off the list: the row itself on a card of
/// the popup material, with a shadow under it so it reads as above the rows
/// it passes over.
fn draw_place_ghost(canvas: &Canvas, theme: &Theme, place: &Place, rect: Rect) {
    let mut card = Paint::default();
    card.set_anti_alias(true);
    card.set_image_filter(otto_kit::skia::image_filters::drop_shadow(
        (0.0, 2.0),
        (4.0, 4.0),
        Color::from_argb(70, 0, 0, 0),
        None,
        None,
        None,
    ));
    card.set_color(opaque(theme.material_popup));
    canvas.draw_rrect(RRect::new_rect_xy(rect, 6.0, 6.0), &card);
    draw_place_content(canvas, theme, place, rect, false);
}

fn draw_header(canvas: &Canvas, f: &Frame) {
    let theme = f.theme;
    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    // The header's own ground — the content's, thinned just enough for the
    // frost to show through so the translucency runs across the whole top of
    // the window instead of stopping at the sidebar's edge — is the header
    // layer's background style. The hairline below is drawn here, because it
    // is what separates it from the opaque file area.
    if !nav_hidden() {
        draw_nav_buttons(canvas, f);
    }

    if f.action_row.is_some() {
        // The picker's header is a toolbar, not a title bar: one row, no
        // window title, no item count. What the user needs here is where
        // they are and how to get elsewhere — the same things the macOS open
        // panel puts on its single toolbar row.
        draw_location_button(canvas, f);
    } else if f.path_entry {
        // The title line, editable. The subtitle stays put underneath: it
        // says what is in the folder, which is still true while a new one is
        // being typed, and losing it would make the header jump.
        draw_path_field(canvas, f);
    } else {
        // Both drop a step down the text scale while the window is in the
        // background — the title reads as a label rather than as the thing
        // being worked on.
        Label::new(f.title)
            .with_style(styles::TITLE_1_EMPHASIZED)
            .with_color(if f.focused {
                theme.text_primary
            } else {
                theme.text_secondary
            })
            .centered_on(title_x(), title_cy())
            .render(canvas);

        Label::new(&f.subtitle)
            .with_style(styles::SUBHEADLINE_EMPHASIZED)
            .with_color(if f.focused {
                theme.text_secondary
            } else {
                theme.text_tertiary
            })
            .centered_on(subtitle_x(), subtitle_cy())
            .render(canvas);
    }

    match f.trash.as_ref() {
        Some(chrome) => draw_trash_actions(canvas, f, chrome),
        None => draw_switcher(canvas, f),
    }
    if let (Some(controls), None) = (f.photos_controls, f.trash.as_ref()) {
        draw_photos_controls(canvas, f, controls);
    }

    paint.set_color(theme.fill_tertiary);
    paint.set_stroke_width(1.0);
    canvas.draw_line(
        Point::new(sidebar_w(), header_h()),
        Point::new(f.width, header_h()),
        &paint,
    );
}

/// The path entry's ground: paper with a hairline, the same box the picker's
/// name field draws. The value, caret and selection are the input's own.
fn draw_path_field(canvas: &Canvas, f: &Frame) {
    let field = path_field_rect(f.width);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(content_ground());
    canvas.draw_rrect(RRect::new_rect_xy(field, 6.0, 6.0), &paint);
    paint.set_style(otto_kit::skia::paint::Style::Stroke);
    paint.set_stroke_width(1.0);
    paint.set_color(accent(f.theme));
    canvas.draw_rrect(RRect::new_rect_xy(field, 6.0, 6.0), &paint);
}

/// The filter strip: the field, the scope pills, and the hairline that closes
/// the band off from the listing below it.
///
/// Like [`draw_path_field`] it paints no query text — the host renders the
/// `TextInput` over this afterwards. The placeholder is drawn here rather than
/// by the field, because an empty `TextInput` has nothing to say and the field
/// still has to read as a search box while it is empty.
pub fn draw_search_band(canvas: &Canvas, f: &Frame) {
    let theme = f.theme;
    let band = search_band_rect(f.width);
    let field = search_field_rect(f.width);

    // No ground: the header panel's material already runs the full
    // [`header_h`], strip included, and painting it again here would double
    // the translucency and leave a visible seam at [`HEADER_H`].
    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    // The field is sunk into the strip rather than raised off it: a recess is
    // what says "type here" on a band that is itself chrome.
    paint.set_color(theme.fill_quaternary);
    canvas.draw_rrect(RRect::new_rect_xy(field, 8.0, 8.0), &paint);
    paint.set_style(otto_kit::skia::paint::Style::Stroke);
    paint.set_stroke_width(1.0);
    // The accent ring means "the keys are coming here", so it follows the
    // keyboard rather than the strip: click a file and the ring goes quiet
    // while the query and its results stay up.
    paint.set_color(if f.search_focused {
        accent(theme)
    } else {
        theme.fill_tertiary
    });
    canvas.draw_rrect(RRect::new_rect_xy(field, 8.0, 8.0), &paint);
    paint.set_style(otto_kit::skia::paint::Style::Fill);

    // The magnifier: a circle and a stub of a handle, drawn rather than
    // fetched, so it cannot go missing on a sparse icon theme.
    let cx = field.left + 14.0;
    let cy = field.center_y();
    let mut glass = Paint::default();
    glass.set_anti_alias(true);
    glass.set_style(otto_kit::skia::paint::Style::Stroke);
    glass.set_stroke_width(1.3);
    glass.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    glass.set_color(theme.text_tertiary);
    canvas.draw_circle((cx - 0.5, cy - 1.0), 4.5, &glass);
    canvas.draw_line(
        Point::new(cx + 2.8, cy + 2.4),
        Point::new(cx + 5.6, cy + 5.2),
        &glass,
    );

    if f.search.is_none_or(str::is_empty) {
        Label::new(otto_kit::t_owned!(
            "files-search-placeholder",
            folder = f.search_placeholder
        ))
        .with_style(SEARCH_TEXT_STYLE)
        .with_color(theme.text_tertiary)
        // Nudged clear of the caret, which sits exactly on the inset: with
        // the placeholder starting there too, the bar lands on top of its
        // first letter instead of in front of it.
        .centered_on(
            field.left + SEARCH_TEXT_INSET + SEARCH_PLACEHOLDER_NUDGE,
            field.center_y(),
        )
        .render(canvas);
    }

    for (rect, scope) in search_scope_rects(f.width)
        .into_iter()
        .zip([SearchScope::Folder, SearchScope::Everywhere])
    {
        // Both pills carry a ground. Only the lit one is filled, but the
        // other still has to read as something you can press — a label alone
        // on this material disappears.
        let on = scope == f.search_scope;
        paint.set_color(if on {
            theme.fill_primary
        } else {
            theme.fill_tertiary
        });
        canvas.draw_rrect(
            RRect::new_rect_xy(rect, rect.height() / 2.0, rect.height() / 2.0),
            &paint,
        );
        Label::new(scope.label())
            // A step under the query beside them: the scope is a qualifier on
            // what you are typing, not part of it.
            .with_style(styles::SUBHEADLINE)
            .with_color(if on {
                theme.text_primary
            } else {
                theme.text_secondary
            })
            // `centered_at`, not `centered_on`: the label has to be measured
            // to sit in the middle of the pill, and the labels are different
            // lengths in every language.
            .centered_at(rect.center_x(), rect.center_y())
            .render(canvas);
    }

    paint.set_color(theme.fill_tertiary);
    paint.set_style(otto_kit::skia::paint::Style::Stroke);
    paint.set_stroke_width(1.0);
    canvas.draw_line(
        Point::new(band.left, band.bottom),
        Point::new(band.right, band.bottom),
        &paint,
    );
}

/// The picker's location control: the kit's pop-up button, as Settings draws
/// it, with the current directory's folder icon before its name. Centred on
/// the toolbar row between the navigation arrows and the view switcher; its
/// menu lists the directories above this one, below it.
fn draw_location_button(canvas: &Canvas, f: &Frame) {
    let theme = f.theme;
    let rect = location_rect(f.width);
    let open = f.action_row.as_ref().is_some_and(|row| row.location_open);

    // The theme's full-colour art, like the listing's rows: the 16px tier of
    // many themes is a grey outline, which is not the folder the menu shows.
    let names: Vec<&str> = f
        .action_row
        .as_ref()
        .map(|row| row.location_icon.iter().map(String::as_str).collect())
        .filter(|names: &Vec<&str>| !names.is_empty())
        .unwrap_or_else(|| vec!["folder"]);
    let icon = icons::cached_icon_chain_at(
        &names,
        device_px(canvas, field::ICON_SIZE),
        icons::FULL_COLOUR_SIZE,
    );
    field::draw_with_icon(
        canvas,
        rect,
        icon.as_ref(),
        f.title,
        if open {
            DropdownInteraction::Open
        } else {
            DropdownInteraction::Normal
        },
        LOCATION_PLACEMENT,
        theme,
    );

    // New Folder, beside it: a plain capsule, the same family as the nav pair.
    // Otto's own glyph, like the switcher's; the strokes below stand in when
    // the Solar set isn't installed.
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    let mut glyph = Paint::default();
    glyph.set_anti_alias(true);
    glyph.set_color(theme.text_secondary);
    glyph.set_style(otto_kit::skia::paint::Style::Stroke);
    glyph.set_stroke_width(1.6);
    glyph.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    glyph.set_stroke_join(otto_kit::skia::paint::Join::Round);
    let button = new_folder_rect(f.width);
    paint.set_color(theme.fill_tertiary);
    canvas.draw_rrect(RRect::new_rect_xy(button, NAV_RADIUS, NAV_RADIUS), &paint);
    let (bx, by) = (button.center_x(), button.center_y());
    if !draw_solar_glyph(
        canvas,
        "folder-new-symbolic",
        Point::new(bx, by),
        TOOLBAR_GLYPH,
        theme.text_secondary,
    ) {
        // A folder: tab on the top left, body below it, a plus inside.
        let mut folder = otto_kit::skia::PathBuilder::new();
        folder.move_to((bx - 8.0, by + 5.5));
        folder.line_to((bx - 8.0, by - 5.5));
        folder.line_to((bx - 3.5, by - 5.5));
        folder.line_to((bx - 1.5, by - 3.5));
        folder.line_to((bx + 8.0, by - 3.5));
        folder.line_to((bx + 8.0, by + 5.5));
        folder.close();
        canvas.draw_path(&folder.detach(), &glyph);
        let mut plus = otto_kit::skia::PathBuilder::new();
        plus.move_to((bx, by - 1.0));
        plus.line_to((bx, by + 4.0));
        plus.move_to((bx - 2.5, by + 1.5));
        plus.line_to((bx + 2.5, by + 1.5));
        canvas.draw_path(&plus.detach(), &glyph);
    }
}

fn draw_nav_buttons(canvas: &Canvas, f: &Frame) {
    let pair = nav_pair::NavPair {
        can_go_back: f.can_go_back,
        can_go_forward: f.can_go_forward,
        pressed: f.nav_pressed,
    };
    nav_pair::draw(canvas, nav_group_rect(), pair, f.theme);
}

/// The view switcher: list, icon grid, Miller columns, photo wall, as the
/// kit's segmented control. Its glyphs are Otto's own from the Solar set,
/// never the theme's, so it reads the same whatever theme is in force; the
/// shapes below stand in when the set isn't installed.
fn draw_switcher(canvas: &Canvas, f: &Frame) {
    let segments = SWITCHER_MODES.map(|mode| segmented::Segment::Glyph {
        name: switcher_glyph(mode),
        fallback: Some(switcher_fallback(mode)),
    });
    let selected = SWITCHER_MODES.iter().position(|m| *m == f.mode);
    segmented::draw(
        canvas,
        switcher_rect(f.width),
        &segments,
        selected,
        if f.mode_locked {
            // A locked switcher's other segments are not merely unselected,
            // they are unavailable, and the quieter ink says so.
            segmented::SegmentedInteraction::Locked
        } else {
            segmented::SegmentedInteraction::Normal
        },
        f.theme,
    );
}

/// The Solar glyph for a view switcher segment.
fn switcher_glyph(mode: ViewMode) -> &'static str {
    match mode {
        ViewMode::List => "otto-view-list-symbolic",
        ViewMode::Grid => "otto-view-grid-symbolic",
        ViewMode::Columns => "otto-view-columns-symbolic",
        ViewMode::Photos => "otto-view-photos-symbolic",
    }
}

/// The drawn stand-in for a segment's glyph, centred on a point.
fn switcher_fallback(mode: ViewMode) -> fn(&Canvas, Point, Color) {
    match mode {
        ViewMode::List => draw_list_glyph,
        ViewMode::Grid => draw_grid_glyph,
        ViewMode::Columns => draw_columns_glyph,
        ViewMode::Photos => draw_photos_glyph,
    }
}

fn glyph_paint(color: Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    paint
}

/// Three stacked lines.
fn draw_list_glyph(canvas: &Canvas, c: Point, color: Color) {
    let paint = glyph_paint(color);
    for r in 0..3 {
        let y = c.y - 4.0 + r as f32 * 4.0;
        canvas.draw_rrect(
            RRect::new_rect_xy(Rect::from_xywh(c.x - 7.0, y - 1.0, 14.0, 2.0), 1.0, 1.0),
            &paint,
        );
    }
}

/// A 2x2 block of squares.
fn draw_grid_glyph(canvas: &Canvas, c: Point, color: Color) {
    let paint = glyph_paint(color);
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

/// Three vertical bars.
fn draw_columns_glyph(canvas: &Canvas, c: Point, color: Color) {
    let paint = glyph_paint(color);
    for col in 0..3 {
        let x = c.x - 7.5 + col as f32 * 5.5;
        canvas.draw_rrect(
            RRect::new_rect_xy(Rect::from_xywh(x, c.y - 5.0, 4.0, 10.0), 1.0, 1.0),
            &paint,
        );
    }
}

/// Two rows of tiles of different widths: the justified wall.
fn draw_photos_glyph(canvas: &Canvas, c: Point, color: Color) {
    let paint = glyph_paint(color);
    for (x, y, w) in [
        (-7.0, -6.0, 8.0),
        (2.0, -6.0, 5.0),
        (-7.0, 1.0, 5.0),
        (-1.0, 1.0, 8.0),
    ] {
        canvas.draw_rrect(
            RRect::new_rect_xy(Rect::from_xywh(c.x + x, c.y + y, w, 5.0), 1.2, 1.2),
            &paint,
        );
    }
}

/// The icon grid. The cell drawing is deliberately free of browser state — it
/// takes an entry, a rect and whether it is selected — so a desktop surface can
/// call it with its own rects.
fn draw_grid(canvas: &Canvas, f: &Frame) {
    let theme = f.theme;
    let shown = content_viewport(f.width, f.height, ViewMode::Grid);
    let area = grid_area(f.width, f.height, f.pan);
    let Some(pane) = f.panes.last() else { return };

    canvas.save();
    canvas.clip_rect(shown, ClipOp::Intersect, true);

    // The desk says nothing about a folder that is empty, missing or still
    // being read: a sentence in the middle of the wallpaper would be the only
    // thing on screen, and an empty desk is the ordinary state of one.
    let quiet = is_desk() && (pane.error.is_some() || pane.loading || pane.entries.is_empty());
    if quiet {
        // Nothing to draw; see above.
    } else if let Some(error) = pane.error {
        draw_centered(canvas, area, error, theme.text_secondary);
    } else if pane.loading {
        draw_centered(
            canvas,
            area,
            otto_kit::t!("files-loading"),
            theme.text_tertiary,
        );
    } else if pane.entries.is_empty() {
        draw_centered(canvas, area, empty_message(f), theme.text_tertiary);
    } else {
        // Only the rows of cells the viewport is asking for are drawn. On a
        // desk that stacks, the grid stops at the overflow tile.
        let band = pane.band(area);
        let sections = f.grid_sections;
        let in_grid = f
            .desk_overflow
            .map_or(pane.entries.len(), |overflow| overflow.tile.first);
        for index in grid_visible_range_in(area, sections, in_grid, pane.scroll, band) {
            let cell = grid_cell_rect_in(area, sections, index, pane.scroll);
            // Placed icons come in no order down the grid, so the range is
            // all of them: skip those off the band here.
            if sections.slots.is_some() && !cell.intersects(band) {
                continue;
            }
            let entry = pane.entries[index];
            draw_grid_cell_with(
                canvas,
                theme,
                entry,
                cell,
                pane.is_selected(index),
                f.renaming == Some((f.panes.len() - 1, index)),
                f.thumbnail(entry),
                f.show_folders.then(|| containing_folder(entry)).flatten(),
            );
        }
        draw_grid_headers(canvas, theme, area, sections, pane.scroll, band);
        if let Some(overflow) = f.desk_overflow.as_ref() {
            // The open panel's tile stays lit: it is where the panel came
            // from and where it goes back to.
            let selected = overflow.panel.is_some()
                || overflow.tile.range().any(|index| pane.is_selected(index));
            draw_overflow_tile(
                canvas,
                f,
                &pane.entries,
                overflow.tile,
                overflow.cell(),
                selected,
            );
        }
    }

    if let Some(band) = f.marquee {
        draw_marquee(canvas, theme, band);
    }

    canvas.restore();
    pane.draw_scrollbar(canvas, theme);
}

/// The Photos view: pictures in justified rows under a heading per day, and
/// everything else as square tiles after them.
fn draw_photos(canvas: &Canvas, f: &Frame) {
    let theme = f.theme;
    let area = f.photos.area(f.width, f.height);
    let Some(pane) = f.panes.last() else { return };
    let depth = f.panes.len() - 1;

    canvas.save();
    canvas.clip_rect(f.photos.shown(f.width, f.height), ClipOp::Intersect, true);

    if let Some(error) = pane.error {
        draw_centered(canvas, area, error, theme.text_secondary);
    } else if pane.loading {
        draw_centered(
            canvas,
            area,
            otto_kit::t!("files-loading"),
            theme.text_tertiary,
        );
    } else if pane.entries.is_empty() {
        draw_centered(canvas, area, empty_message(f), theme.text_tertiary);
    } else {
        let band = pane.band(area);
        let range = f.photos.visible_range(area, pane.scroll, band);
        for index in range.start..range.end.min(pane.entries.len()) {
            let tile = f.photos.tile_rect(area, index, pane.scroll);
            let entry = pane.entries[index];
            let renaming = f.renaming == Some((depth, index));
            let state = PhotoTileState {
                selected: pane.is_selected(index),
                hovered: f.photo_hover == Some(index) && !renaming,
                cut: f.cut.iter().any(|path| path == &entry.path),
            };
            if f.photos.kind_at(index) == Some(SectionKind::Folders) {
                let pictures: Option<Vec<Option<&otto_kit::skia::Image>>> = f
                    .photo_folders
                    .and_then(|folders| folders.images(entry))
                    .map(|images| {
                        images
                            .iter()
                            .map(|(path, modified)| {
                                f.thumbs.and_then(|thumbs| thumbs.image(path, *modified))
                            })
                            .collect()
                    });
                draw_folder_card(
                    canvas,
                    theme,
                    entry,
                    tile,
                    state,
                    pictures.as_deref(),
                    renaming,
                );
                continue;
            }
            draw_photo_tile(canvas, theme, entry, tile, state, f.thumbnail(entry));
        }
        draw_photos_headers(canvas, theme, area, f.photos, pane.scroll, band);
    }

    if let Some(band) = f.marquee {
        draw_marquee(canvas, theme, band);
    }

    canvas.restore();
    pane.draw_scrollbar(canvas, theme);
}

/// The day headings over the Photos wall, pinned to the top of the band while
/// their own pictures are scrolled through — the grid's headings, with the
/// day's count beside the date.
fn draw_photos_headers(
    canvas: &Canvas,
    theme: &Theme,
    area: Rect,
    photos: &PhotosLayout,
    scroll: f32,
    band: Rect,
) {
    let headers = photos.headers(area, scroll);
    for (index, (rect, section)) in headers.iter().enumerate() {
        let next_top = headers.get(index + 1).map(|(r, _)| r.top);
        let stuck = rect.top.max(band.top);
        let top = match next_top {
            Some(next) if next <= stuck + PHOTOS_HEADER_H => next - PHOTOS_HEADER_H,
            _ => stuck,
        };
        if top + PHOTOS_HEADER_H < band.top || top > band.bottom {
            continue;
        }
        let placed = Rect::from_xywh(rect.left, top, rect.width(), PHOTOS_HEADER_H);
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_color(content_ground());
        // Out to the file area's edges, not just the heading's: the tiles
        // slide under the whole band rather than showing past its ends.
        canvas.draw_rect(
            Rect::from_ltrb(area.left, placed.top, area.right, placed.bottom),
            &paint,
        );

        // On the band's lower half, so the air above it separates the day
        // from the one before and the text sits close to its own pictures.
        let cy = placed.bottom - PHOTOS_HEADER_H * 0.35;
        let title_style = styles::HEADLINE;
        let title_w = title_style.font().measure_str(&section.title, None).0;
        Label::new(section.title.as_str())
            .with_style(title_style)
            .with_color(theme.text_primary)
            .centered_on(placed.left, cy)
            .render(canvas);
        Label::new(section.count.to_string())
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_tertiary)
            .centered_on(placed.left + title_w + 8.0, cy)
            .render(canvas);
    }
}

/// How one Photos tile is lit.
#[derive(Debug, Clone, Copy, Default)]
pub struct PhotoTileState {
    pub selected: bool,
    /// Under the pointer: the name is shown along the foot of the picture.
    pub hovered: bool,
    /// Marked by a pending cut, and dimmed until the paste.
    pub cut: bool,
}

/// One Photos tile: the picture — or a video's poster frame, with a play
/// badge over it — cropped to fill the tile, or, for anything else, its icon
/// and name on a quiet card.
///
/// Filled rather than fitted, unlike the grid's thumbnails: the tile already
/// has the picture's proportions, so the crop only trims what the clamp on
/// very wide and very tall pictures cut off, and a fitted picture would leave
/// the wall ragged.
pub fn draw_photo_tile(
    canvas: &Canvas,
    theme: &Theme,
    entry: &Entry,
    tile: Rect,
    state: PhotoTileState,
    thumb: Option<&otto_kit::skia::Image>,
) {
    if tile.is_empty() {
        return;
    }
    let shape = RRect::new_rect_xy(tile, PHOTOS_RADIUS, PHOTOS_RADIUS);
    // A video is laid out and drawn as its poster frame, like a picture.
    let photo = crate::photos::is_media(entry);
    let video = crate::photos::is_video(entry);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    if state.cut {
        paint.set_alpha(110);
    }

    canvas.save();
    canvas.clip_rrect(shape, ClipOp::Intersect, true);
    // The placeholder, and the ground a transparent picture sits on.
    let mut ground = Paint::default();
    ground.set_anti_alias(true);
    ground.set_color(theme.fill_quaternary);
    canvas.draw_rect(tile, &ground);

    match thumb.filter(|_| photo) {
        Some(image) => {
            canvas.draw_image_rect_with_sampling_options(
                image,
                Some((
                    &cover_crop(image, tile),
                    otto_kit::skia::canvas::SrcRectConstraint::Fast,
                )),
                tile,
                otto_kit::skia::sampling_options::SamplingOptions::from(
                    otto_kit::skia::sampling_options::CubicResampler::mitchell(),
                ),
                &paint,
            );
        }
        None if photo => {}
        None => draw_photo_card(canvas, theme, entry, tile, thumb, state.cut),
    }

    if video {
        draw_play_badge(canvas, tile, state.cut);
    }
    if state.hovered && photo {
        draw_photo_caption(canvas, entry, tile);
    }
    canvas.restore();
    // Over the picture, under the selection's rings.
    if photo {
        draw_picture_edge(canvas, tile, PHOTOS_RADIUS, state.cut);
    }

    if state.selected {
        draw_photo_selection(canvas, theme, tile, PHOTOS_RADIUS);
    }
}

/// The badge that says a tile is a video: a play triangle on a dark disc,
/// centred, sized to the tile within limits so it reads on a small tile and
/// does not shout on a large one. Drawn whether or not the poster has landed,
/// so a video is a video from the first frame.
fn draw_play_badge(canvas: &Canvas, tile: Rect, cut: bool) {
    let radius = (tile.width().min(tile.height()) * 0.14).clamp(12.0, 26.0);
    let (cx, cy) = (tile.center_x(), tile.center_y());
    let fade = if cut { 0.45 } else { 1.0 };

    let mut disc = Paint::default();
    disc.set_anti_alias(true);
    disc.set_color(Color::from_argb((110.0 * fade) as u8, 0, 0, 0));
    canvas.draw_circle((cx, cy), radius, &disc);

    let mut ring = Paint::default();
    ring.set_anti_alias(true);
    ring.set_style(otto_kit::skia::paint::Style::Stroke);
    ring.set_stroke_width(1.5);
    ring.set_color(Color::from_argb((200.0 * fade) as u8, 255, 255, 255));
    canvas.draw_circle((cx, cy), radius, &ring);

    // The triangle's centroid sits a third of the way in from its flat side,
    // so it is nudged right to look centred in the disc.
    let side = radius * 0.95;
    let half = side * 0.5;
    let left = cx - side * 0.36;
    let mut triangle = PathBuilder::new();
    triangle.move_to(Point::new(left, cy - half));
    triangle.line_to(Point::new(left + side * 0.87, cy));
    triangle.line_to(Point::new(left, cy + half));
    triangle.close();
    let mut ink = Paint::default();
    ink.set_anti_alias(true);
    ink.set_color(Color::from_argb((240.0 * fade) as u8, 255, 255, 255));
    canvas.draw_path(&triangle.detach(), &ink);
}

/// A folder in the Photos view: a card of the newest pictures inside it —
/// one large, two small stacked beside it — over the folder's icon, name and
/// date.
///
/// `pictures` is `None` while the folder has not been looked into yet, and
/// empty for a folder with no pictures in it; each picture is `None` until
/// its thumbnail lands. A folder with none shows a plain folder instead.
pub fn draw_folder_card(
    canvas: &Canvas,
    theme: &Theme,
    entry: &Entry,
    cell: Rect,
    state: PhotoTileState,
    pictures: Option<&[Option<&otto_kit::skia::Image>]>,
    renaming: bool,
) {
    let mosaic = Rect::from_xywh(cell.left, cell.top, cell.width(), FOLDER_MOSAIC_H);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    if state.cut {
        paint.set_alpha(110);
    }
    let mut ground = Paint::default();
    ground.set_anti_alias(true);
    ground.set_color(theme.fill_quaternary);

    canvas.save();
    canvas.clip_rrect(
        RRect::new_rect_xy(mosaic, FOLDER_RADIUS, FOLDER_RADIUS),
        ClipOp::Intersect,
        true,
    );
    canvas.draw_rect(mosaic, &ground);
    match pictures {
        Some(pictures) if !pictures.is_empty() => {
            for (slot, picture) in folder_mosaic(mosaic, pictures.len())
                .into_iter()
                .zip(pictures)
            {
                match picture {
                    Some(image) => {
                        canvas.draw_image_rect_with_sampling_options(
                            image,
                            Some((
                                &cover_crop(image, slot),
                                otto_kit::skia::canvas::SrcRectConstraint::Fast,
                            )),
                            slot,
                            otto_kit::skia::sampling_options::SamplingOptions::from(
                                otto_kit::skia::sampling_options::CubicResampler::mitchell(),
                            ),
                            &paint,
                        );
                    }
                    None => {
                        let mut wait = ground.clone();
                        wait.set_color(theme.fill_tertiary);
                        canvas.draw_rect(slot, &wait);
                    }
                }
            }
        }
        // Not looked into yet: the plain card, which is also what a folder
        // with no pictures keeps.
        _ => {
            let chain = entry.icon_chain();
            let refs: Vec<&str> = chain.iter().map(String::as_str).collect();
            let edge = DEFAULT_GRID_ICON;
            if let Some(image) =
                icons::cached_icon_chain_at(&refs, device_px(canvas, edge), icons::FULL_COLOUR_SIZE)
            {
                icons::draw_icon(
                    canvas,
                    &image,
                    Rect::from_xywh(
                        mosaic.center_x() - edge / 2.0,
                        mosaic.center_y() - edge / 2.0,
                        edge,
                        edge,
                    ),
                    &paint,
                );
            }
        }
    }
    canvas.restore();
    if pictures.is_some_and(|pictures| !pictures.is_empty()) {
        draw_picture_edge(canvas, mosaic, FOLDER_RADIUS, state.cut);
    }

    if state.selected {
        draw_photo_selection(canvas, theme, mosaic, FOLDER_RADIUS);
    }
    if renaming {
        return;
    }

    // The caption: the icon theme's folder, small, the name beside it, the
    // date under both.
    const CAPTION_ICON: f32 = 16.0;
    let name_cy = mosaic.bottom + 15.0;
    let chain = entry.icon_chain();
    let refs: Vec<&str> = chain.iter().map(String::as_str).collect();
    if let Some(image) = icons::cached_icon_chain_at(
        &refs,
        device_px(canvas, CAPTION_ICON),
        icons::FULL_COLOUR_SIZE,
    ) {
        icons::draw_icon(
            canvas,
            &image,
            Rect::from_xywh(
                cell.left + 2.0,
                name_cy - CAPTION_ICON / 2.0,
                CAPTION_ICON,
                CAPTION_ICON,
            ),
            &paint,
        );
    }
    let name_x = cell.left + CAPTION_ICON + 8.0;
    let style = styles::BODY_EMPHASIZED;
    let name = ellipsize(&style.font(), &entry.name, cell.right - name_x);
    let (primary, secondary) = if state.cut {
        (
            dim_color(theme.text_primary),
            dim_color(theme.text_secondary),
        )
    } else {
        (theme.text_primary, theme.text_secondary)
    };
    Label::new(name)
        .with_style(style)
        .with_color(primary)
        .centered_on(name_x, name_cy)
        .render(canvas);
    if let Some(modified) = entry.modified {
        Label::new(model::format_time(modified))
            .with_style(styles::SUBHEADLINE)
            .with_color(secondary)
            .centered_on(name_x, name_cy + 18.0)
            .render(canvas);
    }
}

/// Where a folder card's pictures go: all of the card for one, two side by
/// side, or one large on the left with two stacked on the right.
fn folder_mosaic(mosaic: Rect, count: usize) -> Vec<Rect> {
    const GAP: f32 = 2.0;
    let large_w = (mosaic.width() * 0.64).round();
    let right = Rect::from_ltrb(
        mosaic.left + large_w + GAP,
        mosaic.top,
        mosaic.right,
        mosaic.bottom,
    );
    let large = Rect::from_ltrb(
        mosaic.left,
        mosaic.top,
        mosaic.left + large_w,
        mosaic.bottom,
    );
    match count {
        0 => Vec::new(),
        1 => vec![mosaic],
        2 => vec![large, right],
        _ => {
            let half = (mosaic.height() - GAP) / 2.0;
            vec![
                large,
                Rect::from_ltrb(right.left, right.top, right.right, right.top + half),
                Rect::from_ltrb(right.left, right.bottom - half, right.right, right.bottom),
            ]
        }
    }
}

/// The part of `image` that fills `tile` without distorting: its centre, cut
/// to the tile's proportions.
fn cover_crop(image: &otto_kit::skia::Image, tile: Rect) -> Rect {
    let (w, h) = (image.width() as f32, image.height() as f32);
    let tile_aspect = tile.width() / tile.height().max(1.0);
    if w / h.max(1.0) > tile_aspect {
        let crop = h * tile_aspect;
        Rect::from_xywh((w - crop) / 2.0, 0.0, crop, h)
    } else {
        let crop = w / tile_aspect;
        Rect::from_xywh(0.0, (h - crop) / 2.0, w, crop)
    }
}

/// A tile for something that is not a picture: its icon, or a thumbnail
/// fitted rather than cropped, over its name.
fn draw_photo_card(
    canvas: &Canvas,
    theme: &Theme,
    entry: &Entry,
    tile: Rect,
    thumb: Option<&otto_kit::skia::Image>,
    cut: bool,
) {
    let edge = (tile.width().min(tile.height()) * 0.42).min(DEFAULT_GRID_ICON * 1.5);
    let icon = Rect::from_xywh(
        tile.center_x() - edge / 2.0,
        tile.center_y() - edge / 2.0 - 10.0,
        edge,
        edge,
    );
    match thumb {
        Some(image) => draw_thumbnail(canvas, image, icon, cut),
        None => {
            let chain = entry.icon_chain();
            let refs: Vec<&str> = chain.iter().map(String::as_str).collect();
            if let Some(image) =
                icons::cached_icon_chain_at(&refs, device_px(canvas, edge), icons::FULL_COLOUR_SIZE)
            {
                let mut paint = Paint::default();
                if cut {
                    paint.set_alpha(110);
                }
                icons::draw_icon(canvas, &image, icon, &paint);
            }
        }
    }
    if entry.is_symlink {
        draw_link_badge(canvas, icon, cut);
    }
    let style = styles::SUBHEADLINE;
    let name = ellipsize(&style.font(), &entry.name, tile.width() - 16.0);
    Label::new(name)
        .with_style(style)
        .with_color(if cut {
            dim_color(theme.text_secondary)
        } else {
            theme.text_secondary
        })
        .centered_at(tile.center_x(), icon.bottom + 16.0)
        .render(canvas);
}

/// The hover caption: the file's name on a shade rising from the foot of the
/// picture, dark enough to read over a white sky.
fn draw_photo_caption(canvas: &Canvas, entry: &Entry, tile: Rect) {
    const SHADE_H: f32 = 44.0;
    let shade = Rect::from_ltrb(
        tile.left,
        (tile.bottom - SHADE_H).max(tile.top),
        tile.right,
        tile.bottom,
    );
    let colors = [Color::from_argb(0, 0, 0, 0), Color::from_argb(150, 0, 0, 0)];
    if let Some(shader) = otto_kit::skia::gradient_shader::linear(
        (
            Point::new(shade.left, shade.top),
            Point::new(shade.left, shade.bottom),
        ),
        &colors[..],
        None,
        otto_kit::skia::TileMode::Clamp,
        None,
        None,
    ) {
        let mut paint = Paint::default();
        paint.set_shader(shader);
        canvas.draw_rect(shade, &paint);
    }
    let style = styles::SUBHEADLINE_EMPHASIZED;
    let name = ellipsize(&style.font(), &entry.name, tile.width() - 16.0);
    Label::new(name)
        .with_style(style)
        .with_color(Color::WHITE)
        .centered_on(tile.left + 8.0, tile.bottom - 12.0)
        .render(canvas);
}

/// A selected tile's rings: the accent around the edge, and a white line
/// inside it so the accent reads against a picture of the same colour.
fn draw_photo_selection(canvas: &Canvas, theme: &Theme, tile: Rect, radius: f32) {
    let accent = accent(theme);
    let mut ring = Paint::default();
    ring.set_anti_alias(true);
    ring.set_style(otto_kit::skia::paint::Style::Stroke);

    ring.set_stroke_width(3.0);
    ring.set_color(accent);
    canvas.draw_rrect(
        RRect::new_rect_xy(tile.with_inset((1.5, 1.5)), radius, radius),
        &ring,
    );
    ring.set_stroke_width(1.5);
    ring.set_color(Color::WHITE);
    let inner = (radius - 3.0).max(0.0);
    canvas.draw_rrect(
        RRect::new_rect_xy(tile.with_inset((3.75, 3.75)), inner, inner),
        &ring,
    );
}

/// The name of the directory an entry sits in — the grid's substitute for a
/// path bar in a listing whose entries have no common parent.
fn containing_folder(entry: &Entry) -> Option<&str> {
    entry.path.parent()?.file_name()?.to_str()
}

/// The day headings over a sectioned grid.
///
/// A heading whose own tiles are being scrolled through is **pinned to the top
/// of the band** rather than allowed to leave with them, so there is always a
/// heading saying what you are looking at. It is released as the next section's
/// heading arrives, pushed up by it rather than sliding under it — which is
/// what makes the transition read as one list rather than as a jump.
fn draw_grid_headers(
    canvas: &Canvas,
    theme: &Theme,
    area: Rect,
    sections: &GridSections,
    scroll: f32,
    band: Rect,
) {
    let headers = grid_section_headers(area, sections, scroll);
    for (index, (rect, text)) in headers.iter().enumerate() {
        let next_top = headers.get(index + 1).map(|(r, _)| r.top);
        // This section is finished once the following heading has reached the
        // top of the band; until then, hold this one there.
        let stuck = rect.top.max(band.top);
        let top = match next_top {
            Some(next) if next <= stuck + GRID_HEADER_H => next - GRID_HEADER_H,
            _ => stuck,
        };
        if top + GRID_HEADER_H < band.top || top > band.bottom {
            continue;
        }
        let placed = Rect::from_xywh(rect.left, top, rect.width(), GRID_HEADER_H);
        // The heading sits on the file area's own ground so the tiles it is
        // holding still slide underneath it rather than showing through.
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_color(content_ground());
        canvas.draw_rect(placed, &paint);

        Label::new(text.as_str())
            .with_style(styles::HEADLINE)
            .with_color(theme.text_secondary)
            .centered_on(placed.left + 2.0, placed.center_y() + 3.0)
            .render(canvas);
    }
}

/// The rubber band: a wash of the accent over what it covers, with a hairline
/// edge so a band dragged out over a dark wallpaper still reads as a shape.
///
/// Drawn inside the grid's clip and after the cells, so it tints the icons it
/// has caught rather than hiding behind them.
pub fn draw_marquee(canvas: &Canvas, theme: &Theme, band: Rect) {
    let accent = accent(theme);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(accent.with_a(40));
    canvas.draw_rrect(RRect::new_rect_xy(band, 2.0, 2.0), &paint);

    paint.set_color(accent.with_a(140));
    paint.set_style(otto_kit::skia::paint::Style::Stroke);
    paint.set_stroke_width(1.0);
    canvas.draw_rrect(
        RRect::new_rect_xy(band.with_inset((0.5, 0.5)), 2.0, 2.0),
        &paint,
    );
}

/// One grid cell: icon over a centred, wrapped-to-two-lines name.
///
/// `renaming` suppresses the caption — and the pill behind it — while the
/// host's text field sits over it, the way a list row does.
pub fn draw_grid_cell(
    canvas: &Canvas,
    theme: &Theme,
    entry: &Entry,
    cell: Rect,
    selected: bool,
    renaming: bool,
    thumb: Option<&otto_kit::skia::Image>,
) {
    draw_grid_cell_with(canvas, theme, entry, cell, selected, renaming, thumb, None)
}

/// [`draw_grid_cell`] with a second line under the caption, naming the folder
/// the file is in.
///
/// The Recent place is a listing with no path bar and no single parent, so
/// without this a tile says what a file is called and nothing about where it
/// came from. Drawn quieter than the caption: it identifies, it does not
/// compete.
#[allow(clippy::too_many_arguments)]
pub fn draw_grid_cell_with(
    canvas: &Canvas,
    theme: &Theme,
    entry: &Entry,
    cell: Rect,
    selected: bool,
    renaming: bool,
    thumb: Option<&otto_kit::skia::Image>,
    subline: Option<&str>,
) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    let icon_top = cell.top + 8.0;
    let icon = grid_icon();

    if selected {
        // The highlight hugs the icon, not the cell — a cell-wide wash reads as
        // a block of colour rather than as one picked-out file.
        paint.set_color(theme.material_selection_focused);
        paint.set_alpha(60);
        canvas.draw_rrect(
            RRect::new_rect_xy(grid_icon_highlight_rect(cell, icon_top), 8.0, 8.0),
            &paint,
        );
    }

    let box_rect = Rect::from_xywh(cell.center_x() - icon / 2.0, icon_top, icon, icon);
    draw_grid_icon(canvas, entry, box_rect, thumb);
    draw_grid_caption(
        canvas,
        theme,
        &entry.name,
        cell,
        selected,
        renaming,
        subline,
    );
}

/// A grid cell's picture in `box_rect`: the thumbnail when there is one, the
/// file's icon otherwise.
fn draw_grid_icon(
    canvas: &Canvas,
    entry: &Entry,
    box_rect: Rect,
    thumb: Option<&otto_kit::skia::Image>,
) {
    // Window icons get a restrained contact shadow; wallpaper needs the
    // stronger, configurable desk treatment.
    if !is_desk() {
        begin_icon_contact_shadow(canvas, box_rect, false, (1.5, 1.3, 80));
        draw_grid_icon_face(canvas, entry, box_rect, thumb);
        if entry.is_symlink {
            draw_link_badge(canvas, box_rect, false);
        }
        canvas.restore();
        return;
    }
    let shade = desk_shade();
    let shadows = [shade.soft, shade.contact];
    let grow = box_rect.width() / DEFAULT_GRID_ICON;
    let filters = shadows
        .iter()
        .map(|shadow| {
            otto_kit::skia::image_filters::drop_shadow_only(
                (0.0, shadow.drop * grow),
                (shadow.blur * grow, shadow.blur * grow),
                Color::from_argb(shadow.alpha, 0, 0, 0),
                None,
                None,
                None,
            )
        })
        // `None` is the icon itself, merged over its shadows.
        .chain(std::iter::once(None));
    let reach = shadows
        .iter()
        .map(|shadow| (shadow.blur * 3.0 + shadow.drop) * grow)
        .fold(0.0, f32::max);
    let mut layer = Paint::default();
    layer.set_image_filter(otto_kit::skia::image_filters::merge(filters, None));
    canvas.save_layer(
        &otto_kit::skia::canvas::SaveLayerRec::default()
            .bounds(&box_rect.with_outset((reach, reach)))
            .paint(&layer),
    );
    draw_grid_icon_face(canvas, entry, box_rect, thumb);
    if entry.is_symlink {
        draw_link_badge(canvas, box_rect, false);
    }
    canvas.restore();
}

/// One black shadow a grid icon casts, lit from straight above.
///
/// The desk's are measured for an icon of [`DEFAULT_GRID_ICON`] points and
/// scaled with its icon size when drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconShadow {
    /// Blur sigma, in points.
    pub blur: f32,
    /// How far the shadow falls below the icon, in points.
    pub drop: f32,
    /// Opacity, out of 255.
    pub alpha: u8,
}

/// How the desk shades its icons and captions, from `[desk.shadow]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeskShade {
    /// The tight shadow right under each icon.
    pub contact: IconShadow,
    /// The wider soft shadow under the contact one.
    pub soft: IconShadow,
    /// The tight caption halo: how far it reaches past each stroke before it
    /// is blurred, in points, its blur sigma and its opacity out of 255.
    pub label_spread: f32,
    pub label_blur: f32,
    pub label_alpha: u8,
    /// The wide caption halo around the words: blur sigma and opacity.
    pub label_soft_blur: f32,
    pub label_soft_alpha: u8,
}

/// The desk's shading where `[desk.shadow]` sets nothing.
///
/// The contact shadow is the pane's, a little firmer, under a soft one held
/// close, which separates the icon from a wallpaper as bright as it is.
/// Dropped further and the icon reads as floating; lighter and a white page
/// on white surf loses its outline. The caption's tight halo, past a spread
/// of about 0.6 points, fills the counters of small letters and reads as a
/// smudge.
pub const DEFAULT_DESK_SHADE: DeskShade = DeskShade {
    contact: IconShadow {
        blur: 0.8,
        drop: 1.2,
        alpha: 82,
    },
    soft: IconShadow {
        blur: 2.3,
        drop: 1.3,
        alpha: 48,
    },
    label_spread: 0.6,
    label_blur: 1.0,
    label_alpha: 166,
    label_soft_blur: 3.0,
    label_soft_alpha: 107,
};

static DESK_SHADE: std::sync::RwLock<DeskShade> = std::sync::RwLock::new(DEFAULT_DESK_SHADE);

/// Set the desk's shading — see [`DeskShade`].
pub fn set_desk_shade(shade: DeskShade) {
    if let Ok(mut current) = DESK_SHADE.write() {
        *current = shade;
    }
}

/// The desk's shading as last set.
fn desk_shade() -> DeskShade {
    DESK_SHADE.read().map(|s| *s).unwrap_or(DEFAULT_DESK_SHADE)
}

fn draw_grid_icon_face(
    canvas: &Canvas,
    entry: &Entry,
    box_rect: Rect,
    thumb: Option<&otto_kit::skia::Image>,
) {
    if let Some(image) = thumb {
        draw_thumbnail(canvas, image, box_rect, false);
    } else {
        let chain = entry.icon_chain();
        let refs: Vec<&str> = chain.iter().map(String::as_str).collect();
        if let Some(image) = icons::cached_icon_chain_at(
            &refs,
            device_px(canvas, box_rect.width()),
            icons::FULL_COLOUR_SIZE,
        ) {
            icons::draw_icon(canvas, &image, box_rect, &Paint::default());
        }
    }
}

/// A grid cell's caption, `name` on up to two lines under the icon, with
/// its pill behind it when `selected`, and `subline` under it.
fn draw_grid_caption(
    canvas: &Canvas,
    theme: &Theme,
    name: &str,
    cell: Rect,
    selected: bool,
    renaming: bool,
    subline: Option<&str>,
) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    // The optical centre of the caption's first line, not its top: that is what
    // `Label::centered_at` wants, and the pill is measured off the same point.
    let label_center_y = cell.top + 8.0 + grid_icon() + GRID_LABEL_GAP;

    // Two lines at most, the second elided — a long name must not push the
    // grid out of alignment.
    // A cell with a folder line under it gets **one** line of name, elided.
    // The cell is a fixed height, and a name that wrapped to two lines would
    // push the folder past the bottom of it and under the next section's
    // heading. In a listing sorted by date the folder is the more useful of
    // the two anyway — the tail of a long file name is what can go.
    let (first, second) = match subline {
        Some(_) => (
            otto_kit::typography::ellipsize_chars(name, grid_label_chars(cell)),
            String::new(),
        ),
        None => split_label(name, grid_label_chars(cell)),
    };
    // The desk's ground is the wallpaper, which follows no colour scheme, so
    // its captions are white over a soft shadow whatever the theme: legible
    // over a dark picture and a light one alike.
    let on_wallpaper = is_desk() && !selected;
    let text_color = if selected || on_wallpaper {
        Color::WHITE
    } else {
        theme.text_primary
    };

    if selected && !renaming {
        let font = grid_label_style().font();
        let text_w = font
            .measure_str(&first, None)
            .0
            .max(font.measure_str(&second, None).0);
        let width = (text_w + 12.0).min(cell.width() - 4.0);
        let lines = if second.is_empty() {
            0.0
        } else {
            GRID_LABEL_LINE
        };
        let height = lines + GRID_LABEL_INSET * 2.0;
        paint.set_color(theme.material_selection_focused);
        paint.set_alpha(255);
        canvas.draw_rrect(
            RRect::new_rect_xy(
                Rect::from_xywh(
                    cell.center_x() - width / 2.0,
                    label_center_y - GRID_LABEL_INSET,
                    width,
                    height,
                ),
                5.0,
                5.0,
            ),
            &paint,
        );
    }

    let shadowed = on_wallpaper && !renaming;
    if shadowed {
        let bounds = Rect::from_xywh(
            cell.left,
            label_center_y - GRID_LABEL_LINE,
            cell.width(),
            GRID_LABEL_LINE * 3.0,
        );
        let mut layer = Paint::default();
        layer.set_image_filter(caption_halo());
        canvas.save_layer(
            &otto_kit::skia::canvas::SaveLayerRec::default()
                .bounds(&bounds)
                .paint(&layer),
        );
    }
    for (line, offset) in [(first.as_str(), 0.0), (second.as_str(), GRID_LABEL_LINE)] {
        if renaming || line.is_empty() {
            continue;
        }
        Label::new(line)
            .with_style(grid_label_style())
            .with_color(text_color)
            .centered_at(cell.center_x(), label_center_y + offset)
            .render(canvas);
    }
    if shadowed {
        canvas.restore();
    }

    if let Some(folder) = subline.filter(|_| !renaming) {
        // Under whichever caption line was the last one drawn, so a name that
        // wrapped to two lines does not have the folder printed over it.
        let used = if second.is_empty() {
            0.0
        } else {
            GRID_LABEL_LINE
        };
        Label::new(folder)
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_tertiary)
            .centered_at(cell.center_x(), label_center_y + used + GRID_LABEL_LINE)
            .render(canvas);
    }
}

/// The dark halo behind a desk caption's white text, as an image filter that
/// draws the text over it.
///
/// Two layers, set by [`DeskShade`]: a tight one, the glyphs thickened and
/// lightly blurred, that outlines every stroke so the text holds on white
/// surf or pale sand; and a wide soft one that darkens the ground around the
/// words. On a dark wallpaper both disappear into it.
fn caption_halo() -> Option<otto_kit::skia::ImageFilter> {
    use otto_kit::skia::image_filters;

    let shade = desk_shade();
    let spread = shade.label_spread;
    let tight = image_filters::drop_shadow_only(
        (0.0, 0.5),
        (shade.label_blur, shade.label_blur),
        Color::from_argb(shade.label_alpha, 0, 0, 0),
        None,
        image_filters::dilate((spread, spread), None, None),
        None,
    );
    let wide = image_filters::drop_shadow_only(
        (0.0, 1.0),
        (shade.label_soft_blur, shade.label_soft_blur),
        Color::from_argb(shade.label_soft_alpha, 0, 0, 0),
        None,
        None,
        None,
    );
    // `None` is the caption itself, merged over its halo.
    image_filters::merge([wide, tight, None], None)
}

/// Split a name across at most two lines of `per_line` characters, eliding the
/// tail. Character-count based rather than measured — good enough for a fixed
/// cell, and it keeps this callable without a font.
///
/// The first line breaks at the last space that fits, or after the last
/// hyphen or underscore, so words stay whole. A name with nowhere to break
/// in its first line is cut where the line ends.
fn split_label(name: &str, per_line: usize) -> (String, String) {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= per_line {
        return (name.to_string(), String::new());
    }
    // Where the second line starts, and where the first one ends: a space
    // is dropped at the break, a hyphen or underscore stays on the first
    // line. Never at the very start, which would leave the first line empty.
    let (end, start) = (1..=per_line)
        .rev()
        .find_map(|at| match chars.get(at) {
            Some(' ') => Some((at, at + 1)),
            _ if matches!(chars[at - 1], '-' | '_') => Some((at, at)),
            _ => None,
        })
        .unwrap_or((per_line, per_line));
    let first: String = chars[..end]
        .iter()
        .collect::<String>()
        .trim_end()
        .to_string();
    let rest = &chars[start..];
    if rest.len() <= per_line {
        return (first, rest.iter().collect());
    }
    let second: String = rest[..per_line.saturating_sub(1)].iter().collect();
    (first, format!("{second}…"))
}

/// Truncate `text` with a trailing ellipsis so it measures no wider than
/// `max_width` under `font` — a long file name must stop before it runs into
/// the next column rather than drawing straight through it.
///
/// The toolkit's, re-exported: the preview panel crops archive listings by the
/// same rule, and two implementations of "how wide is too wide" would
/// eventually disagree.
pub use otto_kit::typography::ellipsize;

/// The width the Name column needs to show every given name in full — what a
/// double-click on the Name/Size divider fits it to, the way Finder does.
pub fn widest_name(names: impl Iterator<Item = impl AsRef<str>>) -> f32 {
    let font = styles::BODY_EMPHASIZED.font();
    names.fold(0.0f32, |max, name| {
        max.max(font.measure_str(name.as_ref(), None).0)
    })
}

/// The shared Miller pane width that fits `longest_name` without truncating
/// — a double-click on a pane's right edge, the way the Name/Size divider
/// fits in list view. `has_dirs` reserves room for the disclosure chevron,
/// since it sits at the end of every directory row in the pane.
pub fn fit_miller_width(longest_name: f32, has_dirs: bool) -> f32 {
    let trailing = if has_dirs { 24.0 } else { 8.0 };
    let content = 14.0 + MILLER_ICON_SIZE + MILLER_ICON_GAP + longest_name + trailing + 12.0;
    content.clamp(MILLER_MIN_W, MILLER_MAX_W)
}

fn draw_column_strip(canvas: &Canvas, f: &Frame) {
    let theme = f.theme;
    let (size_x, kind_x, modified_x) = column_edges(f.width, f.list_columns);
    // Optical centre of the column strip, not a baseline.
    let cy = header_h() + COLUMNS_H / 2.0;

    for (key, x) in [
        (SortKey::Name, sidebar_w() + CONTENT_PAD),
        (SortKey::Size, size_x),
        (SortKey::Kind, kind_x),
        (SortKey::Modified, modified_x),
    ] {
        let active = f.sort == key;
        let label = f.column_label(key);
        let style = if active {
            SORTED_COLUMN_STYLE
        } else {
            styles::SUBHEADLINE_EMPHASIZED
        };
        Label::new(label)
            .with_style(style)
            .with_color(if active {
                theme.text_primary
            } else {
                theme.text_secondary
            })
            .centered_on(x, cy)
            .render(canvas);

        if active {
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            paint.set_color(theme.text_secondary);
            let label_w = style.font().measure_str(label, None).0;
            let cx = x + label_w + 8.0;
            let dir = if f.ascending { -1.0 } else { 1.0 };
            let mut builder = PathBuilder::new();
            builder.move_to(Point::new(cx - 3.5, cy - 2.0 * dir));
            builder.line_to(Point::new(cx + 3.5, cy - 2.0 * dir));
            builder.line_to(Point::new(cx, cy + 2.5 * dir));
            builder.close();
            canvas.draw_path(&builder.detach(), &paint);
        }
    }

    // The dividers a drag resizes the columns by, a hairline in the gap
    // before each column. None once the narrow-window spread is in charge:
    // those edges are not real widths and cannot be dragged.
    if let Some(dividers) = column_dividers(f.width, f.list_columns) {
        let mut line = Paint::default();
        line.set_anti_alias(false);
        line.set_color(theme.control_edge);
        line.set_stroke_width(1.0);
        for x in dividers {
            let x = x.round() - 0.5;
            canvas.draw_line(
                Point::new(x, cy - COLUMN_DIVIDER_H / 2.0),
                Point::new(x, cy + COLUMN_DIVIDER_H / 2.0),
                &line,
            );
        }
    }

    // The same light shadow the path bar casts, here cast down onto the rows
    // scrolling under the strip.
    draw_edge_shadow(canvas, sidebar_w(), f.width, header_h() + COLUMNS_H);

    let mut paint = Paint::default();
    paint.set_color(theme.fill_tertiary);
    paint.set_stroke_width(1.0);
    canvas.draw_line(
        Point::new(sidebar_w(), header_h() + COLUMNS_H),
        Point::new(f.width, header_h() + COLUMNS_H),
        &paint,
    );
}

fn draw_list(canvas: &Canvas, f: &Frame) {
    let theme = f.theme;
    let viewport = content_viewport(f.width, f.height, ViewMode::List);
    let depth = f.panes.len().saturating_sub(1);
    let Some(pane) = f.panes.last() else { return };

    canvas.save();
    canvas.clip_rect(viewport, ClipOp::Intersect, true);

    if let Some(error) = pane.error {
        draw_centered(canvas, viewport, error, theme.text_secondary);
        canvas.restore();
        return;
    }
    if pane.loading {
        draw_centered(
            canvas,
            viewport,
            otto_kit::t!("files-loading"),
            theme.text_tertiary,
        );
        canvas.restore();
        return;
    }
    if pane.entries.is_empty() {
        draw_centered(canvas, viewport, empty_message(f), theme.text_tertiary);
        canvas.restore();
        return;
    }

    let (size_x, kind_x, modified_x) = column_edges(f.width, f.list_columns);

    // Only rows the viewport is asking for are laid out or drawn — the cost of
    // a frame must not grow with the size of the directory, and measuring and
    // shaping the text of a row nobody can see is most of what that would buy.
    let strip = RowStrip::list(f.width, pane.entries.len(), pane.scroll);
    let band = pane.band(viewport);

    for index in strip.visible(band) {
        let entry = pane.entries[index];
        let rect = strip.rect(index);
        let selected = pane.is_selected(index);

        draw_row_background(
            canvas,
            theme,
            rect,
            selected,
            RunEnds::of_pane(pane, index),
            index,
        );
        if pane.cursor == Some(index) && !selected {
            draw_cursor_ring(canvas, theme, rect, 8.0);
        }

        let (text_color, detail_color) = row_colors(theme, selected);
        let cut = f.cut.contains(&entry.path);
        let centre = rect.center_y();

        draw_entry_icon(
            canvas,
            entry,
            rect.left + CONTENT_PAD,
            rect.center_y(),
            cut,
            f.thumbnail(entry),
        );

        if f.renaming != Some((depth, index)) {
            let name_x = rect.left + CONTENT_PAD + ICON_SIZE + 10.0;
            let name_font = styles::BODY_EMPHASIZED.font();
            let name = ellipsize(&name_font, &entry.name, size_x - 12.0 - name_x);
            Label::new(name)
                .with_style(styles::BODY_EMPHASIZED)
                .with_color(if cut {
                    dim_color(text_color)
                } else {
                    text_color
                })
                .centered_on(name_x, centre)
                .render(canvas);
        }

        let size_text = if entry.is_dir {
            "--".to_string()
        } else {
            entry.size.map(model::format_size).unwrap_or_default()
        };
        // The third column is the only one that can hold something long — a
        // Trash row's original location is a path — so it is cut to the gap
        // before the next column rather than drawn over it.
        let detail_font = styles::BODY_MEDIUM.font();
        let third = ellipsize(
            &detail_font,
            &f.third_column(entry),
            modified_x - kind_x - 12.0,
        );
        for (text, x) in [
            (size_text, size_x),
            (third, kind_x),
            (
                entry.modified.map(model::format_time).unwrap_or_default(),
                modified_x,
            ),
        ] {
            Label::new(&text)
                .with_style(styles::BODY_MEDIUM)
                .with_color(detail_color)
                .centered_on(x, centre)
                .render(canvas);
        }
    }

    canvas.restore();
    pane.draw_scrollbar(canvas, theme);
}

/// Where a selected row sits within its run of selected rows. Rows abut, so a
/// run has to be drawn as one shape: only its first row is rounded on top and
/// only its last is rounded on the bottom, and the rows between are square at
/// both ends. Rounding every row instead would draw a stack of separate pills
/// with pinched waists where they meet.
#[derive(Debug, Clone, Copy)]
pub struct RunEnds {
    pub first: bool,
    pub last: bool,
}

impl RunEnds {
    /// Read off the neighbours of `index`. A row at either end of the listing
    /// is an end of its run by definition.
    pub fn of_pane(pane: &PaneData<'_>, index: usize) -> Self {
        Self {
            first: index == 0 || !pane.is_selected(index - 1),
            last: !pane.is_selected(index + 1),
        }
    }
}

/// One row's share of a selection run, inset horizontally by `inset`.
pub fn draw_selection_run(canvas: &Canvas, rect: Rect, color: Color, inset: f32, ends: RunEnds) {
    const R: f32 = 6.0;
    let top = if ends.first { R } else { 0.0 };
    let bottom = if ends.last { R } else { 0.0 };
    let radii = [
        Point::new(top, top),
        Point::new(top, top),
        Point::new(bottom, bottom),
        Point::new(bottom, bottom),
    ];
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    canvas.draw_rrect(
        RRect::new_rect_radii(
            Rect::from_ltrb(rect.left + inset, rect.top, rect.right - inset, rect.bottom),
            &radii,
        ),
        &paint,
    );
}

fn draw_row_background(
    canvas: &Canvas,
    theme: &Theme,
    rect: Rect,
    selected: bool,
    ends: RunEnds,
    index: usize,
) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    if selected {
        // Full row height: the highlight of one row meets the next with no
        // gap, so a run of selected rows reads as one block.
        draw_selection_run(canvas, rect, theme.material_selection_focused, 8.0, ends);
    } else if index % 2 == 1 {
        // A faint stripe is what makes a wide row scannable across to the date.
        // The theme colour is already the right weight — raising its alpha here
        // would make a banded grey list rather than a hint.
        paint.set_color(theme.fill_quaternary);
        canvas.draw_rect(rect, &paint);
    }
}

/// The opaque ground everything right of the sidebar sits on: white in light
/// mode, near-black in dark.
///
/// Not taken from the theme's materials, which are all translucent by design
/// for the compositor's blur path. This surface deliberately is not.
pub fn content_ground() -> Color {
    if matches!(current_color_scheme(), ColorScheme::Dark) {
        Color::from_argb(0xFF, 0x1C, 0x1C, 0x1E)
    } else {
        Color::WHITE
    }
}

/// Styling for an in-place rename's text field.
///
/// [`TextInputStyle::with_theme`]'s default background is a near-transparent
/// fill meant for fields that float over a material — barely visible against
/// a row that already sits on [`content_ground`]. A rename field wants to
/// read as solid paper, the way Finder's does, with the focus ring alone
/// marking it editable.
pub fn rename_field_style(theme: Theme) -> TextInputStyle {
    let mut style = TextInputStyle::with_theme(theme);
    style.background = content_ground();
    style
}

/// The picker's name field. The row underneath draws the box and its border,
/// so the input itself paints no ground of its own — two rounded rects on
/// top of each other, one of them a hair off, is exactly the sort of seam a
/// dialog gets judged on.
pub fn save_field_style(theme: Theme) -> TextInputStyle {
    let mut style = TextInputStyle::with_theme(theme);
    style.background = Color::TRANSPARENT;
    style
}

/// The path entry's field. Like the save field, the box is drawn by the
/// header underneath, so the input paints no ground of its own.
/// The palette's field: bare, like the location bar's, and a size up — it is
/// the thing being looked at while the panel is open.
pub fn palette_field_style(theme: Theme) -> TextInputStyle {
    let mut style = TextInputStyle::with_theme(theme);
    style.background = Color::TRANSPARENT;
    // No ring: the card is the focus, and a box drawn inside a box that is
    // already the only thing taking keys says nothing.
    style.focus_ring_width = 0.0;
    style.horizontal_padding = 0.0;
    style.text_style = PALETTE_FIELD_TEXT;
    style
}

pub fn path_field_style(theme: Theme) -> TextInputStyle {
    let mut style = TextInputStyle::with_theme(theme);
    style.background = Color::TRANSPARENT;
    style
}

/// The search field. The recess is drawn by [`draw_search_band`] underneath,
/// so the input paints no ground of its own; it takes the strip's smaller
/// type, the same size the scope pills beside it use.
pub fn search_field_style(theme: Theme) -> TextInputStyle {
    let mut style = TextInputStyle::with_theme(theme);
    style.background = Color::TRANSPARENT;
    style.text_style = SEARCH_TEXT_STYLE;
    // The strip already rings the field in the accent while it holds the
    // caret. The input's own ring would draw a second one just inside it.
    style.focus_ring_width = 0.0;
    // The host translates the input to [`SEARCH_TEXT_INSET`], which is where
    // the placeholder is drawn too. Any padding on top of that would put the
    // caret to the left of the text it is supposed to be sitting in front of.
    style.horizontal_padding = 0.0;
    style
}

/// The header band: [`content_ground`] with a little alpha taken out of it.
/// Much more opaque than the sidebar — the title sits here and the file list
/// starts a hairline below, so the backdrop may only be hinted at.
/// The same colour, made opaque.
///
/// The panel materials are translucent because they are meant to sit over the
/// compositor's blur. An unfocused window has no blur behind it — see
/// `FilesWindow::on_app_ready` — and a translucent material over the bare desktop
/// is not a softer version of itself: it is the wallpaper showing through,
/// which drags the contrast of everything drawn on top down with it. Without
/// the blur the materials are filled in instead.
pub fn opaque(color: Color) -> Color {
    Color::from_argb(0xFF, color.r(), color.g(), color.b())
}

/// The material this window's chrome is made of, past the sidebar: the
/// header, the picker's action row and the confirmation card.
///
/// One value rather than one per panel: they meet along shared edges, and two
/// materials a few percent apart read as a seam between them rather than as a
/// deliberate difference. The sidebar is the exception, and a deliberate one
/// — see [`sidebar_material`].
pub fn panel_material() -> Color {
    if matches!(current_color_scheme(), ColorScheme::Dark) {
        Color::from_argb(0xF2, 0x1C, 0x1C, 0x1E)
    } else {
        Color::from_argb(0xF2, 0xFF, 0xFF, 0xFF)
    }
}

/// The sidebar's material: the toolkit's, the one the settings window's
/// sidebar is made of too.
///
/// Not [`panel_material`]. That is nearly opaque — the header carries the
/// title and sits a hairline above the listing, so the backdrop may only be
/// hinted at there — and over the sidebar it hid the frost entirely, leaving
/// a white column that read as part of the listing. The sidebar is meant to
/// be heavily tinted frost, distinctly not the content's ground.
pub fn sidebar_material() -> Color {
    if matches!(current_color_scheme(), ColorScheme::Dark) {
        Theme::dark_palette().material_sidebar
    } else {
        Theme::light_palette().material_sidebar
    }
}

/// The chrome's material on a compositor with no blur at all.
///
/// [`opaque`] of [`panel_material`] is the content's own white, which is right
/// for a moment — an unfocused window whose frost comes back on the next
/// click — and wrong for good: sidebar, header and listing merge into one
/// sheet. This is the toolkit's solid sidebar shade instead.
pub fn solid_panel_material() -> Color {
    let dark = matches!(current_color_scheme(), ColorScheme::Dark);
    let mut theme = if dark {
        Theme::dark_palette()
    } else {
        Theme::light_palette()
    };
    theme.with_solid_materials(dark).material_sidebar
}

pub fn row_colors(theme: &Theme, selected: bool) -> (Color, Color) {
    if selected {
        (Color::WHITE, Color::from_argb(200, 255, 255, 255))
    } else {
        (theme.text_primary, theme.text_secondary)
    }
}

fn draw_entry_icon(
    canvas: &Canvas,
    entry: &Entry,
    left: f32,
    center_y: f32,
    cut: bool,
    thumb: Option<&otto_kit::skia::Image>,
) {
    let box_rect = Rect::from_xywh(left, center_y - ICON_SIZE / 2.0, ICON_SIZE, ICON_SIZE);
    let chain = entry.icon_chain();
    draw_row_icon(
        canvas,
        &chain,
        box_rect,
        cut,
        entry.is_symlink,
        thumb,
        false,
    );
}

/// A row's icon in `box_rect`: the thumbnail when there is one, else the first
/// of `chain` the theme has, rasterised at device pixels. Links wear a badge.
/// The list and Miller columns both draw through here.
pub(crate) fn draw_row_icon(
    canvas: &Canvas,
    chain: &[String],
    box_rect: Rect,
    cut: bool,
    link: bool,
    thumb: Option<&otto_kit::skia::Image>,
    column: bool,
) {
    // Half a point up: centred on the row, an icon reads low beside the
    // name, whose capitals sit above the row's middle.
    let box_rect = box_rect.with_offset((0.0, -ROW_ICON_LIFT));
    let _ = column;
    begin_icon_contact_shadow(
        canvas,
        box_rect,
        cut,
        // List and column rows use the same crisp, visible treatment.
        (1.5, 0.9, 120),
    );
    if let Some(image) = thumb {
        draw_thumbnail(canvas, image, box_rect, cut);
    } else {
        draw_icon_face(canvas, chain, box_rect, cut);
    }
    if link {
        draw_link_badge(canvas, box_rect, cut);
    }
    canvas.restore();
}

/// How far a row's icon sits above the row's middle, to centre it on the
/// name's capitals.
const ROW_ICON_LIFT: f32 = 0.5;

/// A short, faint shadow grounds the artwork without a blurred halo.
fn begin_icon_contact_shadow(
    canvas: &Canvas,
    rect: Rect,
    cut: bool,
    (drop, blur, alpha): (f32, f32, u8),
) {
    let mut paint = Paint::default();
    paint.set_image_filter(otto_kit::skia::image_filters::drop_shadow(
        (0.0, drop),
        (blur, blur),
        Color::from_argb(if cut { alpha / 2 } else { alpha }, 0, 0, 0),
        None,
        None,
        None,
    ));
    canvas.save_layer(
        &otto_kit::skia::canvas::SaveLayerRec::default()
            .bounds(&rect.with_outset((drop + blur * 3.0, drop + blur * 3.0)))
            .paint(&paint),
    );
}

fn draw_icon_face(canvas: &Canvas, chain: &[String], box_rect: Rect, cut: bool) {
    let refs: Vec<&str> = chain.iter().map(String::as_str).collect();
    if let Some(image) = icons::cached_icon_chain_at(
        &refs,
        device_px(canvas, box_rect.width()),
        icons::FULL_COLOUR_SIZE,
    ) {
        let dst = box_rect;
        let mut paint = Paint::default();
        if cut {
            // A cut entry is still there — it does not move until the paste —
            // so it is dimmed rather than hidden.
            paint.set_alpha(110);
        }
        icons::draw_icon(canvas, &image, dst, &paint);
    }
}

/// The freedesktop emblem a symbolic link wears, from the icon theme.
const LINK_EMBLEM: &str = "emblem-symbolic-link";

/// The mark a symbolic link wears in the icon's bottom-left corner: the icon
/// theme's [`LINK_EMBLEM`], so a link looks the way the rest of the desktop
/// marks one. A theme without it gets [`draw_link_badge_card`] instead.
///
/// Sized off the icon it sits on, so the 20pt list icon and a large desk icon
/// carry the same mark at their own scale, but never so small it stops
/// reading as one. A cut link is dimmed with its icon.
pub(crate) fn draw_link_badge(canvas: &Canvas, icon: Rect, cut: bool) {
    let side = (icon.width().min(icon.height()) * 0.36).max(8.0);
    let corner = Rect::from_xywh(icon.left, icon.bottom - side, side, side);
    // Looked up at the badge's own size: themes draw emblems for small sizes
    // (MacTahoe has only 16 and 22), and rasterised at device pixels so a
    // vector emblem stays sharp on a scaled output.
    let emblem = icons::cached_icon_chain_at(&[LINK_EMBLEM], device_px(canvas, side), side as i32);
    match emblem {
        Some(image) => {
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            if cut {
                paint.set_alpha(110);
            }
            icons::draw_icon(canvas, &image, corner, &paint);
        }
        None => draw_link_badge_card(canvas, corner, cut),
    }
}

/// A curved arrow on a small white card filling `card`, the way an alias has
/// always looked: the link badge for an icon theme with no link emblem.
fn draw_link_badge_card(canvas: &Canvas, card: Rect, cut: bool) {
    let side = card.width();
    let radius = side * 0.22;
    let fade = if cut { 0.45 } else { 1.0 };
    let alpha = |a: f32| (a * fade) as u8;

    let mut fill = Paint::default();
    fill.set_anti_alias(true);
    fill.set_color(Color::from_argb(alpha(250.0), 255, 255, 255));
    canvas.draw_rrect(RRect::new_rect_xy(card, radius, radius), &fill);

    // The card's own edge, so it does not melt into a white icon behind it.
    let mut edge = Paint::default();
    edge.set_anti_alias(true);
    edge.set_style(otto_kit::skia::paint::Style::Stroke);
    edge.set_stroke_width((side * 0.035).max(0.75));
    edge.set_color(Color::from_argb(alpha(70.0), 0, 0, 0));
    canvas.draw_rrect(RRect::new_rect_xy(card, radius, radius), &edge);

    // The arrow: a shaft that rises from the bottom-left and curves over to
    // the right, ending in an open head pointing up and right.
    let mut ink = Paint::default();
    ink.set_anti_alias(true);
    ink.set_style(otto_kit::skia::paint::Style::Stroke);
    ink.set_stroke_width((side * 0.13).max(1.1));
    ink.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    ink.set_stroke_join(otto_kit::skia::paint::Join::Round);
    ink.set_color(Color::from_argb(alpha(235.0), 0, 0, 0));

    let at = |x: f32, y: f32| Point::new(card.left + side * x, card.top + side * y);
    let tip = at(0.74, 0.28);
    let mut shaft = PathBuilder::new();
    shaft.move_to(at(0.30, 0.76));
    shaft.quad_to(at(0.30, 0.34), tip);
    canvas.draw_path(&shaft.detach(), &ink);

    let mut head = PathBuilder::new();
    head.move_to(at(0.50, 0.24));
    head.line_to(tip);
    head.line_to(at(0.64, 0.50));
    canvas.draw_path(&head.detach(), &ink);
}

/// A thumbnail, fitted into the box an icon would have had, with rounded
/// corners.
///
/// Fitted rather than filled: a thumbnail is the file, and cropping it to a
/// square would be showing the user the middle of their photograph and calling
/// it the photograph. The picture keeps its own proportions and is centred in
/// the box, so a panorama and a portrait both sit in the middle of the space
/// the icons around them fill.
///
/// The hairline matters more than it looks. A photograph with a white sky and
/// no border does not end anywhere — it bleeds into the window and stops
/// reading as an object in a grid — and one drawn hard against a dark
/// background reads as a hole. A single low-contrast edge is enough to close
/// it, and is cheaper than the drop shadow the same problem is usually solved
/// with.
pub(crate) fn draw_thumbnail(
    canvas: &Canvas,
    image: &otto_kit::skia::Image,
    box_rect: Rect,
    cut: bool,
) {
    let (w, h) = (image.width() as f32, image.height() as f32);
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    // Never enlarged past its own pixels: a 32-pixel favicon blown up to fill
    // a grid cell is a blurry square where a crisp icon would have been.
    let scale = (box_rect.width() / w).min(box_rect.height() / h).min(1.0);
    let (dst_w, dst_h) = (w * scale, h * scale);
    let dst = Rect::from_xywh(
        box_rect.center_x() - dst_w / 2.0,
        // Centred both ways, so a wide picture sits in the middle of the
        // icon's square and keeps an even gap to the caption below.
        box_rect.center_y() - dst_h / 2.0,
        dst_w,
        dst_h,
    );

    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    if cut {
        // Dimmed exactly as the icon it stands in for would be.
        paint.set_alpha(110);
    }
    let radius = thumbnail_radius(dst);
    canvas.save();
    canvas.clip_rrect(
        RRect::new_rect_xy(dst, radius, radius),
        ClipOp::Intersect,
        true,
    );
    canvas.draw_image_rect_with_sampling_options(
        image,
        None,
        dst,
        otto_kit::skia::sampling_options::SamplingOptions::from(
            otto_kit::skia::sampling_options::CubicResampler::mitchell(),
        ),
        &paint,
    );
    canvas.restore();

    draw_picture_edge(canvas, dst, radius, cut);
}

/// The hairline around a picture — see [`otto_kit::preview::draw_picture_edge`],
/// which every picture the browser draws wears.
pub(crate) fn draw_picture_edge(canvas: &Canvas, rect: Rect, radius: f32, cut: bool) {
    otto_kit::preview::draw_picture_edge(canvas, rect, radius, cut);
}

/// The corner radius of a thumbnail drawn into `dst`: a fixed share of its
/// shorter side, so a list-row thumbnail and a large grid preview look like
/// the same rounded card at different sizes.
fn thumbnail_radius(dst: Rect) -> f32 {
    (dst.width().min(dst.height()) * 0.08).clamp(2.0, 10.0)
}

/// The keyboard cursor when it is not itself part of the selection.
pub fn draw_cursor_ring(canvas: &Canvas, theme: &Theme, rect: Rect, inset: f32) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(otto_kit::skia::paint::Style::Stroke);
    paint.set_stroke_width(1.5);
    paint.set_color(theme.material_selection_focused);
    canvas.draw_rrect(
        RRect::new_rect_xy(
            Rect::from_ltrb(
                rect.left + inset,
                rect.top + 1.0,
                rect.right - inset,
                rect.bottom - 1.0,
            ),
            6.0,
            6.0,
        ),
        &paint,
    );
}

/// Half-strength, for entries marked by a pending cut.
pub fn dim_color(color: Color) -> Color {
    Color::from_argb(color.a() / 2, color.r(), color.g(), color.b())
}

fn draw_centered(canvas: &Canvas, area: Rect, text: &str, color: Color) {
    Label::new(text)
        .with_style(styles::BODY)
        .with_color(color)
        .centered_at(area.center_x(), area.center_y())
        .render(canvas);
}

// ---------------------------------------------------------------------------
// Get Info modal
// ---------------------------------------------------------------------------

/// The Get Info panel's size, in logical points. It is a window in its own
/// right, so this is the size that window is created at — and it does not
/// resize: the layout inside it is fixed.
pub const INFO_W: f32 = 380.0;
/// Tall enough for every detail row a symlink can produce *above* the
/// permissions rule, which is fixed to the bottom of the panel. The rows are
/// body text now and step 23 points, so a window sized for the old caption
/// text ran the last of them into the section header.
pub const INFO_H: f32 = 520.0;

/// The strip the panel is dragged by: its top edge, beside the close dot.
///
/// It carries no title and draws nothing of its own — the icon and the name
/// below it already say what the panel is about — so this is a hit target,
/// not a titlebar. Everything below it is content, and dragging from there
/// would fight the permission checkboxes.
pub fn info_titlebar_rect(sheet: Rect) -> Rect {
    Rect::from_ltrb(sheet.left, sheet.top, sheet.right, sheet.top + 40.0)
}

/// The red close dot a sheet wears, with the × its window's own traffic
/// light reveals on hover.
fn draw_close_dot(canvas: &Canvas, close: Rect, hovered: bool) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(Color::from_argb(0xFF, 0xFF, 0x5F, 0x57));
    canvas.draw_circle(
        Point::new(close.center_x(), close.center_y()),
        close.width() / 2.0,
        &paint,
    );
    if hovered {
        let mut glyph = Paint::default();
        glyph.set_anti_alias(true);
        glyph.set_style(otto_kit::skia::paint::Style::Stroke);
        glyph.set_stroke_width((close.width() * 0.09).max(1.0));
        glyph.set_stroke_cap(otto_kit::skia::PaintCap::Round);
        glyph.set_color(Color::from_argb(0xB0, 0x00, 0x00, 0x00));
        let r = close.width() * 0.22;
        let (cx, cy) = (close.center_x(), close.center_y());
        canvas.draw_line((cx - r, cy - r), (cx + r, cy + r), &glyph);
        canvas.draw_line((cx + r, cy - r), (cx - r, cy + r), &glyph);
    }
}

/// A checkbox, ticked when `on`. The tick is drawn rather than themed.
fn draw_checkbox(canvas: &Canvas, box_rect: Rect, on: bool, theme: &Theme) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(if on {
        theme.material_selection_focused
    } else {
        theme.fill_tertiary
    });
    canvas.draw_rrect(RRect::new_rect_xy(box_rect, 4.0, 4.0), &paint);
    if on {
        paint.set_color(Color::WHITE);
        paint.set_style(otto_kit::skia::paint::Style::Stroke);
        paint.set_stroke_width(1.8);
        paint.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
        let mut builder = PathBuilder::new();
        builder.move_to(Point::new(box_rect.left + 3.5, box_rect.center_y()));
        builder.line_to(Point::new(box_rect.center_x() - 0.5, box_rect.bottom - 4.0));
        builder.line_to(Point::new(box_rect.right - 3.5, box_rect.top + 4.5));
        canvas.draw_path(&builder.detach(), &paint);
    }
}

/// The close button, top-left of the sheet, matching the window's own controls.
pub fn info_close_rect(sheet: Rect) -> Rect {
    Rect::from_xywh(sheet.left + 14.0, sheet.top + 14.0, 12.0, 12.0)
}

/// Where the permissions grid starts inside the sheet: the baseline of the
/// section, with the column headers above it and the rows below.
fn perm_origin(sheet: Rect) -> (f32, f32) {
    (sheet.left + 24.0, sheet.bottom - 118.0)
}

/// Narrowest the grid is ever drawn: the English metrics, which every wider
/// language grows from rather than being squeezed into.
const PERM_COL_W: f32 = 62.0;
const PERM_ROW_H: f32 = 26.0;
const PERM_BOX: f32 = 15.0;
/// Left edge of the first checkbox column, from the grid origin.
const PERM_COL_X: f32 = 96.0;
/// Drop from the origin to the first checkbox row. The column headers live in
/// the gap; without it they are drawn underneath the first row of boxes.
const PERM_ROWS_TOP: f32 = 14.0;
/// Clear space kept between a label and whatever is next to it, so a column
/// that only just fits still reads as two things rather than one.
const PERM_GAP: f32 = 10.0;

/// The widest field name in the Get Info panel, plus its clear space.
///
/// Every row is measured, not just the ones a particular file has, so the
/// values line up down the panel whether or not the file is a symlink.
fn info_label_width() -> f32 {
    let font = styles::BODY.font();
    [
        "files-info-where",
        "files-info-kind",
        "files-info-text",
        "files-info-modified",
        "files-info-created",
        "files-info-accessed",
        "files-info-owner",
        "files-info-links-to",
    ]
    .iter()
    .map(|key| font.measure_str(otto_kit::t!(key), None).0 + PERM_GAP)
    .fold(0.0f32, f32::max)
}

/// The grid's horizontal metrics for the language it is being drawn in: the
/// left edge of the first checkbox column, and the pitch between columns.
///
/// Measured rather than fixed. "Read" is half the width of the column it is
/// centred over; "Esecuzione" and "Выполнение" are wider than it, and a label
/// centred over a column narrower than itself reaches into its neighbours —
/// the header row stops reading as three headings over three columns and
/// starts reading as one run of text. The same for the row labels: "Everyone"
/// clears the 96pt gap easily, "Proprietario" less so.
///
/// Both are floors, never ceilings, so English is drawn exactly as it was
/// designed and only a language that needs more room gets it. The columns are
/// then hung off the panel's right margin rather than off the label column, so
/// they cannot run out of the sheet however wide the headers get — a checkbox
/// drawn outside the panel cannot be clicked.
fn perm_metrics(sheet: Rect) -> (f32, f32) {
    let widest = |font: &otto_kit::skia::Font, keys: [&str; 3]| {
        keys.iter()
            .map(|key| font.measure_str(otto_kit::t!(key), None).0)
            .fold(0.0f32, f32::max)
    };

    let labels = widest(
        &styles::BODY.font(),
        [
            "files-perm-owner",
            "files-perm-group",
            "files-perm-everyone",
        ],
    );
    let headers = widest(
        &styles::CALLOUT.font(),
        ["files-perm-read", "files-perm-write", "files-perm-exec"],
    );

    let label_gap = (labels + PERM_GAP).max(PERM_COL_X);
    let col_w = (headers + PERM_GAP).max(PERM_COL_W);

    // The group is hung off the right margin — the same edge the octal above
    // it ends on — rather than off the label column, so the grid lines up with
    // the panel instead of trailing away into empty space partway across it.
    // The left edge is the floor: a language whose row labels are wide enough
    // to reach it pushes the columns back out to the right, which costs the
    // symmetry but keeps the label readable.
    let last = sheet.right - 24.0 - PERM_BOX;
    let first = (last - 2.0 * col_w).max(sheet.left + 24.0 + label_gap);
    (first, col_w)
}

/// The checkbox rect for `who` (0 owner, 1 group, 2 other) and `what`
/// (0 read, 1 write, 2 execute).
pub fn perm_box_rect(sheet: Rect, who: usize, what: usize) -> Rect {
    let (_, oy) = perm_origin(sheet);
    let (first, col_w) = perm_metrics(sheet);
    Rect::from_xywh(
        first + what as f32 * col_w,
        oy + PERM_ROWS_TOP + who as f32 * PERM_ROW_H - PERM_BOX / 2.0 + 1.0,
        PERM_BOX,
        PERM_BOX,
    )
}

/// The permission cell under `(x, y)`, if any. Returns `(who, what)`.
pub fn perm_box_at(sheet: Rect, x: f32, y: f32) -> Option<(usize, usize)> {
    for who in 0..3 {
        for what in 0..3 {
            // A slightly generous target: a 15pt box is small for a pointer.
            if perm_box_rect(sheet, who, what)
                .with_outset((4.0, 4.0))
                .contains(Point::new(x, y))
            {
                return Some((who, what));
            }
        }
    }
    None
}

/// Draw the Peek panel over a dimmed window.
///
/// The panel is drawn into this window's own surface rather than into a
/// separate previewer's, which is what lets it grow out of the row the user
/// pressed Space on: [`peek_anchor`] is already in these coordinates.
/// The content itself comes from [`otto_kit::preview`], canvas-pure and shared
/// with every other file view.
///
/// `resting` is where the panel comes to rest. It is passed in rather than
/// computed here because it is not always the window's middle: a panel centred
/// on the display rests somewhere only the caller knows, and the drawing and
/// the surface it is drawn into must agree about it or the card is painted at
/// one size inside a surface of another.
/// Peek's close button: a round dot in the panel's top-*right*.
///
/// Right, not left, because it is not a titlebar control. The card has no
/// titlebar and no other controls to sit in a group with, and the browser's
/// own traffic lights are already down the window's left edge — a second dot
/// in the same corner would read as one of them.
pub fn peek_close_rect(panel: Rect) -> Rect {
    const D: f32 = 17.0;
    const INSET: f32 = 10.0;
    let strip = peek_titlebar_rect(panel);
    Rect::from_xywh(panel.right - INSET - D, strip.center_y() - D / 2.0, D, D)
}

/// The expand button, to the left of the close button.
pub fn peek_expand_rect(panel: Rect) -> Rect {
    const GAP: f32 = 8.0;
    let close = peek_close_rect(panel);
    Rect::from_xywh(
        close.left - GAP - close.width(),
        close.top,
        close.width(),
        close.height(),
    )
}

/// The panel's title strip: the file's name and the close button.
///
/// Chrome, not content. The preview is drawn below it, so a close button in
/// the corner is never sitting on top of the thing being previewed — which
/// is both hard to see against a busy image and easy to mis-click.
pub fn peek_titlebar_rect(panel: Rect) -> Rect {
    Rect::from_ltrb(
        panel.left,
        panel.top,
        panel.right,
        panel.top + otto_peek::session::TITLEBAR_H,
    )
}

/// The part of the title strip a drag takes hold of: everything but the
/// buttons at its right-hand end.
///
/// The strip rather than the whole card, for the same reason a window is
/// moved by its titlebar: the content is there to be read, scrolled and
/// zoomed, and a press on it means one of those. The buttons keep their own
/// generous outset, so the band a drag starts in stops short of them.
pub fn peek_grip_rect(panel: Rect) -> Rect {
    const CLEARANCE: f32 = 4.0;
    let strip = peek_titlebar_rect(panel);
    Rect::from_ltrb(
        strip.left,
        strip.top,
        (peek_expand_rect(panel).left - CLEARANCE).max(strip.left),
        strip.bottom,
    )
}

/// Paint the close button. Split out so the panel's own draw stays readable.
fn draw_peek_close(canvas: &Canvas, theme: &Theme, panel: Rect, hovered: bool, opacity: f32) {
    let close = peek_close_rect(panel);
    let centre = Point::new(close.center_x(), close.center_y());

    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    // A tint of the theme's own fill rather than the traffic lights' red:
    // this dismisses a preview, it does not close a window, and borrowing
    // the window-close colour would overstate it.
    paint.set_color(fade(
        if hovered {
            theme.fill_primary
        } else {
            theme.fill_secondary
        },
        opacity,
    ));
    canvas.draw_circle(centre, close.width() / 2.0, &paint);

    // The glyph is always drawn, unlike the traffic lights' reveal-on-hover:
    // a bare dot in a corner with no group around it does not say "close".
    let mut glyph = Paint::default();
    glyph.set_anti_alias(true);
    glyph.set_style(otto_kit::skia::paint::Style::Stroke);
    glyph.set_stroke_width(1.5);
    glyph.set_stroke_cap(otto_kit::skia::PaintCap::Round);
    glyph.set_color(fade(theme.text_secondary, opacity));
    let r = close.width() * 0.24;
    canvas.draw_line(
        (centre.x - r, centre.y - r),
        (centre.x + r, centre.y + r),
        &glyph,
    );
    canvas.draw_line(
        (centre.x + r, centre.y - r),
        (centre.x - r, centre.y + r),
        &glyph,
    );
}

/// The expand button: the same dot as close, with two diagonal arrows —
/// pointing out to fill the display, in to come back.
fn draw_peek_expand(
    canvas: &Canvas,
    theme: &Theme,
    panel: Rect,
    hovered: bool,
    expanded: bool,
    opacity: f32,
) {
    let button = peek_expand_rect(panel);
    let centre = Point::new(button.center_x(), button.center_y());

    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(fade(
        if hovered {
            theme.fill_primary
        } else {
            theme.fill_secondary
        },
        opacity,
    ));
    canvas.draw_circle(centre, button.width() / 2.0, &paint);

    let mut glyph = Paint::default();
    glyph.set_anti_alias(true);
    glyph.set_style(otto_kit::skia::paint::Style::Stroke);
    glyph.set_stroke_width(1.5);
    glyph.set_stroke_cap(otto_kit::skia::PaintCap::Round);
    glyph.set_stroke_join(otto_kit::skia::PaintJoin::Round);
    glyph.set_color(fade(theme.text_secondary, opacity));

    // Two arrows on the rising diagonal. The shaft runs from near the centre
    // to near the rim; the head sits at the outer end when expanding and at
    // the inner end when collapsing, so the same strokes say both things.
    let outer = button.width() * 0.28;
    let inner = button.width() * 0.06;
    let head = button.width() * 0.16;
    for sign in [-1.0f32, 1.0] {
        // Bottom-left arrow for sign = -1, top-right for sign = 1: x grows
        // with sign, y shrinks with it.
        let tip_out = Point::new(centre.x + sign * outer, centre.y - sign * outer);
        let tip_in = Point::new(centre.x + sign * inner, centre.y - sign * inner);
        canvas.draw_line(tip_in, tip_out, &glyph);
        let (tip, dir) = if expanded {
            (tip_in, -sign)
        } else {
            (tip_out, sign)
        };
        // The head's two strokes come back from the tip along each axis.
        canvas.draw_line(tip, Point::new(tip.x - dir * head, tip.y), &glyph);
        canvas.draw_line(tip, Point::new(tip.x, tip.y + dir * head), &glyph);
    }
}

#[cfg(test)]
mod peek_buttons {
    use super::*;

    #[test]
    fn the_expand_button_sits_left_of_close_inside_the_strip() {
        let panel = Rect::from_xywh(100.0, 100.0, 800.0, 600.0);
        let close = peek_close_rect(panel);
        let expand = peek_expand_rect(panel);
        let strip = peek_titlebar_rect(panel);
        assert!(expand.right < close.left);
        assert!(expand.top >= strip.top && expand.bottom <= strip.bottom);
        assert!((expand.center_y() - close.center_y()).abs() < 0.01);
    }
}

/// How much of the panel's chrome is drawn at the size the panel is now.
///
/// The strip and the close dot are absolute: 30 points tall and 17 points
/// across whatever the card measures. At rest that is chrome around a
/// preview; on the first frames of the entrance the card is the file's own
/// row, and the same 30 points are the entire card — so what the eye catches
/// is an enormous titlebar with a huge dot in it, growing, rather than a
/// preview opening. The card's *content* has no such floor: it is laid out
/// into whatever box it is given and simply arrives small.
///
/// So the chrome fades in as the card grows into a size that can carry it,
/// and both ends of the ramp are reached well below [`PANEL_MIN`] — a panel
/// at rest, however small the window, always has its titlebar.
fn peek_chrome_opacity(panel: Rect) -> f32 {
    // Two strips tall before any of it shows, four before all of it does.
    const HEIGHT_FROM: f32 = otto_peek::session::TITLEBAR_H * 2.0;
    const HEIGHT_TO: f32 = otto_peek::session::TITLEBAR_H * 4.0;
    // Width matters too: a card wide enough for the dot but not for a name
    // is a card the strip has nothing to say in.
    const WIDTH_FROM: f32 = 140.0;
    const WIDTH_TO: f32 = 240.0;

    fn ramp(value: f32, from: f32, to: f32) -> f32 {
        ((value - from) / (to - from)).clamp(0.0, 1.0)
    }

    ramp(panel.height(), HEIGHT_FROM, HEIGHT_TO).min(ramp(panel.width(), WIDTH_FROM, WIDTH_TO))
}

/// A colour at a fraction of its own alpha. Scaled, never replaced: the
/// theme's fills are translucent by design and forcing one opaque to fade it
/// in would make it darker at the end than it is at rest.
fn fade(color: Color, opacity: f32) -> Color {
    Color::from_argb(
        (color.a() as f32 * opacity) as u8,
        color.r(),
        color.g(),
        color.b(),
    )
}

pub fn draw_peek(canvas: &Canvas, f: &Frame, session: &otto_peek::session::Session, resting: Rect) {
    let panel = session.panel(resting);

    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    // No dim behind it, and no fade on it. The panel is a window laid over the
    // browser, not a modal sheet the browser is answering: it carries its own
    // shadow, and darkening everything else to make it read as focused would
    // say the opposite of what it is. It arrives opaque, so what the eye
    // follows is one card moving rather than a shape resolving out of nothing.

    // No shadow. A Gaussian across the whole card, recorded again on every
    // frame of a zoom that resizes the surface as it goes, is the most
    // expensive thing this panel was doing — and it bought a soft edge nobody
    // asked for. A hairline is enough to part the card from what is behind it.
    paint.set_color(otto_kit::preview::background(f.theme));
    canvas.draw_rrect(RRect::new_rect_xy(panel, 12.0, 12.0), &paint);

    let mut edge = Paint::default();
    edge.set_anti_alias(true);
    edge.set_style(otto_kit::skia::paint::Style::Stroke);
    edge.set_stroke_width(1.0);
    edge.set_color(f.theme.fill_tertiary);
    canvas.draw_rrect(RRect::new_rect_xy(panel, 12.0, 12.0), &edge);

    // The chrome, but only once the card is big enough to be a card with
    // chrome on it rather than a titlebar with a card behind it. The content
    // keeps its place either way — the strip's room is reserved whether or
    // not the strip is drawn — so what appears mid-entrance appears where it
    // will rest, and nothing under it moves when it does.
    let chrome = peek_chrome_opacity(panel);
    if chrome > 0.0 {
        // The title strip first, so the content's clip can exclude it.
        let strip = peek_titlebar_rect(panel);
        let mut strip_paint = Paint::default();
        strip_paint.set_anti_alias(true);
        strip_paint.set_color(fade(f.theme.fill_quaternary, chrome));
        canvas.save();
        // Clipped to the panel so the strip's own corners follow the card's.
        canvas.clip_rrect(RRect::new_rect_xy(panel, 12.0, 12.0), None, true);
        canvas.draw_rect(strip, &strip_paint);
        canvas.restore();

        let mut rule = Paint::default();
        rule.set_anti_alias(true);
        rule.set_color(fade(f.theme.fill_tertiary, chrome));
        rule.set_stroke_width(1.0);
        canvas.draw_line(
            Point::new(strip.left, strip.bottom),
            Point::new(strip.right, strip.bottom),
            &rule,
        );

        // The name, centred in the strip and clamped so a long one cannot run
        // under the close button.
        if !session.name.is_empty() {
            // The same size the browser's own header gives a title. The strip
            // is a titlebar and the name is what it is for, so it is read at
            // the distance a window title is read at rather than a caption's.
            let font = styles::BODY_EMPHASIZED.font();
            // Room for the close dot on the right, and for the page counter
            // on the left when there is one: the name is centred, so it grows
            // towards both and has to be kept off both.
            let room = strip.width()
                - if session
                    .paged(otto_peek::session::content_rect(panel))
                    .is_some()
                {
                    140.0
                } else {
                    80.0
                };
            Label::new(ellipsize(&font, &session.name, room.max(40.0)))
                .with_style(styles::BODY_EMPHASIZED)
                .with_color(fade(f.theme.text_secondary, chrome))
                .centered_at(strip.center_x(), strip.center_y())
                .render(canvas);
        }

        // Which page of a PDF is showing, in the strip's free corner. Turning
        // a page changes the picture and nothing else, so without this the
        // only evidence that Page Down did anything is that the content
        // looks different — and on a document of similar-looking pages that
        // is no evidence at all.
        if let Some((page, pages)) = session.paged(otto_peek::session::content_rect(panel)) {
            Label::new(otto_kit::t_owned!(
                "peek-page-of",
                page = page.to_string(),
                pages = pages.to_string()
            ))
            .with_style(styles::FOOTNOTE)
            .with_color(fade(f.theme.text_tertiary, chrome))
            .centered_on(strip.left + 12.0, strip.center_y())
            .render(canvas);
        }

        draw_peek_close(canvas, f.theme, panel, f.peek_close_hovered, chrome);
        draw_peek_expand(
            canvas,
            f.theme,
            panel,
            f.peek_expand_hovered,
            f.peek_expanded,
            chrome,
        );
    }

    let content = otto_peek::session::content_rect(panel);
    canvas.save();
    canvas.clip_rrect(RRect::new_rect_xy(panel, 12.0, 12.0), None, true);
    otto_peek::draw::content(canvas, session, content, f.theme, |_| {});
    canvas.restore();
    otto_peek::draw::badge(canvas, session, f.theme, panel, chrome);
}

/// Draw the Get Info panel.
///
/// A panel, not a modal sheet: it is drawn into a surface of its own, the
/// window behind it is not dimmed, and it goes on taking input while the
/// browser underneath does too. The user drags it by its top strip and
/// dismisses it with its close dot, which is the whole of what makes it feel
/// like a window rather than a sheet.
///
/// `sheet` is where it currently sits, in window coordinates — the caller
/// owns that, because the user moves it.
///
/// `shadow` paints one under the card. Only for the fallback path that draws
/// into the window's own canvas: on its own surface the compositor casts the
/// shadow outside the card's bounds, which no client-side one can do.
pub fn draw_info(
    canvas: &Canvas,
    theme: &Theme,
    sheet: Rect,
    info: &model::FileInfo,
    text: Option<otto_peek::ocrcache::Status>,
    error: Option<&str>,
    close_hovered: bool,
    shadow: bool,
    selection: Option<&TextSelection>,
) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    if shadow {
        paint.set_color(theme.shadow);
        canvas.draw_rrect(
            RRect::new_rect_xy(sheet.with_offset((0.0, 6.0)), 14.0, 14.0),
            &paint,
        );
    }
    paint.set_color(content_ground());
    canvas.draw_rrect(RRect::new_rect_xy(sheet, 14.0, 14.0), &paint);

    // Close control, in the same red as the window's own — and, on hover,
    // the same revealed × glyph as the window's own traffic lights.
    draw_close_dot(canvas, info_close_rect(sheet), close_hovered);

    // Icon and name.
    let chain = if info.is_dir {
        vec!["folder".to_string(), "inode-directory".to_string()]
    } else {
        otto_kit::filetype::icon_names(&info.mime)
    };
    let refs: Vec<&str> = chain.iter().map(String::as_str).collect();
    if let Some(image) = icons::cached_icon_chain(&refs, 64) {
        let dst = Rect::from_xywh(sheet.center_x() - 32.0, sheet.top + 34.0, 64.0, 64.0);
        icons::draw_icon(canvas, &image, dst, &Paint::default());
    }

    let runs = info_runs(sheet, info, text, theme);
    if let Some(selection) = selection {
        selection.draw_highlight(canvas, &runs, text_selection_colour(theme));
    }
    for run in &runs {
        run.draw(canvas);
    }
    let y = sheet.top + 180.0 + info_row_count(info, text) as f32 * INFO_SHEET_ROW;

    // A file that could not be read at all says so instead of showing a
    // permissions grid for a mode it never managed to load.
    if let Some(reason) = &info.error {
        Label::new(otto_kit::typography::ellipsize_chars(reason, 40))
            .with_style(styles::CALLOUT)
            .with_color(Color::from_argb(0xFF, 0xD7, 0x3A, 0x2E))
            .centered_on(sheet.left + 24.0, y + 8.0)
            .render(canvas);
        return;
    }

    draw_permissions(canvas, theme, sheet, info, error);
}

/// The pitch of Get Info's detail rows.
const INFO_SHEET_ROW: f32 = 23.0;

/// Get Info's facts, label first, value second; rows with nothing to say are
/// left out.
fn info_rows(
    info: &model::FileInfo,
    text: Option<otto_peek::ocrcache::Status>,
) -> Vec<(&'static str, String)> {
    let mut rows = vec![
        (
            otto_kit::t!("files-info-where"),
            info.path
                .parent()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
        ),
        (otto_kit::t!("files-info-kind"), info.mime.clone()),
        // What the recogniser has made of the picture, between what the file
        // is and when it was last touched: it describes the contents, and a
        // reader who opened the panel to find out whether the words are
        // coming should not have to read past the dates for the answer.
        (
            otto_kit::t!("files-info-text"),
            text.map(describe_text_status).unwrap_or_default(),
        ),
        (
            otto_kit::t!("files-info-modified"),
            info.modified.map(model::format_time).unwrap_or_default(),
        ),
        (
            otto_kit::t!("files-info-created"),
            info.created.map(model::format_time).unwrap_or_default(),
        ),
        (
            otto_kit::t!("files-info-accessed"),
            info.accessed.map(model::format_time).unwrap_or_default(),
        ),
        (
            otto_kit::t!("files-info-owner"),
            format!("{} : {}", info.owner, info.group),
        ),
    ];
    if let Some(target) = &info.link_target {
        rows.push((
            otto_kit::t!("files-info-links-to"),
            target.to_string_lossy().into_owned(),
        ));
    }
    rows.retain(|(_, value)| !value.is_empty());
    rows
}

fn info_row_count(info: &model::FileInfo, text: Option<otto_peek::ocrcache::Status>) -> usize {
    info_rows(info, text).len()
}

/// Get Info's text as runs in the sheet's coordinates: the name and the line
/// under it, centred, then a label and a value per fact. What it draws and
/// what a press or a drag in it selects from.
pub fn info_runs(
    sheet: Rect,
    info: &model::FileInfo,
    text: Option<otto_peek::ocrcache::Status>,
    theme: &Theme,
) -> Vec<TextRun> {
    let mut runs = vec![TextRun::centered(
        otto_kit::typography::ellipsize_chars(&info.name, 30),
        styles::TITLE_2_EMPHASIZED,
        theme.text_primary,
        sheet.center_x(),
        sheet.top + 118.0,
    )
    .with_full(info.name.as_str())];
    let subtitle = if info.is_dir {
        otto_kit::t_owned!("files-kind-folder")
    } else {
        format!("{} — {}", info.kind.label(), model::format_size(info.size))
    };
    runs.push(TextRun::centered(
        subtitle,
        styles::CALLOUT,
        theme.text_secondary,
        sheet.center_x(),
        sheet.top + 144.0,
    ));

    // Detail rows. Body text, not a caption: these are the panel's content —
    // the path, the dates, who owns the file — and they were being set two
    // steps smaller than the same facts are shown at in the browser itself.
    let label_x = sheet.left + 24.0;
    // Where the values start is measured, not fixed. Neither column elides —
    // the label because it is meant to be short, the value because it is
    // ellipsized to whatever is left — so a field name wider than the gap it
    // was given simply runs into the value beside it, which is what "Ultimo
    // accesso" did to its date. 94pt is what English needs; a language that
    // needs more takes it out of the value column, which has room to give.
    let value_x = label_x + info_label_width().max(94.0);
    let value_w = sheet.right - 24.0 - value_x;
    let value_font = styles::BODY.font();
    let mut y = sheet.top + 180.0;
    for (label, value) in info_rows(info, text) {
        runs.push(TextRun::at(
            label,
            styles::BODY,
            theme.text_tertiary,
            label_x,
            y,
        ));
        // Measured against the font rather than counted in characters: a
        // per-character width estimate is a guess that has to be revisited
        // every time the size changes, and the column is narrow enough that
        // being wrong by a few characters runs the value under the edge.
        runs.push(
            TextRun::at(
                ellipsize(&value_font, &value, value_w),
                styles::BODY,
                theme.text_primary,
                value_x,
                y,
            )
            .with_full(value),
        );
        y += INFO_SHEET_ROW;
    }
    runs
}

/// What a panel says about the words in a picture: what was found, or that
/// nothing has looked yet.
pub fn describe_text_status(status: otto_peek::ocrcache::Status) -> String {
    use otto_peek::ocrcache::Status;
    match status {
        Status::Reading => otto_kit::t_owned!("files-info-text-reading"),
        Status::Words(count) => {
            otto_kit::t_owned!("files-info-text-words", count = count as f64)
        }
        Status::Empty => otto_kit::t_owned!("files-info-text-none"),
        Status::Unread => otto_kit::t_owned!("files-info-text-unread"),
    }
}

fn draw_permissions(
    canvas: &Canvas,
    theme: &Theme,
    sheet: Rect,
    info: &model::FileInfo,
    error: Option<&str>,
) {
    let (ox, oy) = perm_origin(sheet);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    paint.set_color(theme.fill_tertiary);
    paint.set_stroke_width(1.0);
    canvas.draw_line(
        Point::new(sheet.left + 20.0, oy - 40.0),
        Point::new(sheet.right - 20.0, oy - 40.0),
        &paint,
    );

    Label::new(otto_kit::t!("files-info-permissions"))
        .with_style(styles::BODY_EMPHASIZED)
        .with_color(theme.text_secondary)
        .centered_on(ox, oy - 18.0)
        .render(canvas);

    // The octal, because anyone changing permissions deliberately thinks in it.
    let octal = format!("{}  {}", info.mode_string(), info.mode_octal());
    let octal_w = styles::CALLOUT.font().measure_str(&octal, None).0;
    Label::new(&octal)
        .with_style(styles::CALLOUT)
        .with_color(theme.text_tertiary)
        .centered_on(sheet.right - 24.0 - octal_w, oy - 18.0)
        .render(canvas);

    // Headers sit in the gap above the first row, centred over their column.
    let (first, col_w) = perm_metrics(sheet);
    for (what, header) in [
        otto_kit::t!("files-perm-read"),
        otto_kit::t!("files-perm-write"),
        otto_kit::t!("files-perm-exec"),
    ]
    .into_iter()
    .enumerate()
    {
        let column_centre = first + what as f32 * col_w + PERM_BOX / 2.0;
        Label::new(header)
            .with_style(styles::CALLOUT)
            .with_color(theme.text_tertiary)
            .centered_at(column_centre, oy - 3.0)
            .render(canvas);
    }

    for (who, label) in [
        otto_kit::t!("files-perm-owner"),
        otto_kit::t!("files-perm-group"),
        otto_kit::t!("files-perm-everyone"),
    ]
    .into_iter()
    .enumerate()
    {
        let y = oy + PERM_ROWS_TOP + who as f32 * PERM_ROW_H;
        Label::new(label)
            .with_style(styles::BODY)
            .with_color(theme.text_primary)
            .centered_on(ox, y)
            .render(canvas);

        for what in 0..3 {
            let box_rect = perm_box_rect(sheet, who, what);
            let on = info.permission(who, what);

            draw_checkbox(canvas, box_rect, on, theme);
        }
    }

    // A refused chmod says why, in place, rather than silently reverting.
    if let Some(error) = error {
        Label::new(otto_kit::typography::ellipsize_chars(error, 42))
            .with_style(styles::CALLOUT)
            .with_color(Color::from_argb(0xFF, 0xD7, 0x3A, 0x2E))
            .centered_on(ox, oy + PERM_ROWS_TOP + 3.0 * PERM_ROW_H + 12.0)
            .render(canvas);
    }
}

// ---------------------------------------------------------------------------
// Peek anchor
// ---------------------------------------------------------------------------

/// The rect Peek should grow its card out of: the cursor's row, in this
/// surface's own coordinates, with scrolling already applied.
///
/// Returns an **empty rect** when there is nothing to grow from — no cursor, or
/// a cursor scrolled out of view. That is a documented answer meaning "open in
/// place", not a missing value, and it is the case worth getting right: a stale
/// rect for an off-screen selection makes the preview appear to erupt from a
/// file that is not on screen.
///
/// Surface-local, never screen coordinates. A Wayland client cannot discover
/// where its own surface sits on an output, and Otto exposes nothing that would
/// tell it — `set_position` in `otto-surface-style` and `sc-layer` is a request,
/// and no protocol carries a position back. Resolving this to the screen is the
/// compositor's job. See `specs/file-browser.md`.
/// How long the open pulse runs. Long enough to register as an answer to the
/// double-click, short enough not to sit between the user and the application
/// they just asked for.
pub const OPEN_PULSE: std::time::Duration = std::time::Duration::from_millis(280);

/// The scale and alpha of the open pulse at `t`, 0 to 1.
///
/// A ghost of the icon grows out of the icon and fades as it goes — the icon
/// itself stays put underneath, so the row does not appear to leave with it.
/// Eased out: most of the movement is in the first third, which is what makes
/// it read as a thing springing open rather than drifting.
pub fn open_pulse(t: f32) -> (f32, u8) {
    let eased = 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3);
    (1.0 + 0.6 * eased, (255.0 * (1.0 - eased)) as u8)
}

/// Draw the open pulse over everything: the whole selected entry — its
/// highlight, its icon and its name — growing out of itself and fading.
///
/// The entry is drawn again, selected, into a faded layer scaled about its own
/// centre, by the same code that drew it in the listing. Echoing the selection
/// rather than the icon alone is what makes it read as *that file* opening: in
/// the grid the caption pill goes with it, and in the row views the highlight
/// band does.
/// The open pulse for a file opened from its preview: its picture swelling
/// out of the preview and fading, as a tile's does out of the wall. The
/// thumbnail is drawn at the picture's own proportions, centred in the
/// preview where the picture sits; a file with none swells as a plain card.
fn draw_preview_open_pulse(canvas: &Canvas, f: &Frame, entry: &Entry, stage: Rect, t: f32) {
    let thumb = f.thumbnail(entry);
    let rect = match thumb {
        Some(image) => {
            let (w, h) = (image.width() as f32, image.height() as f32);
            let scale = (stage.width() / w).min(stage.height() / h);
            Rect::from_xywh(
                stage.center_x() - w * scale / 2.0,
                stage.center_y() - h * scale / 2.0,
                w * scale,
                h * scale,
            )
        }
        None => stage,
    };
    if rect.is_empty() {
        return;
    }
    let (scale, alpha) = open_pulse(t);
    let grown = Rect::from_xywh(
        rect.center_x() - rect.width() * scale / 2.0,
        rect.center_y() - rect.height() * scale / 2.0,
        rect.width() * scale,
        rect.height() * scale,
    );
    canvas.save_layer_alpha(Some(grown), alpha as u32);
    match thumb {
        Some(image) => {
            canvas.draw_image_rect_with_sampling_options(
                image,
                None,
                grown,
                otto_kit::skia::sampling_options::SamplingOptions::from(
                    otto_kit::skia::sampling_options::CubicResampler::mitchell(),
                ),
                &Paint::default(),
            );
        }
        None => {
            let mut card = Paint::default();
            card.set_anti_alias(true);
            card.set_color(f.theme.fill_tertiary);
            canvas.draw_rrect(RRect::new_rect_xy(grown, 10.0, 10.0), &card);
        }
    }
    canvas.restore();
}

pub fn draw_open_pulse(canvas: &Canvas, f: &Frame) {
    let Some((depth, t)) = f.opening else { return };
    let Some(pane) = f.panes.get(depth) else {
        return;
    };
    let Some(index) = pane.cursor else { return };
    let Some(entry) = pane.entries.get(index) else {
        return;
    };

    if let Some(stage) = f.opening_stage {
        draw_preview_open_pulse(canvas, f, entry, stage, t);
        return;
    }
    let in_overflow = f
        .desk_overflow
        .and_then(|overflow| overflow.entry_rect(index));
    let rect = in_overflow.unwrap_or_else(|| {
        cursor_entry_rect_in(
            f.width,
            f.height,
            f.mode,
            f.grid_sections,
            f.photos,
            pane,
            depth,
            f.pan,
            &f.miller,
        )
    });
    if rect.is_empty() {
        return;
    }

    let (scale, alpha) = open_pulse(t);
    let thumb = f.thumbnail(entry);

    // The layer is the grown rect, so nothing is clipped as it swells, and the
    // fade applies to the whole ghost at once rather than to each piece of it —
    // overlapping shapes inside must not show through one another.
    let grown = Rect::from_xywh(
        rect.center_x() - rect.width() * scale / 2.0,
        rect.center_y() - rect.height() * scale / 2.0,
        rect.width() * scale,
        rect.height() * scale,
    );
    canvas.save_layer_alpha(Some(grown), alpha as u32);
    canvas.translate((rect.center_x(), rect.center_y()));
    canvas.scale((scale, scale));
    canvas.translate((-rect.center_x(), -rect.center_y()));

    match f.mode {
        ViewMode::Grid => draw_grid_cell(canvas, f.theme, entry, rect, true, false, thumb),
        ViewMode::Photos => draw_photo_tile(
            canvas,
            f.theme,
            entry,
            rect,
            PhotoTileState {
                selected: true,
                ..Default::default()
            },
            thumb,
        ),
        ViewMode::List | ViewMode::Columns => {
            // One row on its own is a run of one: rounded at both ends.
            draw_row_background(
                canvas,
                f.theme,
                rect,
                true,
                RunEnds {
                    first: true,
                    last: true,
                },
                index,
            );
            let (text_color, _) = row_colors(f.theme, true);
            let icon = entry_icon_rect(rect, f.mode);
            draw_entry_icon(canvas, entry, icon.left, icon.center_y(), false, thumb);

            let name_x = icon.right + if f.mode == ViewMode::List { 10.0 } else { 8.0 };
            let font = styles::BODY_EMPHASIZED.font();
            Label::new(ellipsize(
                &font,
                &entry.name,
                (rect.right - 12.0 - name_x).max(20.0),
            ))
            .with_style(styles::BODY_EMPHASIZED)
            .with_color(text_color)
            .centered_on(name_x, rect.center_y())
            .render(canvas);
        }
    }

    canvas.restore();
}

pub fn peek_anchor(
    width: f32,
    height: f32,
    mode: ViewMode,
    pane: &PaneData,
    depth: usize,
    pan: f32,
    miller: &MillerWidths,
) -> Rect {
    peek_anchor_in(
        width,
        height,
        mode,
        GridSections::FLAT,
        PhotosLayout::EMPTY,
        pane,
        depth,
        pan,
        miller,
    )
}

/// [`peek_anchor`] with the Photos view's rows to find the tile in.
pub fn peek_anchor_in(
    width: f32,
    height: f32,
    mode: ViewMode,
    grid: &GridSections,
    photos: &PhotosLayout,
    pane: &PaneData,
    depth: usize,
    pan: f32,
    miller: &MillerWidths,
) -> Rect {
    let Some(index) = pane.cursor else {
        return Rect::new_empty();
    };
    if index >= pane.entries.len() {
        return Rect::new_empty();
    }

    let rect = cursor_entry_rect_in(width, height, mode, grid, photos, pane, depth, pan, miller);
    if rect.is_empty() {
        return rect;
    }

    // Grow from the icon, not the whole row. The row is a full-width band and
    // the panel is a card, so a zoom out of the row reads as a stripe
    // unfurling; the icon is already the thing on screen that stands for the
    // file, and it is the shape the panel is closest to.
    entry_icon_rect(rect, mode)
}

/// The whole rect of the pane's cursor entry — the row band, or the grid cell —
/// in surface coordinates with scrolling applied.
///
/// Empty when there is nothing there to point at: no cursor, or one scrolled
/// out of the viewport. [`peek_anchor`] narrows this to the icon; the open
/// pulse uses it whole, because what it echoes is the selection.
pub fn cursor_entry_rect(
    width: f32,
    height: f32,
    mode: ViewMode,
    pane: &PaneData,
    depth: usize,
    pan: f32,
    miller: &MillerWidths,
) -> Rect {
    cursor_entry_rect_in(
        width,
        height,
        mode,
        GridSections::FLAT,
        PhotosLayout::EMPTY,
        pane,
        depth,
        pan,
        miller,
    )
}

/// [`cursor_entry_rect`] with the Photos view's rows to find the tile in.
pub fn cursor_entry_rect_in(
    width: f32,
    height: f32,
    mode: ViewMode,
    grid: &GridSections,
    photos: &PhotosLayout,
    pane: &PaneData,
    depth: usize,
    pan: f32,
    miller: &MillerWidths,
) -> Rect {
    let Some(index) = pane.cursor else {
        return Rect::new_empty();
    };
    if index >= pane.entries.len() {
        return Rect::new_empty();
    }

    let viewport = content_viewport(width, height, mode);
    let count = pane.entries.len();
    let rect = match mode {
        ViewMode::List => RowStrip::list(width, count, pane.scroll).rect(index),
        ViewMode::Grid => {
            grid_cell_rect_in(grid_area(width, height, pan), grid, index, pane.scroll)
        }
        ViewMode::Photos => photos.tile_rect(viewport, index, pane.scroll),
        ViewMode::Columns => RowStrip::miller(
            miller_pane_rect(depth, height, pan, miller),
            count,
            pane.scroll,
        )
        .rect(index),
    };

    // Clipped away entirely, or scrolled out of the viewport: nothing to grow
    // from. A partially visible row still counts — the user can see it.
    // `Rect::intersect` reports overlap and mutates in place, so test a copy.
    let mut probe = rect;
    if probe.intersect(viewport) {
        rect
    } else {
        Rect::new_empty()
    }
}

/// Where the icon sits inside a row or a grid cell — the same geometry the
/// drawing uses, read back so the Peek entrance can start there.
pub(crate) fn entry_icon_rect(rect: Rect, mode: ViewMode) -> Rect {
    match mode {
        ViewMode::Grid => Rect::from_xywh(
            rect.center_x() - grid_icon() / 2.0,
            rect.top + 8.0,
            grid_icon(),
            grid_icon(),
        ),
        // A photo tile is the picture itself: Peek grows from all of it.
        ViewMode::Photos => rect,
        // The list insets its icon by the content padding; a Miller column,
        // which has no such padding, by its own fixed inset.
        ViewMode::List => Rect::from_xywh(
            rect.left + CONTENT_PAD,
            rect.center_y() - ICON_SIZE / 2.0,
            ICON_SIZE,
            ICON_SIZE,
        ),
        ViewMode::Columns => Rect::from_xywh(
            rect.left + 14.0,
            rect.center_y() - MILLER_ICON_SIZE / 2.0,
            MILLER_ICON_SIZE,
            MILLER_ICON_SIZE,
        ),
    }
}

// ---------------------------------------------------------------------------
// Open With
// ---------------------------------------------------------------------------
//
// A window of its own, built like Get Info: the file at the top, a search
// field, the list of applications, then the box that remembers the choice and
// the two buttons. Geometry first, drawing second, so the hit test reads the
// same rects the paint does. See `specs/open-with.md`.

/// The chooser's size, in logical points. Fixed, like Get Info's: the list
/// scrolls rather than the window growing.
pub const OPEN_WITH_W: f32 = 400.0;
pub const OPEN_WITH_H: f32 = 540.0;
/// One line of the list: an application or the heading.
pub const OPEN_WITH_ROW_H: f32 = 34.0;
const OPEN_WITH_PAD: f32 = 20.0;
const OPEN_WITH_ICON: f32 = 24.0;
const OPEN_WITH_BTN_W: f32 = 96.0;
const OPEN_WITH_BTN_H: f32 = 30.0;

/// What is under a point in the chooser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenWithHit {
    Close,
    /// The strip along the top, which drags the window.
    Titlebar,
    Search,
    /// A line of the list, by index into the rows.
    Row(usize),
    Always,
    Cancel,
    Open,
}

/// Everything the chooser draws, gathered by the host.
pub struct OpenWithData<'a> {
    pub chooser: &'a crate::open_with::Chooser,
    /// The list's scroll view: where it has scrolled to, how far it is
    /// stretched past an end, and how much of its bar to show.
    pub scroll: &'a ScrollState,
    pub hover: Option<OpenWithHit>,
    pub pressed: Option<OpenWithHit>,
    pub close_hovered: bool,
}

pub fn open_with_search_rect(sheet: Rect) -> Rect {
    Rect::from_xywh(
        sheet.left + OPEN_WITH_PAD,
        sheet.top + 108.0,
        sheet.width() - OPEN_WITH_PAD * 2.0,
        30.0,
    )
}

/// Where the search text starts inside its field: clear of the magnifier.
pub const OPEN_WITH_SEARCH_INSET: f32 = 28.0;

pub fn open_with_list_rect(sheet: Rect) -> Rect {
    Rect::from_ltrb(
        sheet.left + OPEN_WITH_PAD,
        sheet.top + 150.0,
        sheet.right - OPEN_WITH_PAD,
        sheet.bottom - 100.0,
    )
}

/// The box and its label, as one target: a click on the words ticks it too.
pub fn open_with_always_rect(sheet: Rect) -> Rect {
    Rect::from_xywh(
        sheet.left + OPEN_WITH_PAD,
        sheet.bottom - 88.0,
        sheet.width() - OPEN_WITH_PAD * 2.0,
        22.0,
    )
}

pub fn open_with_open_rect(sheet: Rect) -> Rect {
    Rect::from_xywh(
        sheet.right - OPEN_WITH_PAD - OPEN_WITH_BTN_W,
        sheet.bottom - OPEN_WITH_PAD - OPEN_WITH_BTN_H,
        OPEN_WITH_BTN_W,
        OPEN_WITH_BTN_H,
    )
}

pub fn open_with_cancel_rect(sheet: Rect) -> Rect {
    let open = open_with_open_rect(sheet);
    Rect::from_xywh(
        open.left - 10.0 - OPEN_WITH_BTN_W,
        open.top,
        OPEN_WITH_BTN_W,
        OPEN_WITH_BTN_H,
    )
}

/// Row `index` of the list, in the list's own content space: the origin is
/// the top of the first row, before any scroll.
pub fn open_with_row_rect(list_width: f32, index: usize) -> Rect {
    Rect::from_xywh(
        0.0,
        index as f32 * OPEN_WITH_ROW_H,
        list_width,
        OPEN_WITH_ROW_H,
    )
}

/// How tall the list's content is with `rows` lines in it.
pub fn open_with_content_h(rows: usize) -> f32 {
    rows as f32 * OPEN_WITH_ROW_H
}

/// The scroll that shows row `index` whole, moving as little as it can.
pub fn open_with_reveal(sheet: Rect, index: usize, scroll: f32) -> f32 {
    let height = open_with_list_rect(sheet).height();
    let top = index as f32 * OPEN_WITH_ROW_H;
    let bottom = top + OPEN_WITH_ROW_H;
    if top < scroll {
        top
    } else if bottom > scroll + height {
        bottom - height
    } else {
        scroll
    }
}

pub fn open_with_hit(
    sheet: Rect,
    x: f32,
    y: f32,
    rows: usize,
    scroll: f32,
    can_remember: bool,
) -> Option<OpenWithHit> {
    let point = Point::new(x, y);
    if info_close_rect(sheet)
        .with_outset((6.0, 6.0))
        .contains(point)
    {
        return Some(OpenWithHit::Close);
    }
    if open_with_open_rect(sheet).contains(point) {
        return Some(OpenWithHit::Open);
    }
    if open_with_cancel_rect(sheet).contains(point) {
        return Some(OpenWithHit::Cancel);
    }
    if can_remember && open_with_always_rect(sheet).contains(point) {
        return Some(OpenWithHit::Always);
    }
    if open_with_search_rect(sheet).contains(point) {
        return Some(OpenWithHit::Search);
    }
    let list = open_with_list_rect(sheet);
    if list.contains(point) {
        let index = ((y - list.top + scroll) / OPEN_WITH_ROW_H).floor();
        return (index >= 0.0 && (index as usize) < rows)
            .then_some(OpenWithHit::Row(index as usize));
    }
    if info_titlebar_rect(sheet).contains(point) {
        return Some(OpenWithHit::Titlebar);
    }
    None
}

/// An application's icon: its `Icon=` is a theme name or a file.
fn app_icon(icon_name: Option<&str>, size: i32) -> Option<otto_kit::skia::Image> {
    match icon_name {
        Some(path) if path.starts_with('/') => icons::cached_file_icon(path, size),
        Some(name) => icons::cached_icon_chain(&[name, "application-x-executable"], size),
        None => icons::cached_icon_chain(&["application-x-executable"], size),
    }
}

pub fn draw_open_with(canvas: &Canvas, theme: &Theme, sheet: Rect, data: &OpenWithData<'_>) {
    use crate::open_with::Row;

    let chooser = data.chooser;
    let mut paint = Paint::default();
    paint.set_anti_alias(true);

    paint.set_color(content_ground());
    canvas.draw_rrect(RRect::new_rect_xy(sheet, 14.0, 14.0), &paint);

    // The close control, the same one Get Info wears.
    draw_close_dot(canvas, info_close_rect(sheet), data.close_hovered);

    // What is being opened.
    let refs: Vec<&str> = chooser.icon_names.iter().map(String::as_str).collect();
    if let Some(image) = icons::cached_icon_chain(&refs, 48) {
        let dst = Rect::from_xywh(sheet.left + 24.0, sheet.top + 44.0, 48.0, 48.0);
        icons::draw_icon(canvas, &image, dst, &Paint::default());
    }
    let text_x = sheet.left + 84.0;
    Label::new(otto_kit::typography::ellipsize_chars(&chooser.title, 34))
        .with_style(styles::BODY_EMPHASIZED)
        .with_color(theme.text_primary)
        .centered_on(text_x, sheet.top + 60.0)
        .render(canvas);
    Label::new(
        chooser
            .type_name
            .as_deref()
            .unwrap_or_else(|| otto_kit::t!("files-open-with-mixed")),
    )
    .with_style(styles::CALLOUT)
    .with_color(theme.text_secondary)
    .centered_on(text_x, sheet.top + 80.0)
    .render(canvas);

    // The search field: the same recess and magnifier as the browser's own.
    let field = open_with_search_rect(sheet);
    paint.set_color(theme.fill_quaternary);
    canvas.draw_rrect(RRect::new_rect_xy(field, 8.0, 8.0), &paint);
    paint.set_style(otto_kit::skia::paint::Style::Stroke);
    paint.set_stroke_width(1.0);
    paint.set_color(accent(theme));
    canvas.draw_rrect(RRect::new_rect_xy(field, 8.0, 8.0), &paint);
    paint.set_style(otto_kit::skia::paint::Style::Fill);
    let mut glass = Paint::default();
    glass.set_anti_alias(true);
    glass.set_style(otto_kit::skia::paint::Style::Stroke);
    glass.set_stroke_width(1.3);
    glass.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
    glass.set_color(theme.text_tertiary);
    let (gx, gy) = (field.left + 14.0, field.center_y());
    canvas.draw_circle((gx - 0.5, gy - 1.0), 4.5, &glass);
    canvas.draw_line(
        Point::new(gx + 2.8, gy + 2.4),
        Point::new(gx + 5.6, gy + 5.2),
        &glass,
    );
    if chooser.query.is_empty() {
        Label::new(otto_kit::t!("files-open-with-search"))
            .with_style(SEARCH_TEXT_STYLE)
            .with_color(theme.text_tertiary)
            .centered_on(
                field.left + OPEN_WITH_SEARCH_INSET + SEARCH_PLACEHOLDER_NUDGE,
                field.center_y(),
            )
            .render(canvas);
    }

    // The list.
    let list = open_with_list_rect(sheet);
    let rows = chooser.rows();
    ScrollRenderer::draw(canvas, data.scroll, theme, |canvas, band| {
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        for (index, row) in rows.iter().enumerate() {
            let rect = open_with_row_rect(list.width(), index);
            if rect.bottom < band.top || rect.top > band.bottom {
                continue;
            }
            let highlighted = chooser.highlight == Some(index);
            let hovered = data.hover == Some(OpenWithHit::Row(index));
            if highlighted || hovered {
                paint.set_color(if highlighted {
                    theme.material_selection_focused
                } else {
                    theme.fill_quaternary
                });
                canvas.draw_rrect(RRect::new_rect_xy(rect, 6.0, 6.0), &paint);
            }
            let (primary, secondary) = if highlighted {
                (Color::WHITE, Color::from_argb(0xC0, 0xFF, 0xFF, 0xFF))
            } else {
                (theme.text_primary, theme.text_tertiary)
            };
            match row {
                Row::App { app, is_default } => {
                    if let Some(image) = app_icon(app.icon_name.as_deref(), OPEN_WITH_ICON as i32) {
                        let dst = Rect::from_xywh(
                            rect.left + 8.0,
                            rect.center_y() - OPEN_WITH_ICON / 2.0,
                            OPEN_WITH_ICON,
                            OPEN_WITH_ICON,
                        );
                        icons::draw_icon(canvas, &image, dst, &Paint::default());
                    }
                    let tag = is_default.then(|| otto_kit::t!("files-open-with-default"));
                    let tag_w = tag.map_or(0.0, |tag| {
                        styles::CALLOUT.font().measure_str(tag, None).0 + 12.0
                    });
                    Label::new(&app.name)
                        .with_style(styles::BODY)
                        .with_color(primary)
                        .with_width(rect.width() - 50.0 - tag_w)
                        .centered_on(rect.left + 42.0, rect.center_y())
                        .render(canvas);
                    if let Some(tag) = tag {
                        Label::new(tag)
                            .with_style(styles::CALLOUT)
                            .with_color(secondary)
                            .centered_on(rect.right - tag_w, rect.center_y())
                            .render(canvas);
                    }
                }
                Row::Others { open } => {
                    // A disclosure chevron: right when folded, down when not.
                    let mut chevron = Paint::default();
                    chevron.set_anti_alias(true);
                    chevron.set_color(if highlighted {
                        primary
                    } else {
                        theme.text_secondary
                    });
                    chevron.set_style(otto_kit::skia::paint::Style::Stroke);
                    chevron.set_stroke_width(1.6);
                    chevron.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
                    let (cx, cy) = (rect.left + 20.0, rect.center_y());
                    let mut path = PathBuilder::new();
                    if *open {
                        path.move_to((cx - 4.0, cy - 2.0));
                        path.line_to((cx, cy + 2.5));
                        path.line_to((cx + 4.0, cy - 2.0));
                    } else {
                        path.move_to((cx - 2.0, cy - 4.0));
                        path.line_to((cx + 2.5, cy));
                        path.line_to((cx - 2.0, cy + 4.0));
                    }
                    canvas.draw_path(&path.detach(), &chevron);
                    Label::new(otto_kit::t!("files-open-with-other-apps"))
                        .with_style(styles::BODY_EMPHASIZED)
                        .with_color(if highlighted {
                            primary
                        } else {
                            theme.text_secondary
                        })
                        .centered_on(rect.left + 42.0, rect.center_y())
                        .render(canvas);
                }
            }
        }
    });
    if rows.is_empty() {
        Label::new(otto_kit::t!("files-open-with-no-match"))
            .with_style(styles::CALLOUT)
            .with_color(theme.text_tertiary)
            .centered_at(list.center_x(), list.top + 40.0)
            .render(canvas);
    }

    // Remember the choice. Only offered for one type: with two, there is no
    // single default a tick could set.
    if chooser.can_remember() {
        let row = open_with_always_rect(sheet);
        let box_rect = Rect::from_xywh(
            row.left + 4.0,
            row.center_y() - PERM_BOX / 2.0,
            PERM_BOX,
            PERM_BOX,
        );
        draw_checkbox(canvas, box_rect, chooser.always, theme);
        let label = otto_kit::t_owned!(
            "files-open-with-always",
            kind = chooser.type_name.clone().unwrap_or_default()
        );
        Label::new(&label)
            .with_style(styles::BODY)
            .with_color(theme.text_primary)
            .with_width(row.width() - 30.0)
            .centered_on(box_rect.right + 10.0, row.center_y())
            .render(canvas);
    }

    // Why the last try did not work, in place, above the buttons.
    if let Some(error) = chooser.error.as_deref() {
        Label::new(otto_kit::typography::ellipsize_chars(error, 48))
            .with_style(styles::CALLOUT)
            .with_color(Color::from_argb(0xFF, 0xD7, 0x3A, 0x2E))
            .centered_on(sheet.left + OPEN_WITH_PAD, sheet.bottom - 60.0)
            .render(canvas);
    }

    draw_footer_button(
        canvas,
        open_with_cancel_rect(sheet),
        otto_kit::t!("common-cancel"),
        theme.fill_secondary,
        theme.text_primary,
        data.pressed == Some(OpenWithHit::Cancel),
        true,
    );
    draw_footer_button(
        canvas,
        open_with_open_rect(sheet),
        otto_kit::t!("common-open"),
        accent(theme),
        Color::WHITE,
        data.pressed == Some(OpenWithHit::Open),
        chooser.selected().is_some(),
    );
}

#[cfg(test)]
mod fit_tests {
    //! The Get Info panel's two narrow columns, measured against every
    //! catalogue rather than against the English the layout was drawn for.
    //!
    //! Both columns size themselves to the language they are drawn in, so the
    //! question is not whether a label fits a fixed width — it is whether the
    //! panel still has room once it has. A translation long enough to push the
    //! last checkbox off the sheet, or to leave the values with nothing to be
    //! drawn in, is a layout that has run out, and the only way to find that
    //! out is to measure every locale rather than the one on this machine.

    use super::*;

    /// The value of every `key = value` line in a catalogue.
    ///
    /// Read off disk rather than through the locale chain: the chain is a
    /// process-wide `OnceLock`, so a test that went through it could only ever
    /// examine whichever locale won the race, and what matters here is all of
    /// them at once.
    fn catalogue(locale: &str) -> std::collections::HashMap<String, String> {
        let path = format!(
            "{}/../../resources/locales/{locale}.ftl",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read_to_string(path)
            .unwrap_or_default()
            .lines()
            .filter_map(|line| {
                let (key, value) = line.split_once(" = ")?;
                (!key.starts_with('#') && !key.starts_with(' '))
                    .then(|| (key.trim().to_string(), value.trim().to_string()))
            })
            .collect()
    }

    const LOCALES: &[&str] = &[
        "en-GB", "de", "es", "fr", "it", "ja", "pl", "pt-BR", "ru", "uk", "zh-CN",
    ];

    /// The widest of `keys` in `locale`, measured in `font`.
    fn widest(locale: &str, font: &otto_kit::skia::Font, keys: &[&str]) -> (f32, String) {
        let catalogue = catalogue(locale);
        keys.iter()
            .filter_map(|key| catalogue.get(*key))
            .map(|text| (font.measure_str(text, None).0, text.clone()))
            .fold((0.0, String::new()), |a, b| if b.0 > a.0 { b } else { a })
    }

    /// The row labels never grow far enough to unseat the right alignment.
    ///
    /// Mirrors `perm_metrics`, which cannot be called directly: it reads the
    /// live locale chain, and this has to answer for every locale at once.
    #[test]
    fn the_permissions_grid_fits_the_panel() {
        let mut over = Vec::new();
        for locale in LOCALES {
            let (labels, widest_label) = widest(
                locale,
                &styles::BODY.font(),
                &[
                    "files-perm-owner",
                    "files-perm-group",
                    "files-perm-everyone",
                ],
            );
            let (headers, widest_header) = widest(
                locale,
                &styles::CALLOUT.font(),
                &["files-perm-read", "files-perm-write", "files-perm-exec"],
            );
            let label_gap = (labels + PERM_GAP).max(PERM_COL_X);
            let col_w = (headers + PERM_GAP).max(PERM_COL_W);
            // The grid hangs off the right margin, so it never overflows —
            // what overflows is the label column, which pushes the columns
            // back out to the right and takes the alignment with them. 24pt of
            // margin at each edge, then the labels, two column gaps, and the
            // last checkbox.
            let needed = 24.0 + label_gap + 2.0 * col_w + PERM_BOX + 24.0;
            if needed > INFO_W {
                over.push(format!(
                    "{locale}: needs {needed:.0}pt of {INFO_W:.0}                      ({widest_label:?}, {widest_header:?})"
                ));
            }
        }
        assert!(
            over.is_empty(),
            "the permissions grid is wider than the panel:\n{}",
            over.join("\n")
        );
    }

    /// And the field names leave the values something to be drawn in.
    ///
    /// The values are ellipsized, so they never overflow — they just stop
    /// saying anything useful. A path or a MIME type needs most of the panel.
    #[test]
    fn info_field_names_leave_room_for_their_values() {
        const VALUE_MIN: f32 = 200.0;
        let mut tight = Vec::new();
        for locale in LOCALES {
            let (labels, widest_label) = widest(
                locale,
                &styles::BODY.font(),
                &[
                    "files-info-where",
                    "files-info-kind",
                    "files-info-text",
                    "files-info-modified",
                    "files-info-created",
                    "files-info-accessed",
                    "files-info-owner",
                    "files-info-links-to",
                ],
            );
            let value_x = 24.0 + (labels + PERM_GAP).max(94.0);
            let value_w = INFO_W - 24.0 - value_x;
            if value_w < VALUE_MIN {
                tight.push(format!(
                    "{locale}: {value_w:.0}pt left for values ({widest_label:?})"
                ));
            }
        }
        assert!(
            tight.is_empty(),
            "less than {VALUE_MIN:.0}pt left for the values:\n{}",
            tight.join("\n")
        );
    }
}

#[cfg(test)]
mod geometry_tests {
    #[test]
    fn a_grid_whose_columns_fit_is_as_wide_as_the_file_area() {
        let visible = GRID_PAD * 2.0 + cell_w() * 5.0 + cell_w() * 0.2;
        assert_eq!(grid_content_width(visible), visible);
        assert_eq!(
            grid_columns(Rect::from_xywh(
                0.0,
                0.0,
                grid_content_width(visible),
                400.0
            )),
            5
        );
    }

    #[test]
    fn a_column_that_mostly_fits_is_cut_off_and_scrolled_to() {
        let visible = GRID_PAD * 2.0 + cell_w() * 5.0 + cell_w() * 0.6;
        let width = grid_content_width(visible);
        assert!(width > visible);
        assert_eq!(grid_columns(Rect::from_xywh(0.0, 0.0, width, 400.0)), 6);
        // Panned all the way, the trailing margin lines up with the edge.
        let pan = width - visible;
        let area = Rect::from_xywh(0.0, 0.0, 1000.0, 700.0);
        let grid = grid_area(area.width(), area.height(), pan);
        assert_eq!(grid.left, sidebar_w() - pan);
    }

    fn item(title: &str) -> PaletteRow<'_> {
        PaletteRow {
            kind: PaletteRowKind::Item,
            title,
            badge: None,
            subtitle: None,
            shortcut: None,
            highlighted: false,
        }
    }

    /// The card hangs off the right edge and tucks under the header — over its
    /// lower part, so the panel reads as belonging to this window, but clear
    /// of the title and the traffic lights above it.
    #[test]
    fn the_list_scrolls_the_least_that_shows_the_row() {
        let viewport = Rect::from_xywh(0.0, 100.0, 500.0, 320.0);
        // Ten rows of 32 fit exactly; the eleventh is out of view below.
        let row = |i: f32| Rect::from_xywh(0.0, 100.0 + i * 32.0, 500.0, 32.0);
        assert_eq!(palette_reveal(row(3.0), viewport, 0.0), 0.0);
        assert_eq!(palette_reveal(row(10.0), viewport, 0.0), 32.0);
        assert_eq!(palette_reveal(row(11.0), viewport, 32.0), 64.0);
        // And back up: a row above the window brings it to the top.
        assert_eq!(palette_reveal(row(1.0), viewport, 64.0), 32.0);
    }

    #[test]
    fn a_dry_run_line_can_be_hit_and_its_summary_sits_under_the_list() {
        let rows = vec![
            PaletteRow {
                kind: PaletteRowKind::Preview {
                    conflict: false,
                    excluded: false,
                },
                title: "Holiday 1.jpg",
                badge: None,
                subtitle: Some("IMG_001.jpg"),
                shortcut: None,
                highlighted: false,
            },
            PaletteRow {
                kind: PaletteRowKind::Preview {
                    conflict: true,
                    excluded: false,
                },
                title: "Holiday 2.jpg",
                badge: None,
                subtitle: Some("IMG_002.jpg"),
                shortcut: None,
                highlighted: false,
            },
        ];
        let rect = palette_row_rect(1200.0, &rows, 1);
        assert_eq!(
            palette_row_at(rect.center_x(), rect.center_y(), 1200.0, &rows),
            Some(1),
            "a line is something to toggle, so it is something to hit"
        );
        let bare = palette_rect(1200.0, &rows, false);
        let noted = palette_rect(1200.0, &rows, true);
        assert_eq!(noted.height(), bare.height() + PALETTE_ROW_H);
        // The list itself does not move to make room: the footer is below it.
        assert_eq!(
            palette_list_rect(1200.0, &rows, true),
            palette_list_rect(1200.0, &rows, false)
        );
    }

    #[test]
    fn a_long_list_is_capped_and_scrolls_rather_than_growing() {
        let rows: Vec<PaletteRow<'_>> = (0..30)
            .map(|_| PaletteRow {
                kind: PaletteRowKind::Item,
                title: "x",
                badge: None,
                subtitle: None,
                shortcut: None,
                highlighted: false,
            })
            .collect();
        let list = palette_list_rect(1200.0, &rows, false);
        assert_eq!(list.height(), PALETTE_MAX_ROWS as f32 * PALETTE_ROW_H);
        assert!(palette_content_h(&rows) > list.height());
        let card = palette_rect(1200.0, &rows, false);
        assert_eq!(card.bottom, list.bottom + PALETTE_PAD);
    }

    #[test]
    fn the_palette_overlaps_the_header_and_hangs_off_the_right_edge() {
        let rows = [item("Copy")];
        let card = palette_rect(1200.0, &rows, false);
        assert!(card.top < HEADER_H, "it tucks under the header");
        assert!(
            card.top > HEADER_H / 2.0,
            "but not so far up that it covers the title"
        );
        assert_eq!(card.right, 1200.0 - PALETTE_RIGHT_INSET);
    }

    /// A window too narrow for the card still gets one, hard against the left.
    #[test]
    fn a_narrow_window_still_gets_a_card() {
        let rows = [item("Copy")];
        let card = palette_rect(200.0, &rows, false);
        assert!(card.left >= 0.0);
        assert!(card.width() > 0.0);
    }

    /// The field does not move when the list under it grows: the card grows
    /// downwards, so what is being typed stays put.
    #[test]
    fn the_palette_field_does_not_move_with_the_list() {
        let empty = palette_field_rect(900.0);
        let rows = [item("Copy"), item("Paste"), item("Undo")];
        let card = palette_rect(900.0, &rows, false);
        assert_eq!(palette_field_rect(900.0), empty);
        assert!(card.bottom > empty.bottom, "the card grows downwards");
    }

    /// A heading is read, never clicked.
    #[test]
    fn a_palette_heading_is_not_a_target() {
        let rows = [
            PaletteRow {
                kind: PaletteRowKind::Heading,
                ..item("Go")
            },
            item("Up"),
        ];
        let heading = palette_row_rect(900.0, &rows, 0);
        assert_eq!(
            palette_row_at(heading.center_x(), heading.center_y(), 900.0, &rows),
            None
        );
        let row = palette_row_rect(900.0, &rows, 1);
        assert_eq!(
            palette_row_at(row.center_x(), row.center_y(), 900.0, &rows),
            Some(1)
        );
    }

    use super::*;

    /// The search field shares the header's trailing edge with the view
    /// switcher, one row below it. If the two ever overlapped, the field would
    /// be drawn under a control that swallows its clicks — and a drag inside
    /// it has to select text rather than picking the whole window up.
    ///
    /// Both control sides in one test on purpose: `controls_side` is process
    /// global, and two tests setting it would race each other under the test
    /// harness's threads. `search_band` is global for the same reason, so this
    /// restores it too.
    #[test]
    fn the_trailing_controls_sit_a_set_step_below_the_nav_pair() {
        // The nav pair rides the title's optical centre; the trailing
        // controls sit a fixed step lower. Read against each other across the
        // window, any drift from that step is plainly visible.
        for width in [720.0_f32, 1440.0] {
            let nav = nav_group_rect();
            let switcher = switcher_rect(width);
            assert_eq!(
                nav.center_y() + TRAILING_DROP,
                switcher.center_y(),
                "nav {nav:?} vs switcher {switcher:?} at {width}"
            );
            assert_eq!(nav.height(), switcher.height(), "and the same height");
        }
    }

    #[test]
    fn every_switcher_segment_selects_its_own_view() {
        let width = 1100.0;
        let rect = switcher_rect(width);
        let seg = rect.width() / SWITCHER_MODES.len() as f32;
        assert_eq!(SWITCHER_MODES.len(), 4);
        for (i, mode) in SWITCHER_MODES.iter().enumerate() {
            let x = rect.left + seg * (i as f32 + 0.5);
            assert_eq!(switcher_at(x, rect.center_y(), width), Some(*mode));
        }
        let cy = rect.center_y();
        assert_eq!(
            switcher_at(rect.right - 0.01, cy, width),
            Some(ViewMode::Photos)
        );
        assert_eq!(switcher_at(rect.left - 1.0, cy, width), None);
    }

    #[test]
    fn a_photos_tile_anchors_peek_to_the_whole_picture() {
        let owned = entries(3);
        let sections = vec![PhotosSection {
            title: "Today".into(),
            kind: SectionKind::Photos,
            first: 0,
            count: 3,
        }];
        let area = content_viewport(1100.0, 700.0, ViewMode::Photos);
        let photos = PhotosLayout::new(sections, &[1.5, 1.0, 0.75], area.width(), PHOTOS_ROW_H);
        let anchor = peek_anchor_in(
            1100.0,
            700.0,
            ViewMode::Photos,
            GridSections::FLAT,
            &photos,
            &pane(&owned, Some(1), 0.0),
            0,
            0.0,
            &MillerWidths::default(),
        );
        assert_eq!(anchor, photos.tile_rect(area, 1, 0.0));
        assert!(!anchor.is_empty());
        let (top, h) = item_span_in(
            1100.0,
            700.0,
            ViewMode::Photos,
            GridSections::FLAT,
            &photos,
            1,
        );
        assert_eq!(top + area.top, anchor.top);
        assert_eq!(h, anchor.height());
    }

    #[test]
    fn the_filter_strip_lays_out_and_moves_the_listing_down() {
        use otto_kit::controls_side::{self, ControlsSide};
        let restore = controls_side::side();
        set_search_band(true);
        for side in [ControlsSide::Left, ControlsSide::Right] {
            controls_side::set(side);
            for width in [720.0, 1024.0, 1600.0] {
                let band = search_band_rect(width);
                let field = search_field_rect(width);
                let [folder, everywhere] = search_scope_rects(width);

                assert!(
                    band.top >= HEADER_H && band.bottom <= header_h(),
                    "the strip is not inside the band it claims at {width}"
                );
                assert!(
                    field.right <= folder.left,
                    "field {field:?} runs into the scope pills at {width} on {side:?}"
                );
                assert!(
                    folder.right <= everywhere.left,
                    "the pills overlap at {width}"
                );
                assert!(
                    everywhere.right <= width,
                    "the pills run off the window at {width}"
                );
                assert!(
                    field.left >= sidebar_w() && field.width() > 120.0,
                    "field {field:?} is over the sidebar or too narrow at {width}"
                );

                // The strip is below the titlebar, so a drag in it is a text
                // drag rather than a window move — and the header above it is
                // still draggable.
                assert!(!is_drag_area(field.center_x(), field.center_y(), width));
                assert!(is_drag_area(field.center_x(), HEADER_H - 8.0, width));
            }
        }

        // The listing starts under the strip while it is open, and back
        // against the header once it closes.
        for mode in [ViewMode::List, ViewMode::Grid, ViewMode::Columns] {
            let open = content_viewport(1024.0, 700.0, mode).top;
            set_search_band(false);
            let shut = content_viewport(1024.0, 700.0, mode).top;
            assert_eq!(open - shut, SEARCH_BAND_H, "{mode:?}");
            set_search_band(true);
        }

        set_search_band(false);
        controls_side::set(restore);
    }

    /// Build a grid broken into runs of `sizes`, each with a heading.
    fn sectioned(sizes: &[usize]) -> GridSections {
        let mut first = 0;
        GridSections {
            sections: sizes
                .iter()
                .enumerate()
                .map(|(i, &count)| {
                    let section = GridSection {
                        header: Some(format!("Section {i}")),
                        first,
                        count,
                    };
                    first += count;
                    section
                })
                .collect(),
            slots: None,
        }
    }

    /// A heading occupies real height, so the cells under it are pushed down
    /// by exactly that much and the content grows by one heading per section.
    #[test]
    fn a_heading_pushes_its_own_cells_down_and_nothing_else() {
        let area = content_viewport(900.0, 600.0, ViewMode::Grid);
        let cols = grid_columns(area);
        let sections = sectioned(&[cols, cols]);
        let count = cols * 2;

        // The first section's first cell sits one heading below where a flat
        // grid would have put it.
        let flat_first = grid_cell_rect(area, 0, 0.0);
        let first = grid_cell_rect_in(area, &sections, 0, 0.0);
        assert_eq!(first.top - flat_first.top, GRID_HEADER_H);

        // The second section's first cell is a further heading down again.
        let second = grid_cell_rect_in(area, &sections, cols, 0.0);
        assert_eq!(second.top - first.top, cell_h() + GRID_HEADER_H);

        assert_eq!(
            grid_content_height_in(area, &sections, count),
            grid_content_height(area, count) + GRID_HEADER_H * 2.0,
        );
    }

    /// What is drawn and what is clickable cannot disagree: every cell's own
    /// centre hit-tests back to that cell, and a point in a heading band hits
    /// nothing at all.
    #[test]
    fn a_sectioned_grid_hit_tests_where_it_draws() {
        let area = content_viewport(900.0, 600.0, ViewMode::Grid);
        let sections = sectioned(&[3, 5, 1]);
        let count = 9;
        for index in 0..count {
            let cell = grid_cell_rect_in(area, &sections, index, 0.0);
            assert!(area.contains(Point::new(cell.center_x(), cell.center_y())));
            assert_eq!(
                grid_cell_at_in(
                    area,
                    &sections,
                    cell.center_x(),
                    cell.center_y(),
                    count,
                    0.0
                ),
                Some(index),
                "cell {index}"
            );
        }
        // The band the second heading occupies belongs to no cell.
        let headers = grid_section_headers(area, &sections, 0.0);
        assert_eq!(headers.len(), 3, "one heading per section");
        let (band, _) = &headers[1];
        assert_eq!(
            grid_cell_at_in(
                area,
                &sections,
                band.left + 4.0,
                band.center_y(),
                count,
                0.0
            ),
            None,
            "a click on a heading is a click on nothing"
        );
    }

    /// The visible range has to cover everything drawn in the band, headings
    /// and all, or tiles at a section boundary are simply missing.
    #[test]
    fn the_visible_range_covers_the_band_across_a_heading() {
        let area = content_viewport(900.0, 600.0, ViewMode::Grid);
        let cols = grid_columns(area);
        let sections = sectioned(&[cols, cols]);
        let count = cols * 2;
        let band = Rect::from_ltrb(area.left, area.top, area.right, area.bottom);
        let range = grid_visible_range_in(area, &sections, count, 0.0, band);
        for index in 0..count {
            let cell = grid_cell_rect_in(area, &sections, index, 0.0);
            if cell.top < band.bottom && cell.bottom > band.top {
                assert!(
                    range.contains(&index),
                    "cell {index} is drawn in the band but is outside {range:?}"
                );
            }
        }
    }

    fn crumb(label: &str, is_dir: bool) -> PathCrumb {
        PathCrumb {
            label: label.to_string(),
            icon: vec!["folder".to_string()],
            path: std::path::PathBuf::from(label),
            is_dir,
            modified: None,
        }
    }

    /// The trail runs left to right in path order, each crumb clear of the
    /// one before it, and the whole row inside the strip it is drawn on.
    #[test]
    fn the_trail_gives_way_to_the_selection_count() {
        let bar = path_bar_rect(1100.0, 700.0, 0.0);
        assert_eq!(path_bar_trail_right(bar, None), bar.right);
        let with = path_bar_trail_right(bar, Some("3 of 61 selected"));
        assert!(
            with < bar.right - 60.0,
            "the caption needs its width and padding"
        );
        assert!(with > bar.left, "the caption never eats the whole strip");
    }

    #[test]
    fn the_path_bar_lays_its_crumbs_out_in_order() {
        let crumbs = vec![
            crumb("/", true),
            crumb("home", true),
            crumb("pictures", true),
            crumb("holiday.png", false),
        ];
        let bar = path_bar_rect(1100.0, 700.0, 0.0);
        let rects = path_crumb_rects(&crumbs, 1100.0, 700.0, 0.0);

        assert_eq!(rects.len(), crumbs.len());
        assert!(rects[0].left >= bar.left);
        assert!(rects.last().unwrap().right <= bar.right);
        for pair in rects.windows(2) {
            assert!(pair[1].left > pair[0].right, "crumbs overlap: {pair:?}");
        }
        for rect in &rects {
            assert!(rect.top >= bar.top && rect.bottom <= bar.bottom);
        }
    }

    /// A path too long for the window loses its *root*, not its leaf: the
    /// file and the folder holding it are what the bar exists to say.
    #[test]
    fn an_overlong_trail_keeps_its_leaf() {
        let crumbs: Vec<PathCrumb> = std::iter::once(crumb("/", true))
            .chain((0..40).map(|i| crumb(&format!("directory-{i}"), true)))
            .collect();
        let bar = path_bar_rect(1100.0, 700.0, 0.0);
        let rects = path_crumb_rects(&crumbs, 1100.0, 700.0, 0.0);

        assert!(rects[0].left < bar.left, "the root should run off the edge");
        assert!(rects.last().unwrap().right <= bar.right);
    }

    /// Only crumbs that lead somewhere answer a click. The leaf of a file's
    /// path is a label, and the strip's empty stretch is nothing at all.
    #[test]
    fn only_a_directory_crumb_takes_a_click() {
        let crumbs = vec![crumb("/", true), crumb("holiday.png", false)];
        let rects = path_crumb_rects(&crumbs, 1100.0, 700.0, 0.0);
        let bar = path_bar_rect(1100.0, 700.0, 0.0);

        let hit = |rect: Rect| {
            path_crumb_at(
                rect.center_x(),
                rect.center_y(),
                &crumbs,
                1100.0,
                700.0,
                0.0,
            )
        };
        assert_eq!(hit(rects[0]), Some(0));
        assert_eq!(hit(rects[1]), None);
        assert_eq!(
            path_crumb_at(bar.right - 2.0, bar.center_y(), &crumbs, 1100.0, 700.0, 0.0),
            None
        );
        // Above the strip is the listing's, not the bar's.
        assert_eq!(
            path_crumb_at(
                rects[0].center_x(),
                bar.top - 4.0,
                &crumbs,
                1100.0,
                700.0,
                0.0
            ),
            None
        );
    }

    /// The rubber band's hit test has to agree with where the cells are
    /// drawn — a band around a cell's own rect catches that cell and only it.
    #[test]
    fn a_band_catches_the_cells_it_is_drawn_around() {
        let area = content_viewport(900.0, 600.0, ViewMode::Grid);
        let count = 30;
        let cell = grid_cell_rect(area, 7, 0.0);

        assert_eq!(
            grid_cells_in_rect(area, count, 0.0, cell.with_inset((1.0, 1.0))),
            vec![7]
        );

        // Widened over its neighbour, and the neighbour comes along.
        let pair = Rect::from_ltrb(
            cell.left + 1.0,
            cell.top + 1.0,
            cell.right + 4.0,
            cell.bottom - 1.0,
        );
        assert_eq!(grid_cells_in_rect(area, count, 0.0, pair), vec![7, 8]);
    }

    /// A band that touches an icon at all catches it: dragging a thin band
    /// through a row selects the row, rather than needing to enclose it.
    #[test]
    fn a_band_grazing_a_cell_still_catches_it() {
        let area = content_viewport(900.0, 600.0, ViewMode::Grid);
        let cell = grid_cell_rect(area, 3, 0.0);
        let sliver = Rect::from_ltrb(
            cell.left + 2.0,
            cell.top + 2.0,
            cell.left + 3.0,
            cell.top + 3.0,
        );

        assert_eq!(grid_cells_in_rect(area, 30, 0.0, sliver), vec![3]);
    }

    /// A band of no size catches nothing, whatever it is over — which is what
    /// makes a click on empty space mean an empty selection.
    #[test]
    fn a_band_of_no_size_catches_nothing() {
        let area = content_viewport(900.0, 600.0, ViewMode::Grid);
        let cell = grid_cell_rect(area, 2, 0.0);
        let point = Rect::from_xywh(cell.center_x(), cell.center_y(), 0.0, 0.0);

        assert!(grid_cells_in_rect(area, 30, 0.0, point).is_empty());
    }

    /// Past the last entry there is nothing to catch, however far the band is
    /// dragged into the empty part of the pane.
    #[test]
    fn a_band_below_the_last_cell_catches_nothing_more() {
        let area = content_viewport(900.0, 600.0, ViewMode::Grid);
        let below = Rect::from_ltrb(
            area.left,
            area.bottom - 40.0,
            area.right,
            area.bottom + 400.0,
        );

        assert!(grid_cells_in_rect(area, 3, 0.0, below).is_empty());
    }

    /// The drop ring takes the shape of what it outlines: rounded around a
    /// grid cell or a sidebar place, square around a column or a row band.
    #[test]
    fn the_drop_ring_follows_the_shape_it_outlines() {
        let cell = DropHighlight::Row { depth: 0, index: 3 };
        assert!(drop_ring_radius(ViewMode::Grid, cell) > 0.0);
        assert_eq!(drop_ring_radius(ViewMode::List, cell), 0.0);
        assert_eq!(drop_ring_radius(ViewMode::Columns, cell), 0.0);

        let pane = DropHighlight::Pane { depth: 0 };
        for mode in [ViewMode::List, ViewMode::Grid, ViewMode::Columns] {
            assert_eq!(drop_ring_radius(mode, pane), 0.0);
        }

        let place = DropHighlight::Place { index: 1 };
        assert!(drop_ring_radius(ViewMode::Columns, place) > 0.0);
    }

    /// A drag carries the shape of the view it started in: a cell in the icon
    /// grid, a row card everywhere else.
    #[test]
    fn the_drag_image_is_shaped_like_the_view_it_came_from() {
        assert_eq!(drag_image_size(ViewMode::Grid), (cell_w(), cell_h()));
        for mode in [ViewMode::List, ViewMode::Columns] {
            assert_eq!(drag_image_size(mode), (DRAG_IMAGE_W, DRAG_IMAGE_H));
        }
    }

    /// The open pulse starts as the icon itself and ends invisible, having
    /// grown the whole way — a ghost leaving, not a second icon appearing.
    #[test]
    fn the_open_pulse_grows_out_of_the_icon_and_fades() {
        let (scale, alpha) = open_pulse(0.0);
        assert_eq!(scale, 1.0);
        assert_eq!(alpha, 255);

        let (scale, alpha) = open_pulse(1.0);
        assert!(scale > 1.5);
        assert_eq!(alpha, 0);

        // Eased out: past halfway through the growth before halfway in time.
        let (mid, _) = open_pulse(0.5);
        assert!(mid > 1.0 + 0.6 / 2.0);
    }

    /// The grid's selection rectangle belongs to the icon: it stands a little
    /// off it on every side, and stays well inside the cell it lives in.
    #[test]
    fn a_selected_grid_icon_is_highlighted_at_icon_size() {
        let cell = grid_cell_rect(Rect::from_xywh(0.0, 0.0, 800.0, 600.0), 0, 0.0);
        let rect = grid_icon_highlight_rect(cell, cell.top + 8.0);

        assert_eq!(rect.width(), grid_icon() + GRID_ICON_INSET * 2.0);
        assert_eq!(rect.height(), rect.width());
        assert_eq!(rect.center_x(), cell.center_x());
        assert!(rect.width() < cell.width() - 20.0);
    }

    #[test]
    fn a_long_name_breaks_between_words() {
        assert_eq!(
            split_label("Holiday photos 2024", 13),
            ("Holiday".into(), "photos 2024".into())
        );
        assert_eq!(
            split_label("Quarterly report final.pdf", 13),
            ("Quarterly".into(), "report final…".into())
        );
        assert_eq!(
            split_label("draft-notes-v2.txt", 13),
            ("draft-notes-".into(), "v2.txt".into())
        );
        assert_eq!(
            split_label("IMG_20240512_183012.jpg", 13),
            ("IMG_20240512_".into(), "183012.jpg".into())
        );
        // Nowhere to break: cut where the line ends.
        assert_eq!(
            split_label("Screenshot20240512.png", 13),
            ("Screenshot202".into(), "40512.png".into())
        );
        assert_eq!(
            split_label("short.txt", 13),
            ("short.txt".into(), String::new())
        );
    }

    /// And it stops just short of the caption's pill: two points apart,
    /// with neither overlapping the other.
    #[test]
    fn the_icon_highlight_sits_just_above_the_caption_pill() {
        let cell = grid_cell_rect(Rect::from_xywh(0.0, 0.0, 800.0, 600.0), 0, 0.0);
        let icon_top = cell.top + 8.0;
        let pill_top = icon_top + grid_icon() + GRID_LABEL_GAP - GRID_LABEL_INSET;

        assert_eq!(
            pill_top - grid_icon_highlight_rect(cell, icon_top).bottom,
            GRID_LABEL_SPACING
        );
    }

    /// The first frames of the entrance are a card the size of the file's own
    /// row. The chrome is absolute, so drawing it there would fill the card
    /// with titlebar; it stays away until the card can carry it.
    #[test]
    fn a_tiny_card_carries_no_chrome() {
        let row = Rect::from_xywh(240.0, 180.0, 260.0, 24.0);
        assert_eq!(peek_chrome_opacity(row), 0.0);
    }

    /// And every panel that is actually at rest has it in full, however
    /// small the window it rests in — both ends of the ramp sit below the
    /// smallest panel the browser will lay out.
    #[test]
    fn a_resting_panel_always_has_its_titlebar() {
        for (w, h) in [(1100.0, 700.0), (320.0, 240.0), (480.0, 360.0)] {
            let panel = otto_peek::session::panel_rect(w, h);
            assert_eq!(
                peek_chrome_opacity(panel),
                1.0,
                "{w}x{h} window, panel {panel:?}"
            );
        }
    }

    /// In between it ramps rather than popping, so the strip arrives with the
    /// card instead of appearing on top of one already in motion.
    #[test]
    fn the_chrome_fades_in_as_the_card_grows() {
        let resting = otto_peek::session::panel_rect(1100.0, 700.0);
        let row = Rect::from_xywh(240.0, 180.0, 260.0, 24.0);
        let mut last = 0.0;
        for step in 0..=20 {
            let t = step as f32 / 20.0;
            let opacity = peek_chrome_opacity(otto_peek::session::entrance_at(row, resting, t));
            assert!(opacity >= last - 0.001, "went backwards at t={t}");
            last = opacity;
        }
        assert_eq!(last, 1.0);
    }

    /// The panel opens centred, and moving it moves the whole card — the
    /// close dot and the permission grid travel with it, because every piece
    /// of its geometry is derived from the rect rather than the window.
    #[test]
    fn the_info_panel_travels_with_its_rect() {
        let home = Rect::from_wh(INFO_W, INFO_H);
        let moved = Rect::from_xywh(40.0, 12.0, INFO_W, INFO_H);
        let dx = moved.left - home.left;
        let dy = moved.top - home.top;
        assert!(
            (info_close_rect(moved).left - info_close_rect(home).left - dx).abs() < 0.01,
            "the close dot stayed behind"
        );
        let (a, b) = (perm_box_rect(home, 1, 2), perm_box_rect(moved, 1, 2));
        assert!((b.left - a.left - dx).abs() < 0.01, "{a:?} {b:?}");
        assert!((b.top - a.top - dy).abs() < 0.01, "{a:?} {b:?}");
    }

    /// The strip the panel is dragged by must not sit over anything that is
    /// clicked for another reason, or a drag would toggle a permission.
    #[test]
    fn the_drag_strip_holds_nothing_clickable() {
        let sheet = Rect::from_wh(INFO_W, INFO_H);
        let strip = info_titlebar_rect(sheet);
        for who in 0..3 {
            for what in 0..3 {
                let mut box_rect = perm_box_rect(sheet, who, what);
                assert!(
                    !box_rect.intersect(strip),
                    "permission box {who},{what} is under the drag strip"
                );
            }
        }
        // The close dot is the exception: it is *in* the strip, and is
        // hit-tested before the drag.
        assert!(strip.contains(otto_kit::skia::Point::new(
            info_close_rect(sheet).center_x(),
            info_close_rect(sheet).center_y()
        )));
    }

    use crate::model::Entry;
    use otto_kit::filetype::Kind;

    /// A solid-red image of the given shape, standing in for a thumbnail.
    fn red_image(w: i32, h: i32) -> otto_kit::skia::Image {
        let info = otto_kit::skia::ImageInfo::new(
            (w, h),
            otto_kit::skia::ColorType::RGBA8888,
            otto_kit::skia::AlphaType::Premul,
            None,
        );
        let pixels: Vec<u8> = (0..w * h).flat_map(|_| [255u8, 0, 0, 255]).collect();
        otto_kit::skia::images::raster_from_data(
            &info,
            otto_kit::skia::Data::new_copy(&pixels),
            w as usize * 4,
        )
        .expect("raster image")
    }

    /// Draw one grid cell into a bitmap and hand back the pixels, so a test
    /// can ask what actually landed rather than what was meant to.
    fn grid_cell_pixels(thumb: Option<&otto_kit::skia::Image>) -> (otto_kit::skia::Surface, Rect) {
        let cell = Rect::from_xywh(0.0, 0.0, cell_w(), cell_h());
        let mut surface =
            otto_kit::skia::surfaces::raster_n32_premul((cell_w() as i32, cell_h() as i32))
                .unwrap();
        let theme = Theme::light();
        let entry = &entries(1)[0];
        surface.canvas().clear(otto_kit::skia::Color::WHITE);
        draw_grid_cell(surface.canvas(), &theme, entry, cell, false, false, thumb);
        (surface, cell)
    }

    fn pixel_at(surface: &mut otto_kit::skia::Surface, x: i32, y: i32) -> (u8, u8, u8) {
        let info = otto_kit::skia::ImageInfo::new(
            (1, 1),
            otto_kit::skia::ColorType::RGBA8888,
            otto_kit::skia::AlphaType::Unpremul,
            None,
        );
        let mut px = [0u8; 4];
        assert!(
            surface.image_snapshot().read_pixels(
                &info,
                &mut px,
                4,
                (x, y),
                otto_kit::skia::image::CachingHint::Allow
            ),
            "reading pixel at {x},{y}"
        );
        (px[0], px[1], px[2])
    }

    /// A thumbnail is drawn where the icon would have been — the picture
    /// reaches the box, rather than the type icon being drawn over or under
    /// it.
    #[test]
    fn a_grid_cell_with_a_thumbnail_draws_the_picture() {
        let image = red_image(64, 64);
        let (mut surface, cell) = grid_cell_pixels(Some(&image));

        // Centre of the icon box: a square thumbnail fills it, so this is red.
        let x = cell.center_x() as i32;
        let y = (cell.top + 8.0 + grid_icon() / 2.0) as i32;
        let (r, g, b) = pixel_at(&mut surface, x, y);
        assert!(
            r > 200 && g < 60 && b < 60,
            "expected the thumbnail at the icon box's centre, got ({r},{g},{b})"
        );
    }

    /// The picture's corners are rounded: the very corner of the box stays
    /// the background, while the middle of each edge is the picture.
    #[test]
    fn a_thumbnail_has_rounded_corners() {
        let image = red_image(64, 64);
        let mut surface = otto_kit::skia::surfaces::raster_n32_premul((64, 64)).unwrap();
        surface.canvas().clear(otto_kit::skia::Color::WHITE);
        let box_rect = Rect::from_xywh(0.0, 0.0, 64.0, 64.0);
        draw_thumbnail(surface.canvas(), &image, box_rect, false);

        for (x, y) in [(0, 0), (63, 0), (0, 63), (63, 63)] {
            let (r, g, b) = pixel_at(&mut surface, x, y);
            assert!(
                g > 200 && b > 200,
                "expected the background at corner {x},{y}, got ({r},{g},{b})"
            );
        }
        for (x, y) in [(32, 2), (2, 32), (61, 32), (32, 61)] {
            let (r, g, b) = pixel_at(&mut surface, x, y);
            assert!(
                r > 150 && g < 60 && b < 60,
                "expected the picture at edge {x},{y}, got ({r},{g},{b})"
            );
        }
    }

    /// Fitted, not filled: a wide picture keeps its proportions, so the box's
    /// top corners stay empty rather than being covered by a stretched or
    /// cropped image.
    #[test]
    fn a_wide_thumbnail_keeps_its_shape() {
        // Twice as wide as tall: fitted to the box's width, it occupies the
        // bottom half of the box and leaves the top half alone.
        let image = red_image(128, 64);
        let (mut surface, cell) = grid_cell_pixels(Some(&image));

        let icon_top = cell.top + 8.0;
        let x = cell.center_x() as i32;

        // Centred, the picture spans the middle half of the box; well inside
        // its lower part, clear of the edge the shadow under it softens.
        let inside = (icon_top + grid_icon() * 0.65) as i32;
        let (r, _, _) = pixel_at(&mut surface, x, inside);
        assert!(r > 200, "expected picture in the lower half of the box");

        // The top of the box: above a half-height picture sitting on the
        // box's baseline, so still the background.
        let above = (icon_top + 2.0) as i32;
        let (r, g, b) = pixel_at(&mut surface, x, above);
        assert!(
            r > 200 && g > 200 && b > 200,
            "a fitted wide picture must not reach the top of the box, got ({r},{g},{b})"
        );
    }

    fn entries(n: usize) -> Vec<Entry> {
        (0..n)
            .map(|i| Entry {
                name: format!("f{i}"),
                path: std::path::PathBuf::from(format!("f{i}")),
                is_dir: false,
                is_symlink: false,
                hidden: false,
                kind: Kind::Text,
                size: Some(0),
                modified: None,
                origin: None,
            })
            .collect()
    }

    fn pane<'a>(owned: &'a [Entry], cursor: Option<usize>, scroll: f32) -> PaneData<'a> {
        PaneData {
            entries: owned.iter().collect(),
            selection: None,
            cursor,
            scroll,
            bar: None,
            velocity: 0.0,
            loading: false,
            error: None,
        }
    }

    #[test]
    fn no_cursor_means_no_anchor() {
        let owned = entries(10);
        let anchor = peek_anchor(
            1100.0,
            700.0,
            ViewMode::List,
            &pane(&owned, None, 0.0),
            0,
            0.0,
            &MillerWidths::default(),
        );
        assert!(anchor.is_empty(), "expected an empty rect, got {anchor:?}");
    }

    #[test]
    fn a_visible_row_anchors_to_itself() {
        let owned = entries(10);
        let anchor = peek_anchor(
            1100.0,
            700.0,
            ViewMode::List,
            &pane(&owned, Some(0), 0.0),
            0,
            0.0,
            &MillerWidths::default(),
        );
        assert!(!anchor.is_empty());
        // Inside the window, and below the header — a real place on screen.
        assert!(anchor.top >= header_h(), "{anchor:?}");
        assert!(anchor.left >= sidebar_w(), "{anchor:?}");
        // The icon, not the row: a square the size the icon is drawn at,
        // rather than a band running the width of the file area.
        assert!((anchor.width() - ICON_SIZE).abs() < 0.5, "{anchor:?}");
        assert!((anchor.height() - ICON_SIZE).abs() < 0.5, "{anchor:?}");
    }

    /// Every mode anchors to something icon-shaped, and inside the row it
    /// belongs to — the entrance must not start from a rect the file is not
    /// actually drawn in.
    #[test]
    fn every_mode_anchors_to_a_square_inside_its_row() {
        let owned = entries(10);
        for mode in [ViewMode::List, ViewMode::Grid, ViewMode::Columns] {
            let anchor = peek_anchor(
                1100.0,
                700.0,
                mode,
                &pane(&owned, Some(0), 0.0),
                0,
                0.0,
                &MillerWidths::default(),
            );
            assert!(!anchor.is_empty(), "{mode:?}: {anchor:?}");
            assert!(
                (anchor.width() - anchor.height()).abs() < 0.5,
                "{mode:?}: {anchor:?}"
            );
            let viewport = content_viewport(1100.0, 700.0, mode);
            let mut probe = anchor;
            assert!(probe.intersect(viewport), "{mode:?}: {anchor:?}");
        }
    }

    #[test]
    fn a_row_scrolled_out_of_view_anchors_nowhere() {
        // The case that would look wrong once the zoom lands: the selection is
        // real, but it is not on screen, so there is nothing to grow from.
        let owned = entries(500);
        let anchor = peek_anchor(
            1100.0,
            700.0,
            ViewMode::List,
            &pane(&owned, Some(0), 5_000.0),
            0,
            0.0,
            &MillerWidths::default(),
        );
        assert!(anchor.is_empty(), "expected an empty rect, got {anchor:?}");
    }

    #[test]
    fn a_cursor_past_the_end_anchors_nowhere() {
        let owned = entries(3);
        let anchor = peek_anchor(
            1100.0,
            700.0,
            ViewMode::List,
            &pane(&owned, Some(9), 0.0),
            0,
            0.0,
            &MillerWidths::default(),
        );
        assert!(anchor.is_empty());
    }

    /// The band a pane of `count` rows would be asked for when the window is
    /// `height` tall and scrolled to `offset`, through the same scroll state a
    /// live pane carries.
    fn scrolled(count: usize, height: f32, offset: f32) -> ScrollState {
        let viewport = content_viewport(1100.0, height, ViewMode::List);
        let mut state = ScrollState::new(viewport);
        state.set_content_length(pane_content_height(1100.0, height, ViewMode::List, count));
        state.set_offset(offset);
        state
    }

    #[test]
    fn a_strip_offers_only_the_rows_the_band_covers() {
        let strip = RowStrip::list(1100.0, 4_000, 0.0);
        let band = content_viewport(1100.0, 700.0, ViewMode::List);
        let visible = strip.visible(band);

        // A 580pt band of 30pt rows: twenty or so, never four thousand.
        assert!(visible.len() < 30, "{visible:?}");
        assert_eq!(visible.start, 0);
        // Every row offered really does touch the band, and the ones just
        // outside it really are left out.
        for index in visible.clone() {
            let rect = strip.rect(index);
            assert!(
                rect.bottom >= band.top && rect.top <= band.bottom,
                "{index}"
            );
        }
        assert!(strip.rect(visible.end).top > band.bottom);
    }

    #[test]
    fn scrolling_moves_the_offered_rows_without_widening_them() {
        let band = content_viewport(1100.0, 700.0, ViewMode::List);
        // A thousand rows down, expressed in rows rather than points so the
        // test says what it means when the pitch changes.
        let scroll = 1_000.0 * ROW_H;
        let top = RowStrip::list(1100.0, 4_000, 0.0).visible(band);
        let deep = RowStrip::list(1100.0, 4_000, scroll).visible(band);

        assert_eq!(top.len(), deep.len());
        assert_eq!(deep.start, 1_000);
    }

    #[test]
    fn a_rubber_banded_pane_still_offers_the_rows_pulled_into_view() {
        // Overscrolled past the top: the rows are pushed down the window, and
        // the first of them must still be drawn or the pull looks like a wipe.
        let band = content_viewport(1100.0, 700.0, ViewMode::List);
        let pulled = RowStrip::list(1100.0, 4_000, -80.0).visible(band);
        assert_eq!(pulled.start, 0);
        assert!(pulled.len() > 1);
    }

    #[test]
    fn an_off_screen_miller_pane_offers_nothing() {
        let strip = RowStrip::miller(
            Rect::from_xywh(-500.0, header_h(), MILLER_W, 600.0),
            500,
            0.0,
        );
        assert!(strip.visible(Rect::new_empty()).is_empty());
    }

    #[test]
    fn the_grid_offers_whole_rows_of_cells_and_no_more() {
        let area = content_viewport(1100.0, 700.0, ViewMode::Grid);
        let band = area;
        let visible = grid_visible_range(area, 4_000, 0.0, band);
        assert!(!visible.is_empty());
        assert!(visible.len() < 100, "{visible:?}");
        for index in visible.clone() {
            let cell = grid_cell_rect(area, index, 0.0);
            assert!(
                cell.bottom >= band.top && cell.top <= band.bottom,
                "{index}"
            );
        }
    }

    #[test]
    fn the_band_a_pane_is_asked_for_matches_its_scroll_view() {
        // The band is the scroll view's own content rect, mapped back into the
        // window coordinates the rows live in — so it lands exactly on the
        // viewport the scroll view was given, scrolled or not.
        let owned = entries(4_000);
        for offset in [0.0, 900.0] {
            let state = scrolled(owned.len(), 700.0, offset);
            let mut pane = pane(&owned, None, state.offset());
            pane.bar = Some(&state);
            assert_eq!(pane.band(Rect::new_empty()), state.viewport());
        }
    }

    /// A frame over `panes`, `height` points tall and 1100 wide, with
    /// nothing else up.
    fn test_frame<'a>(
        theme: &'a Theme,
        mode: ViewMode,
        panes: Vec<PaneData<'a>>,
        height: f32,
    ) -> Frame<'a> {
        Frame {
            desk_overflow: None,
            search: None,
            index_available: true,
            search_focused: false,
            search_placeholder: "",
            search_scope: SearchScope::Folder,
            grid_sections: GridSections::FLAT,
            photos: PhotosLayout::EMPTY,
            photo_hover: None,
            photo_folders: None,
            photos_controls: None,
            photos_info: None,
            photos_info_selection: None,
            show_folders: false,
            mode_locked: false,
            trash: None,
            action_row: None,
            footer: 0.0,
            peek_close_hovered: false,
            peek_expand_hovered: false,
            peek_expanded: false,
            drop_target: None,
            marquee: None,
            path_bar: Vec::new(),
            path_bar_h: PATH_BAR_H,
            path_crumb_hover: None,
            path_bar_note: None,
            path_entry: false,
            width: 1100.0,
            height,
            theme,
            title: "Home",
            subtitle: String::new(),
            places: &[],
            selected_place: None,
            dragging_place: None,
            place_shifts: &[],
            mode,
            panes,
            active: 0,
            pan: 0.0,
            pan_bar: None,
            miller: MillerWidths::default(),
            sort: SortKey::Name,
            ascending: true,
            list_columns: ListColumnWidths::default(),
            opening: None,
            opening_stage: None,
            renaming: None,
            cut: Vec::new(),
            controls: WindowControlsState::new(),
            focused: true,
            blurred: true,
            can_go_back: false,
            can_go_forward: false,
            nav_pressed: None,
            preview: None,
            // No store: this measures the cost of drawing rows, and every
            // entry falling back to its icon is the case being counted.
            thumbs: None,
        }
    }

    /// The grid drawn with a desk overflow tile over `count` entries into a
    /// transparent surface 1100 by 700 points.
    fn draw_stacked_grid(count: usize) -> (otto_kit::skia::Surface, DeskOverflow, Rect) {
        let owned = entries(count);
        let theme = Theme::light();
        let area = content_viewport(1100.0, 700.0, ViewMode::Grid);
        let overflow = DeskOverflow::new(
            area,
            GridSections::FLAT,
            Rect::from_wh(1100.0, 700.0),
            count,
            None,
        )
        .expect("a tile");
        let mut frame = test_frame(&theme, ViewMode::Grid, vec![pane(&owned, None, 0.0)], 700.0);
        frame.desk_overflow = Some(overflow);
        let mut surface = otto_kit::skia::surfaces::raster_n32_premul((1100, 700)).unwrap();
        surface.canvas().clear(Color::TRANSPARENT);
        draw_grid(surface.canvas(), &frame);
        (surface, overflow, area)
    }

    fn pixel(surface: &mut otto_kit::skia::Surface, x: f32, y: f32) -> Color {
        let image = surface.image_snapshot();
        let info = otto_kit::skia::ImageInfo::new(
            (1, 1),
            otto_kit::skia::ColorType::RGBA8888,
            otto_kit::skia::AlphaType::Unpremul,
            None,
        );
        let mut bytes = [0u8; 4];
        assert!(image.read_pixels(
            &info,
            &mut bytes,
            4,
            (x as i32, y as i32),
            otto_kit::skia::image::CachingHint::Allow,
        ));
        Color::from_argb(bytes[3], bytes[0], bytes[1], bytes[2])
    }

    /// The tile carries its count on an accent badge over its icon, and the
    /// grid draws nothing past it.
    #[test]
    fn the_tile_shows_its_count_and_the_grid_stops_there() {
        let capacity = grid_capacity(content_viewport(1100.0, 700.0, ViewMode::Grid));
        // Six in the tile: one digit, so the badge is a round dot.
        let (mut surface, overflow, area) = draw_stacked_grid(capacity + 5);
        assert_eq!(overflow.tile.count, 6);
        let cell = overflow.cell();
        let icon = grid_icon();
        let right = cell.center_x() + icon / 2.0;
        let top = cell.top + 8.0;
        // The top of the dot, clear of the digit in its middle.
        let badge = pixel(
            &mut surface,
            right + 6.0 - TILE_BADGE_H / 2.0,
            top - 6.0 + 3.0,
        );
        assert_eq!(badge, Theme::light().accent, "{badge:?}");
        // The tile ends the last row that fits whole.
        assert_eq!((overflow.tile.first + 1) % grid_columns(area), 0);
        let below = grid_cell_rect(area, overflow.tile.first + 1, 0.0);
        assert!(below.bottom > area.bottom + 0.5);
    }

    /// The badge's digits are centred on their own ink, one digit or two,
    /// not on the line box or from their left edge.
    #[test]
    fn the_badge_count_is_centred_on_its_ink() {
        let font = styles::FOOTNOTE_EMPHASIZED.font();
        for count in [6, 42, 1234] {
            let text = tile_badge_text(count);
            let origin = tile_badge_origin(&font, &text, 100.0, 50.0);
            let (_, ink) = font.measure_str(&text, None);
            let placed = ink.with_offset((origin.x, origin.y));
            assert!(
                (placed.center_x() - 100.0).abs() < 0.01,
                "{text}: {placed:?}"
            );
            assert!(
                (placed.center_y() - 50.0).abs() < 0.01,
                "{text}: {placed:?}"
            );
        }
    }

    /// The open overflow panel is no longer drawn into the desk's own
    /// surface: the grid under where it opens stays the grid.
    #[test]
    fn the_desk_draws_no_overflow_panel_of_its_own() {
        let capacity = grid_capacity(content_viewport(1100.0, 700.0, ViewMode::Grid));
        let owned = entries(capacity + 20);
        let theme = Theme::light();
        let area = content_viewport(1100.0, 700.0, ViewMode::Grid);
        let surface_rect = Rect::from_wh(1100.0, 700.0);
        let open = DeskOverflow::new(
            area,
            GridSections::FLAT,
            surface_rect,
            owned.len(),
            Some(0.0),
        )
        .unwrap();
        let closed =
            DeskOverflow::new(area, GridSections::FLAT, surface_rect, owned.len(), None).unwrap();
        let draw = |overflow: DeskOverflow| {
            let mut frame =
                test_frame(&theme, ViewMode::Grid, vec![pane(&owned, None, 0.0)], 700.0);
            frame.desk_overflow = Some(overflow);
            let mut surface = otto_kit::skia::surfaces::raster_n32_premul((1100, 700)).unwrap();
            surface.canvas().clear(Color::TRANSPARENT);
            draw_grid(surface.canvas(), &frame);
            surface
        };
        let (panel, _) = open.panel.unwrap();
        let (x, y) = (panel.rect.left + 4.0, panel.rect.center_y());
        assert_eq!(pixel(&mut draw(open), x, y), pixel(&mut draw(closed), x, y));
    }

    /// Drawn on its own surface, the panel lays its dark ground and shows
    /// two whole rows.
    #[test]
    fn the_overflow_panel_draws_its_ground() {
        let capacity = grid_capacity(content_viewport(1100.0, 700.0, ViewMode::Grid));
        let owned = entries(capacity + 20);
        let theme = Theme::light();
        let area = content_viewport(1100.0, 700.0, ViewMode::Grid);
        let overflow = DeskOverflow::new(
            area,
            GridSections::FLAT,
            Rect::from_wh(1100.0, 700.0),
            owned.len(),
            Some(0.0),
        )
        .unwrap();
        let (panel, _) = overflow.panel.unwrap();
        assert_eq!(
            panel.rect.height(),
            2.0 * cell_h() + crate::desk::PANEL_PAD * 2.0
        );
        let mut frame = test_frame(&theme, ViewMode::Grid, vec![pane(&owned, None, 0.0)], 700.0);
        frame.desk_overflow = Some(overflow);
        let mut scroll = ScrollState::new(panel.rect);
        scroll.set_content_length(panel.content_h);
        let mut surface = otto_kit::skia::surfaces::raster_n32_premul((1100, 700)).unwrap();
        surface.canvas().clear(Color::TRANSPARENT);
        draw_overflow_panel(surface.canvas(), &frame, &scroll);
        let ground = pixel(&mut surface, panel.rect.left + 4.0, panel.rect.center_y());
        assert!(ground.a() >= 140, "{ground:?}");
        assert!(
            ground.r() < 60 && ground.g() < 60 && ground.b() < 60,
            "{ground:?}"
        );
    }

    /// Draw ops `draw_list` emits for one window height, scrolled to `offset`.
    fn list_ops(owned: &[Entry], height: f32, offset: f32) -> usize {
        let state = scrolled(owned.len(), height, offset);
        let mut data = pane(owned, None, state.offset());
        data.bar = Some(&state);

        let theme = Theme::light();
        let frame = test_frame(&theme, ViewMode::List, vec![data], height);

        let mut recorder = otto_kit::skia::PictureRecorder::new();
        let canvas = recorder.begin_recording(Rect::from_wh(1100.0, height), false);
        draw_list(canvas, &frame);
        recorder
            .finish_recording_as_picture(None)
            .expect("recorded picture")
            .approximate_op_count()
    }

    #[test]
    fn a_scrolled_tall_listing_draws_far_less_than_the_whole_of_it() {
        let owned = entries(3_000);
        // A window tall enough to hold every row is the "draw it all" case:
        // the band covers the whole content, so nothing is skipped.
        let whole = header_h() + COLUMNS_H + content_height(owned.len());

        let all = list_ops(&owned, whole, 0.0);
        let windowed = list_ops(&owned, 700.0, 15_000.0);

        assert!(
            windowed * 20 < all,
            "a 700pt window into 3000 rows cost {windowed} ops against {all} for all of them"
        );
    }

    #[test]
    fn a_miller_column_panned_off_screen_anchors_nowhere() {
        let owned = entries(10);
        let anchor = peek_anchor(
            1100.0,
            700.0,
            ViewMode::Columns,
            &pane(&owned, Some(0), 0.0),
            0,
            5_000.0,
            &MillerWidths::default(),
        );
        assert!(anchor.is_empty(), "expected an empty rect, got {anchor:?}");
    }

    /// The English label fits the room the row was built around, so its field
    /// must not move; a translation that does not fit takes the room it needs.
    #[test]
    fn the_name_field_only_moves_for_a_label_that_does_not_fit() {
        assert_eq!(label_gutter(0.0), FOOTER_NAME_LABEL_W);
        assert_eq!(
            label_gutter(FOOTER_NAME_LABEL_W - 20.0),
            FOOTER_NAME_LABEL_W
        );
        assert_eq!(
            label_gutter(FOOTER_NAME_LABEL_W + 30.0),
            FOOTER_NAME_LABEL_W + 30.0 + FOOTER_NAME_LABEL_GAP
        );
    }
}

#[cfg(test)]
mod switcher_tests {
    use super::{switcher_at, switcher_glyph, switcher_rect, SWITCHER_MODES};

    /// Every glyph the toolbar asks for is in the repository's Solar set: a
    /// name that drifts from `icons.list` would otherwise fall back to the
    /// drawn stand-ins without a word. The repository's copy, not the lookup,
    /// which prefers an installed set that may predate this checkout.
    #[test]
    fn the_toolbar_glyphs_are_in_the_solar_set() {
        let set = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../resources/icons/solar/linear");
        let names = SWITCHER_MODES
            .iter()
            .map(|mode| switcher_glyph(*mode))
            .chain([
                "go-previous-symbolic",
                "go-next-symbolic",
                "folder-new-symbolic",
                "go-down-symbolic",
                "go-up-symbolic",
            ]);
        for name in names {
            assert!(
                set.join(format!("{name}.svg")).is_file(),
                "{name} is not in the Solar set"
            );
        }
    }

    /// Each segment's press selects the mode drawn in it.
    #[test]
    fn each_segment_selects_its_own_view() {
        let rect = switcher_rect(1100.0);
        let seg = rect.width() / SWITCHER_MODES.len() as f32;
        for (index, mode) in SWITCHER_MODES.iter().enumerate() {
            let x = rect.left + seg * (index as f32 + 0.5);
            assert_eq!(switcher_at(x, rect.center_y(), 1100.0), Some(*mode));
        }
        assert_eq!(switcher_at(rect.left - 1.0, rect.center_y(), 1100.0), None);
    }
}
