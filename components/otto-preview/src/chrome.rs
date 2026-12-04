//! The window's own chrome: one header with the traffic lights, the file's
//! name over a line about it, and the tools along one row.
//!
//! Geometry and drawing live side by side so a press is always tested against
//! the rects that were painted. Everything is in logical points with the
//! window's top-left at the origin.

// Rust guideline compliant 2026-02-21

use otto_kit::common::Renderable;
use otto_kit::components::titlebar::{
    DecorationVariant, WindowControl, WindowControls, WindowDecoration,
};
use otto_kit::controls_side::ControlsSide;
use otto_kit::icons::{self, SolarStyle};
use otto_kit::prelude::*;
use otto_kit::skia::{BlurStyle, Contains, MaskFilter, PaintStyle, PathBuilder, Point, RRect};
use otto_kit::typography::ellipsize;

use otto_kit::components::tooltip::Tip;

use crate::commands::Command;
use crate::editing::StripHit;
use crate::viewer::Viewer;

/// The header's height.
pub const HEADER_H: f32 = 62.0;
/// The centre line of the tools' row.
const CONTROL_CY: f32 = 24.0;
/// Optical centres of the title and of the line under it.
const TITLE_CY: f32 = 23.0;
const SUBTITLE_CY: f32 = 42.0;
/// A tool button, square around its glyph.
pub const BUTTON: f32 = 30.0;
/// The corner radius of a button and of a group's capsule.
pub const RADIUS: f32 = 8.0;
/// How far a seam between two buttons of a group stops short of its ends.
const SEAM_INSET: f32 = 7.0;
/// Between two groups.
const GROUP_GAP: f32 = 8.0;
/// From the window's trailing edge, and its leading edge without lights, to
/// the nearest control.
const EDGE: f32 = 12.0;
/// Between the lights and the first control after them.
const LIGHTS_GAP: f32 = 14.0;
/// Between the sidebar button and the title.
const TITLE_GAP: f32 = 10.0;
/// The least room the title keeps before tools start to leave the header.
const TITLE_MIN: f32 = 80.0;
/// The page counter between the two page buttons.
const PAGE_LABEL_W: f32 = 64.0;
/// The zoom level between the zoom-out and zoom-in buttons.
const ZOOM_LABEL_W: f32 = 48.0;
/// A glyph's side inside a button.
pub const GLYPH: f32 = 17.0;
/// A linear glyph's stroke in the Solar set's 24-unit grid.
pub const GLYPH_STROKE: f32 = 1.75;
/// The shadow the header casts on what is under it: its blur, how far down
/// it falls, and its share of the theme's shadow colour.
const SHADOW_SIGMA: f32 = 4.0;
const SHADOW_OFFSET: f32 = 1.5;
const SHADOW_SHARE: f32 = 0.35;
/// How strongly the accent tints a toggle that is on.
const ON_ALPHA: u8 = 40;

/// A toolbar button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    ZoomOut,
    ZoomFit,
    ZoomIn,
    PreviousPage,
    NextPage,
    /// Shows or hides the pages sidebar.
    Sidebar,
    /// Shows or hides the chat beside the document.
    Chat,
    /// Turns drawing marks on the document on or off.
    Mark,
    /// Hides or shows the marks, the person's and the agent's.
    ShowMarks,
    /// Steps the file back a version.
    Undo,
    /// Steps the file forward again.
    Redo,
    /// Shows or hides the markup strip: filling and marking up a PDF.
    Markup,
    /// Writes the PDF's changes over the file; shown while there are any.
    Save,
}

/// Which of the optional tools the header carries.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ToolSet {
    /// The preview has pages to turn.
    pub paged: bool,
    /// The preview is a document with a pages sidebar.
    pub sidebar: bool,
    /// There are versions or edits to step through.
    pub versions: bool,
    /// The document can be marked up.
    pub markup: bool,
    /// The document holds changes the file doesn't.
    pub unsaved: bool,
    /// The chat is open, so there is an agent to point things out to: the
    /// pen shows.
    pub pen: bool,
    /// There are marks to show or hide: the eye shows.
    pub show_marks: bool,
}

/// Related buttons on one capsule, with a seam between neighbours.
#[derive(Debug, Clone)]
pub struct Group {
    pub rect: Rect,
    /// Where each seam runs, across the capsule.
    pub seams: Vec<f32>,
}

/// Where the header's controls sit for one window width.
#[derive(Debug, Clone)]
pub struct ToolbarLayout {
    pub buttons: Vec<(Tool, Rect)>,
    pub groups: Vec<Group>,
    /// The page counter's box, when the page controls fit.
    pub page_label: Option<Rect>,
    /// The zoom level's box, when the zoom controls fit.
    pub zoom_label: Option<Rect>,
    /// The traffic lights, unless the window goes without.
    pub lights: Option<WindowControls>,
    /// The span the title and the line under it may fill.
    pub title: (f32, f32),
    /// Where the chat's span starts, while its button sits over the panel:
    /// the header's seam above the panel's edge.
    pub seam: Option<f32>,
}

impl ToolbarLayout {
    /// Lay `cells` out as one group ending at `right`, and return where it
    /// starts.
    fn place(&mut self, cells: &[Cell], right: f32) -> f32 {
        let top = CONTROL_CY - BUTTON / 2.0;
        let group_left = right - group_width(cells);
        let mut x = group_left;
        let mut seams = Vec::new();
        for cell in cells {
            let rect = Rect::from_xywh(x, top, cell.width(), BUTTON);
            match *cell {
                Cell::Button(tool) => self.buttons.push((tool, rect)),
                Cell::PageLabel => self.page_label = Some(rect),
                Cell::ZoomLabel => self.zoom_label = Some(rect),
                Cell::Seam => seams.push(x),
            }
            x += cell.width();
        }
        self.groups.push(Group {
            rect: Rect::from_xywh(group_left, top, x - group_left, BUTTON),
            seams,
        });
        group_left
    }

    /// The button under a window-local point.
    pub fn tool_at(&self, x: f32, y: f32) -> Option<Tool> {
        self.buttons
            .iter()
            .find(|(_, rect)| rect.contains(Point::new(x, y)))
            .map(|(tool, _)| *tool)
    }
}

/// The box the preview is drawn in: the whole window under the header.
pub fn content_rect(width: f32, height: f32) -> Rect {
    Rect::from_ltrb(0.0, HEADER_H, width.max(1.0), height.max(HEADER_H + 1.0))
}

/// The traffic lights for the decoration the window wears, at the end of the
/// header the desktop puts them.
///
/// In the corner every sidebar window gives them, so they sit where they
/// do in Files and Settings.
fn lights(width: f32, variant: DecorationVariant, side: ControlsSide) -> Option<WindowControls> {
    if variant == DecorationVariant::Hidden {
        return None;
    }
    let size = WindowDecoration::control_size_for(variant);
    let controls = WindowControls::new().with_size(size);
    let (x, y) = WindowDecoration::sidebar_controls_origin(variant);
    Some(match side {
        ControlsSide::Left => controls.at(x, y),
        ControlsSide::Right => {
            let w = controls.width();
            controls.at(width - x - w, y).with_reversed(true)
        }
    })
}

/// The tip for the control under a window-local point: a header button,
/// a markup tool or the strip's bin. None while something covers the
/// controls or the pointer is busy dragging.
pub fn tip_at(viewer: &Viewer, at: Point) -> Option<Tip> {
    let covered =
        viewer.signature_card.is_some() || viewer.shortcuts_open || viewer.question.is_some();
    let busy =
        viewer.drag.is_some() || viewer.chat_resizing || viewer.edit_busy() || viewer.mark_busy();
    if covered || busy {
        return None;
    }
    if let Some((tool, rect)) = viewer
        .toolbar()
        .buttons
        .into_iter()
        .find(|(_, rect)| rect.contains(at))
    {
        return Some(Command::for_tool(tool).tip(rect));
    }
    let strip = viewer.strip()?;
    match strip.hit(at)? {
        StripHit::Tool(tool) => {
            let rect = strip
                .tools
                .iter()
                .find(|(each, _)| *each == tool)
                .map(|(_, rect)| *rect)?;
            Some(Command::for_markup_tool(tool).tip(rect))
        }
        StripHit::Delete => Some(Command::DeleteSelection.tip(strip.delete)),
        StripHit::Color(_) => None,
    }
}

/// The traffic light under a window-local point.
pub fn control_at(viewer: &Viewer, x: f32, y: f32) -> Option<WindowControl> {
    viewer.toolbar().lights?.control_at(x, y)
}

/// One run of buttons and labels laid along the row, right to left.
#[derive(Debug, Clone, Copy)]
enum Cell {
    Button(Tool),
    PageLabel,
    ZoomLabel,
    Seam,
}

impl Cell {
    fn width(self) -> f32 {
        match self {
            Self::Button(_) => BUTTON,
            Self::PageLabel => PAGE_LABEL_W,
            Self::ZoomLabel => ZOOM_LABEL_W,
            Self::Seam => 0.0,
        }
    }
}

/// The trailing groups, nearest the trailing edge first; each lists its
/// cells left to right.
fn trailing_groups(tools: ToolSet) -> Vec<Vec<Cell>> {
    use Cell::{Button, Seam};
    let mut groups = vec![vec![Button(Tool::Chat)]];
    let present = [
        (tools.markup, Tool::Markup),
        (tools.show_marks, Tool::ShowMarks),
        (tools.pen, Tool::Mark),
    ];
    let mut marks = Vec::with_capacity(5);
    for tool in present
        .into_iter()
        .filter_map(|(shown, tool)| shown.then_some(tool))
    {
        if !marks.is_empty() {
            marks.push(Seam);
        }
        marks.push(Button(tool));
    }
    if !marks.is_empty() {
        groups.push(marks);
    }
    if tools.versions {
        groups.push(vec![Button(Tool::Undo), Seam, Button(Tool::Redo)]);
    }
    if tools.unsaved {
        groups.push(vec![Button(Tool::Save)]);
    }
    groups
}

/// The groups that leave first when the title runs out of room: zoom, then
/// the pages. Both stay a key press away.
fn optional_groups(tools: ToolSet) -> Vec<Vec<Cell>> {
    use Cell::{Button, PageLabel, Seam, ZoomLabel};
    let mut groups = vec![vec![
        Button(Tool::ZoomOut),
        ZoomLabel,
        Button(Tool::ZoomIn),
        Seam,
        Button(Tool::ZoomFit),
    ]];
    if tools.paged {
        groups.push(vec![
            Button(Tool::PreviousPage),
            PageLabel,
            Button(Tool::NextPage),
        ]);
    }
    groups
}

fn group_width(cells: &[Cell]) -> f32 {
    cells.iter().map(|cell| cell.width()).sum()
}

/// Lay the header out for a window `width` points wide; `chat_left` is the
/// chat panel's leading edge while it shows.
///
/// The lights lead, then the sidebar button when the preview has pages, then
/// the title. The tools run along one row from the trailing edge:
/// the chat, the marks, undo and redo, save, zoom and the pages. While the
/// chat shows, its button sits over the panel at the trailing edge and the
/// document's tools end where the document does. When there is too little
/// room for all of them and a readable title, the zoom and then the page
/// controls go first. A document column too narrow for its tools and a
/// readable title puts them back along the whole row.
pub fn toolbar_layout(
    width: f32,
    variant: DecorationVariant,
    side: ControlsSide,
    tools: ToolSet,
    chat_left: Option<f32>,
) -> ToolbarLayout {
    let lights = lights(width, variant, side);
    let lights_w = lights.as_ref().map_or(0.0, WindowControls::width);

    let mut layout = ToolbarLayout {
        buttons: Vec::with_capacity(14),
        groups: Vec::with_capacity(6),
        page_label: None,
        zoom_label: None,
        lights: None,
        title: (0.0, 0.0),
        seam: None,
    };

    // The leading edge: the lights when they sit there, then the sidebar.
    let mut left = match (side, &lights) {
        (ControlsSide::Left, Some(lights)) => lights.x + lights_w + LIGHTS_GAP,
        _ => EDGE,
    };
    if tools.sidebar {
        layout.place(&[Cell::Button(Tool::Sidebar)], left + BUTTON);
        left += BUTTON + TITLE_GAP;
    }

    // The trailing edge, clear of the lights when they sit there.
    let right_edge = match (side, &lights) {
        (ControlsSide::Right, Some(lights)) => lights.x - LIGHTS_GAP,
        _ => width - EDGE,
    };

    let needed = |run: &[Vec<Cell>]| {
        run.iter().map(|cells| group_width(cells)).sum::<f32>()
            + GROUP_GAP * run.len().saturating_sub(1) as f32
    };
    let room = |right: f32, run: &[Vec<Cell>]| right - needed(run) - GROUP_GAP - left;

    // The chat's button heads the trailing groups; with the panel showing it
    // takes a span of its own over it, when the document's column has room
    // for the rest.
    let mut run = trailing_groups(tools);
    let chat = run.remove(0);
    let docked = chat_left
        .filter(|&chat_left| {
            room(chat_left - EDGE, &run) >= TITLE_MIN
                && right_edge - group_width(&chat) >= chat_left + EDGE
        })
        .map(|chat_left| chat_left - EDGE);
    let doc_right = match docked {
        Some(doc_right) => {
            layout.place(&chat, right_edge);
            layout.seam = Some(doc_right + EDGE);
            doc_right
        }
        None => {
            run.insert(0, chat);
            right_edge
        }
    };

    // Take the optional groups only while the title keeps its room.
    for group in optional_groups(tools) {
        run.push(group);
        if room(doc_right, &run) < TITLE_MIN {
            run.pop();
            break;
        }
    }

    let mut x = doc_right;
    for cells in &run {
        x = layout.place(cells, x) - GROUP_GAP;
    }

    layout.lights = lights;
    layout.title = (left, x.max(left));
    layout
}

/// The header's ground, as the window's titlebar would paint it.
fn header_ground(viewer: &Viewer) -> Color {
    WindowDecoration::new(String::new(), viewer.size.0)
        .with_variant(viewer.variant)
        .with_active(viewer.active)
        .with_dark(viewer.dark())
        .material_tint(false)
}

/// The line under the title: the kind of file, its pages, its size, and
/// whether it holds changes not yet saved.
fn subtitle(viewer: &Viewer) -> String {
    let mut parts = Vec::with_capacity(4);
    if let Some(kind) = viewer.path.extension() {
        parts.push(kind.to_string_lossy().to_uppercase());
    }
    if let Some((_, pages)) = viewer.page_status() {
        parts.push(otto_kit::t_owned!(
            "studio-subtitle-pages",
            count = f64::from(pages)
        ));
    }
    if let Some(bytes) = viewer.stamp.map(|stamp| stamp.bytes()) {
        parts.push(otto_kit::format::file_size(bytes));
    }
    if viewer.unsaved() {
        parts.push(otto_kit::t_owned!("studio-subtitle-edited"));
    }
    parts.join(" · ")
}

/// Paint the header over the top of the window, and the markup strip under
/// it while it shows.
pub fn draw(canvas: &Canvas, viewer: &Viewer, theme: &Theme) {
    let (width, _) = viewer.size;
    crate::sidebar::draw(canvas, viewer, theme);

    // The shadows first, so the header and the strip cover all of them but
    // what falls below them. The strip's falls only under its own span.
    draw_shadow(canvas, theme, width, HEADER_H);
    if let Some(strip) = viewer.strip() {
        canvas.save();
        canvas.clip_rect(
            Rect::from_ltrb(0.0, 0.0, strip.rect.right, viewer.size.1),
            None,
            true,
        );
        draw_shadow(canvas, theme, width, strip.rect.bottom);
        canvas.restore();
    }

    let ground = header_ground(viewer);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(ground);
    canvas.draw_rect(Rect::from_wh(width, HEADER_H), &paint);
    paint.set_color(theme.fill_tertiary);
    canvas.draw_rect(
        Rect::from_ltrb(0.0, HEADER_H - 1.0, width, HEADER_H),
        &paint,
    );
    crate::editing::draw_strip(canvas, viewer, theme, ground);

    let layout = viewer.toolbar();
    if let Some(lights) = layout.lights.clone() {
        viewer
            .controls
            .apply(lights.with_active(viewer.active).with_dark(viewer.dark()))
            .render(canvas);
    }

    if let Some(x) = layout.seam {
        // In line with the hairline the chat draws down its leading edge.
        paint.set_color(theme.hairline);
        canvas.draw_rect(Rect::from_ltrb(x, 0.0, x + 1.0, HEADER_H), &paint);
    }

    draw_title(canvas, viewer, theme, layout.title);

    for group in &layout.groups {
        draw_capsule(canvas, theme, group);
    }
    for (tool, rect) in &layout.buttons {
        let enabled = viewer.tool_enabled(*tool);
        let hovered = enabled && viewer.hovered_tool == Some(*tool);
        let held = hovered && viewer.pressed_tool == Some(*tool);
        // Toggles stay lit while what they show is showing.
        let on = match tool {
            Tool::Sidebar => viewer.sidebar_open(),
            Tool::Chat => viewer.chat_open,
            Tool::Mark => viewer.marking,
            Tool::ShowMarks => viewer.marks_hidden,
            Tool::Markup => viewer.markup.is_some(),
            _ => false,
        };
        let state = ButtonState {
            enabled,
            hovered,
            held,
            on,
        };
        draw_button(canvas, theme, *rect, state);
        draw_tool_glyph(canvas, theme, *rect, *tool, state);
    }

    if let (Some(rect), Some(percent)) = (layout.zoom_label, viewer.zoom_percent()) {
        draw_cell_label(canvas, theme, rect, format!("{percent}%"));
    }
    if let (Some(rect), Some((page, pages))) = (layout.page_label, viewer.page_status()) {
        let text = otto_kit::t_owned!(
            "peek-page-of",
            page = page.to_string(),
            pages = pages.to_string()
        );
        draw_cell_label(canvas, theme, rect, text);
    }
}

/// A soft shadow along `bottom`, falling onto the document and the sidebar.
fn draw_shadow(canvas: &Canvas, theme: &Theme, width: f32, bottom: f32) {
    let alpha = (f32::from(theme.shadow.a()) * SHADOW_SHARE).round() as u8;
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(theme.shadow.with_a(alpha));
    paint.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, SHADOW_SIGMA, false));
    // Wider than the window, so the blur doesn't fade at its sides.
    let reach = 3.0 * SHADOW_SIGMA;
    let rect = Rect::from_ltrb(
        -reach,
        bottom - reach,
        width + reach,
        bottom + SHADOW_OFFSET,
    );
    canvas.draw_rect(rect, &paint);
}

/// The file's name, and the line about it under it, in `span`.
fn draw_title(canvas: &Canvas, viewer: &Viewer, theme: &Theme, (left, right): (f32, f32)) {
    let room = right - left;
    if room <= 0.0 {
        return;
    }
    // A step down the text scale's tone while the window is in the
    // background, as the Files browser does.
    let (title_color, subtitle_color) = if viewer.active {
        (theme.text_primary, theme.text_secondary)
    } else {
        (theme.text_secondary, theme.text_tertiary)
    };
    let title_style = styles::TITLE_3_EMPHASIZED;
    Label::new(ellipsize(&title_style.font(), &viewer.name, room))
        .with_style(title_style)
        .with_color(title_color)
        .centered_on(left, TITLE_CY)
        .render(canvas);
    let subtitle_style = styles::SUBHEADLINE;
    Label::new(ellipsize(&subtitle_style.font(), &subtitle(viewer), room))
        .with_style(subtitle_style)
        .with_color(subtitle_color)
        .centered_on(left, SUBTITLE_CY)
        .render(canvas);
}

/// A number inside a capsule: the zoom level or the page counter.
fn draw_cell_label(canvas: &Canvas, theme: &Theme, rect: Rect, text: String) {
    Label::new(text)
        .with_style(styles::SUBHEADLINE_EMPHASIZED)
        .with_color(theme.text_primary)
        .centered_at(rect.center_x(), rect.center_y())
        .render(canvas);
}

/// How a button is drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ButtonState {
    pub enabled: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// The pointer is holding it down.
    pub held: bool,
    /// A toggle that is on, or a tool that is chosen.
    pub on: bool,
}

impl ButtonState {
    /// The glyph's colour: the accent while on, faded while disabled.
    pub fn ink(self, theme: &Theme) -> Color {
        match (self.enabled, self.on) {
            (false, _) => theme.text_tertiary,
            (true, true) => theme.accent,
            (true, false) => theme.text_primary,
        }
    }
}

/// A group's resting ground, and the seams between its buttons.
pub fn draw_capsule(canvas: &Canvas, theme: &Theme, group: &Group) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(theme.control_track);
    canvas.draw_rrect(RRect::new_rect_xy(group.rect, RADIUS, RADIUS), &paint);
    paint.set_color(theme.fill_secondary);
    paint.set_stroke_width(1.0);
    for &x in &group.seams {
        canvas.draw_line(
            Point::new(x, group.rect.top + SEAM_INSET),
            Point::new(x, group.rect.bottom - SEAM_INSET),
            &paint,
        );
    }
}

/// The tint over one button of a capsule: the accent while on, darker while
/// held or under the pointer.
pub fn draw_button(canvas: &Canvas, theme: &Theme, rect: Rect, state: ButtonState) {
    let tint = if state.on {
        Some(theme.accent.with_a(ON_ALPHA))
    } else if state.held {
        Some(theme.fill_secondary)
    } else if state.hovered {
        Some(theme.fill_tertiary)
    } else {
        None
    };
    let Some(tint) = tint else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(tint);
    canvas.draw_rrect(RRect::new_rect_xy(rect, RADIUS, RADIUS), &paint);
}

/// Otto's Solar glyph `name`, [`GLYPH`] points square in the middle of
/// `rect`: filled when `bold`, else at [`GLYPH_STROKE`]. Whether the set had
/// it.
pub fn draw_glyph(canvas: &Canvas, name: &str, rect: Rect, color: Color, bold: bool) -> bool {
    let style = if bold {
        SolarStyle::Bold
    } else {
        SolarStyle::Linear
    };
    // Rasterised in the canvas's device pixels, so it stays sharp on a
    // scaled output.
    let scale = canvas.local_to_device_as_3x3().scale_x().abs().max(1.0);
    let px = (GLYPH * scale).round() as i32;
    let Some(image) = icons::solar_icon_with_stroke(name, px, style, color, GLYPH_STROKE) else {
        return false;
    };
    let dst = Rect::from_xywh(
        rect.center_x() - GLYPH / 2.0,
        rect.center_y() - GLYPH / 2.0,
        GLYPH,
        GLYPH,
    );
    icons::draw_icon(canvas, &image, dst, &Paint::default());
    true
}

fn draw_tool_glyph(canvas: &Canvas, theme: &Theme, rect: Rect, tool: Tool, state: ButtonState) {
    let color = state.ink(theme);
    // Filled while on, so a toggle reads by its shape as well as its tint.
    if draw_glyph(canvas, solar_name(tool), rect, color, state.on) {
        return;
    }
    let dst = Rect::from_xywh(
        rect.center_x() - GLYPH / 2.0,
        rect.center_y() - GLYPH / 2.0,
        GLYPH,
        GLYPH,
    );
    match tool {
        // Crossed out while the marks are hidden, which is when it is on.
        Tool::ShowMarks => draw_eye_glyph(canvas, dst, color, state.on),
        _ => draw_fallback_glyph(canvas, dst, tool, color),
    }
}

/// Otto's own Solar glyph for a tool: themes disagree on what these icons
/// are, and few have them all.
fn solar_name(tool: Tool) -> &'static str {
    match tool {
        Tool::ZoomOut => "zoom-out-symbolic",
        Tool::ZoomFit => "zoom-fit-best-symbolic",
        Tool::ZoomIn => "zoom-in-symbolic",
        Tool::PreviousPage => "go-up-symbolic",
        Tool::NextPage => "go-down-symbolic",
        Tool::Undo => "edit-undo-symbolic",
        Tool::Redo => "edit-redo-symbolic",
        Tool::Save => "document-save-symbolic",
        Tool::Sidebar => "otto-sidebar-symbolic",
        Tool::Chat => "otto-chat-symbolic",
        Tool::Mark => "otto-agent-pen-symbolic",
        Tool::ShowMarks => "otto-show-marks-symbolic",
        Tool::Markup => "otto-markup-symbolic",
    }
}

/// A plain drawn glyph for when neither Otto's set nor the theme has the
/// tool's art.
fn draw_fallback_glyph(canvas: &Canvas, dst: Rect, tool: Tool, color: Color) {
    let mut stroke = Paint::default();
    stroke.set_anti_alias(true);
    stroke.set_style(PaintStyle::Stroke);
    stroke.set_stroke_width(1.5);
    stroke.set_stroke_cap(otto_kit::skia::PaintCap::Round);
    stroke.set_color(color);
    let r = dst.with_inset((2.0, 2.0));
    let (cx, cy) = (r.center_x(), r.center_y());
    let mut path = PathBuilder::new();
    match tool {
        Tool::ZoomOut | Tool::ZoomIn => {
            path.move_to((r.left, cy));
            path.line_to((r.right, cy));
            if tool == Tool::ZoomIn {
                path.move_to((cx, r.top));
                path.line_to((cx, r.bottom));
            }
        }
        Tool::ZoomFit => {
            // Four corner brackets: the picture's frame.
            let arm = r.width() * 0.3;
            for (x, y, dx, dy) in [
                (r.left, r.top, 1.0, 1.0),
                (r.right, r.top, -1.0, 1.0),
                (r.left, r.bottom, 1.0, -1.0),
                (r.right, r.bottom, -1.0, -1.0),
            ] {
                path.move_to((x + dx * arm, y));
                path.line_to((x, y));
                path.line_to((x, y + dy * arm));
            }
        }
        Tool::PreviousPage | Tool::NextPage => {
            let dy = if tool == Tool::PreviousPage {
                -1.0
            } else {
                1.0
            };
            let half = r.width() * 0.35;
            path.move_to((cx - half, cy - dy * half / 2.0));
            path.line_to((cx, cy + dy * half / 2.0));
            path.line_to((cx + half, cy - dy * half / 2.0));
        }
        Tool::Sidebar => draw_sidebar_glyph(canvas, dst, color),
        Tool::Chat => draw_chat_glyph(canvas, dst, color),
        Tool::Mark => draw_pen_glyph(canvas, dst, color),
        Tool::Markup => draw_markup_glyph(canvas, dst, color),
        Tool::ShowMarks => draw_eye_glyph(canvas, dst, color, false),
        Tool::Save => {
            // An arrow down into a tray.
            path.move_to((cx, r.top));
            path.line_to((cx, cy + 2.0));
            path.move_to((cx - 3.5, cy - 1.5));
            path.line_to((cx, cy + 2.0));
            path.line_to((cx + 3.5, cy - 1.5));
            path.move_to((r.left, cy + 1.0));
            path.line_to((r.left, r.bottom));
            path.line_to((r.right, r.bottom));
            path.line_to((r.right, cy + 1.0));
        }
        Tool::Undo | Tool::Redo => {
            // A hooked arrow, pointing back for undo.
            let dx = if tool == Tool::Undo { 1.0 } else { -1.0 };
            let (start, end) = if dx > 0.0 {
                (r.left, r.right)
            } else {
                (r.right, r.left)
            };
            path.move_to((start + dx * 3.0, cy - 4.0));
            path.line_to((start, cy));
            path.line_to((start + dx * 3.0, cy + 4.0));
            path.move_to((start, cy));
            path.line_to((end - dx * 3.0, cy));
            path.quad_to((end, cy), (end, cy + 3.0));
        }
    }
    canvas.draw_path(&path.detach(), &stroke);
}

/// The sidebar button's icon: a rounded window with a shaded pane down its
/// leading edge, the shape every desktop draws for "sidebar".
fn draw_sidebar_glyph(canvas: &Canvas, dst: Rect, color: Color) {
    let frame = Rect::from_ltrb(
        dst.left + 0.75,
        dst.top + 2.25,
        dst.right - 0.75,
        dst.bottom - 2.25,
    );
    let radius = 2.5;
    let divider = frame.left + frame.width() * 0.36;

    let mut pane = Paint::default();
    pane.set_anti_alias(true);
    pane.set_color(color.with_a((color.a() as f32 * 0.35) as u8));
    canvas.save();
    canvas.clip_rrect(RRect::new_rect_xy(frame, radius, radius), None, true);
    canvas.draw_rect(
        Rect::from_ltrb(frame.left, frame.top, divider, frame.bottom),
        &pane,
    );
    canvas.restore();

    let mut stroke = Paint::default();
    stroke.set_anti_alias(true);
    stroke.set_style(PaintStyle::Stroke);
    stroke.set_stroke_width(1.5);
    stroke.set_color(color);
    canvas.draw_rrect(RRect::new_rect_xy(frame, radius, radius), &stroke);
    canvas.draw_line((divider, frame.top), (divider, frame.bottom), &stroke);
}

/// A pen, nib down to the lower leading corner, with a sparkle over its
/// leading side: the pen for marks the agent reads.
fn draw_pen_glyph(canvas: &Canvas, dst: Rect, color: Color) {
    let mut stroke = Paint::default();
    stroke.set_anti_alias(true);
    stroke.set_style(PaintStyle::Stroke);
    stroke.set_stroke_width(1.5);
    stroke.set_stroke_join(otto_kit::skia::PaintJoin::Round);
    stroke.set_stroke_cap(otto_kit::skia::PaintCap::Round);
    stroke.set_color(color);
    let (l, t, r, b) = (
        dst.left + 1.5,
        dst.top + 1.5,
        dst.right - 1.5,
        dst.bottom - 1.5,
    );
    let mut pen = PathBuilder::new();
    // The barrel, a slanted box from the top trailing corner to the nib.
    pen.move_to((r - 3.0, t));
    pen.line_to((r, t + 3.0));
    pen.line_to((l + 4.0, b - 1.0));
    pen.line_to((l, b));
    pen.line_to((l + 1.0, b - 4.0));
    pen.close();
    // A four-pointed sparkle in the free top leading corner.
    let (cx, cy, arm, waist) = (l + 3.0, t + 3.0, 3.0, 0.4);
    pen.move_to((cx, cy - arm));
    pen.quad_to((cx + waist, cy - waist), (cx + arm, cy));
    pen.quad_to((cx + waist, cy + waist), (cx, cy + arm));
    pen.quad_to((cx - waist, cy + waist), (cx - arm, cy));
    pen.quad_to((cx - waist, cy - waist), (cx, cy - arm));
    pen.close();
    canvas.draw_path(&pen.detach(), &stroke);
}

/// A page with a pen's line across it, for the markup strip: what is done
/// to the document itself rather than pointed out over it.
fn draw_markup_glyph(canvas: &Canvas, dst: Rect, color: Color) {
    let mut stroke = Paint::default();
    stroke.set_anti_alias(true);
    stroke.set_style(PaintStyle::Stroke);
    stroke.set_stroke_width(1.5);
    stroke.set_stroke_join(otto_kit::skia::PaintJoin::Round);
    stroke.set_stroke_cap(otto_kit::skia::PaintCap::Round);
    stroke.set_color(color);
    let page = Rect::from_ltrb(
        dst.left + 2.0,
        dst.top + 1.0,
        dst.right - 4.0,
        dst.bottom - 1.0,
    );
    canvas.draw_rrect(RRect::new_rect_xy(page, 2.0, 2.0), &stroke);
    for (index, y) in [5.0, 8.5].into_iter().enumerate() {
        let right = if index == 0 {
            page.right - 2.5
        } else {
            page.right - 5.0
        };
        canvas.draw_line(
            (page.left + 2.5, page.top + y),
            (right, page.top + y),
            &stroke,
        );
    }
    // A pen crossing the page's lower corner.
    let mut pen = PathBuilder::new();
    pen.move_to((dst.right - 1.0, dst.top + 7.0));
    pen.line_to((dst.left + 7.5, dst.bottom - 1.5));
    canvas.draw_path(&pen.detach(), &stroke);
}

/// An eye, for the marks shown over the document; struck through when they
/// are hidden.
fn draw_eye_glyph(canvas: &Canvas, dst: Rect, color: Color, struck: bool) {
    let mut stroke = Paint::default();
    stroke.set_anti_alias(true);
    stroke.set_style(PaintStyle::Stroke);
    stroke.set_stroke_width(1.5);
    stroke.set_stroke_join(otto_kit::skia::PaintJoin::Round);
    stroke.set_stroke_cap(otto_kit::skia::PaintCap::Round);
    stroke.set_color(color);
    let (l, r, cy) = (dst.left + 1.0, dst.right - 1.0, dst.center_y());
    let cx = dst.center_x();
    let lid = dst.height() * 0.42;
    let mut eye = PathBuilder::new();
    eye.move_to((l, cy));
    eye.quad_to((cx, cy - lid), (r, cy));
    eye.quad_to((cx, cy + lid), (l, cy));
    eye.close();
    canvas.draw_path(&eye.detach(), &stroke);
    canvas.draw_circle((cx, cy), 2.25, &stroke);
    if struck {
        canvas.draw_line(
            (dst.left + 2.5, dst.bottom - 2.0),
            (dst.right - 2.5, dst.top + 2.0),
            &stroke,
        );
    }
}

/// A speech bubble: a rounded box with a tail at its lower leading corner.
fn draw_chat_glyph(canvas: &Canvas, dst: Rect, color: Color) {
    let bubble = Rect::from_ltrb(
        dst.left + 1.0,
        dst.top + 2.0,
        dst.right - 1.0,
        dst.bottom - 4.5,
    );
    let mut stroke = Paint::default();
    stroke.set_anti_alias(true);
    stroke.set_style(PaintStyle::Stroke);
    stroke.set_stroke_width(1.5);
    stroke.set_stroke_join(otto_kit::skia::PaintJoin::Round);
    stroke.set_color(color);
    canvas.draw_rrect(RRect::new_rect_xy(bubble, 4.0, 4.0), &stroke);
    let mut tail = PathBuilder::new();
    tail.move_to((bubble.left + 3.5, bubble.bottom));
    tail.line_to((bubble.left + 3.0, dst.bottom - 1.0));
    tail.line_to((bubble.left + 7.5, bubble.bottom));
    canvas.draw_path(&tail.detach(), &stroke);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: ToolSet = ToolSet {
        paged: true,
        sidebar: true,
        versions: true,
        markup: true,
        unsaved: true,
        pen: true,
        show_marks: true,
    };

    fn has(layout: &ToolbarLayout, wanted: Tool) -> bool {
        layout.buttons.iter().any(|(tool, _)| *tool == wanted)
    }

    fn button(layout: &ToolbarLayout, wanted: Tool) -> Rect {
        layout
            .buttons
            .iter()
            .find(|(tool, _)| *tool == wanted)
            .map(|(_, rect)| *rect)
            .unwrap()
    }

    #[test]
    fn a_wide_window_carries_every_tool_on_one_row() {
        let layout = toolbar_layout(
            1200.0,
            DecorationVariant::Floating,
            ControlsSide::Left,
            ALL,
            None,
        );
        let lights = layout.lights.clone().unwrap();
        let origin = WindowDecoration::sidebar_controls_origin(DecorationVariant::Floating);
        assert_eq!((lights.x, lights.y), origin);
        for (_, rect) in &layout.buttons {
            assert_eq!(rect.center_y(), CONTROL_CY);
        }
        assert!(has(&layout, Tool::ZoomFit) && has(&layout, Tool::NextPage));
        assert!(layout.title.1 - layout.title.0 >= TITLE_MIN);
    }

    #[test]
    fn the_narrowest_window_drops_zoom_and_pages_before_the_title() {
        let layout = toolbar_layout(
            crate::app::MIN_W,
            DecorationVariant::Floating,
            ControlsSide::Left,
            ALL,
            None,
        );
        assert!(!has(&layout, Tool::ZoomIn));
        assert!(!has(&layout, Tool::PreviousPage));
        assert!(has(&layout, Tool::Save) && has(&layout, Tool::Chat));
        assert!(layout.title.1 - layout.title.0 >= TITLE_MIN);
    }

    #[test]
    fn no_control_overlaps_the_title_or_another() {
        for width in [crate::app::MIN_W, 640.0, 760.0, 900.0, 1400.0] {
            for side in [ControlsSide::Left, ControlsSide::Right] {
                let layout = toolbar_layout(width, DecorationVariant::Floating, side, ALL, None);
                let (left, right) = layout.title;
                let mut rects: Vec<Rect> = layout.groups.iter().map(|group| group.rect).collect();
                rects.extend(layout.lights.as_ref().map(WindowControls::bounds));
                for (index, rect) in rects.iter().enumerate() {
                    assert!(rect.right <= left || rect.left >= right, "{width} {side:?}");
                    assert!(rect.left >= 0.0 && rect.right <= width, "{width} {side:?}");
                    for other in &rects[index + 1..] {
                        assert!(!rect.intersects(*other), "{width} {side:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_pen_waits_for_the_chat_and_an_empty_group_goes() {
        let closed = ToolSet { pen: false, ..ALL };
        let layout = toolbar_layout(
            1200.0,
            DecorationVariant::Floating,
            ControlsSide::Left,
            closed,
            None,
        );
        assert!(!has(&layout, Tool::Mark));
        assert!(has(&layout, Tool::ShowMarks) && has(&layout, Tool::Markup));
        let markup = button(&layout, Tool::Markup);
        let eye = button(&layout, Tool::ShowMarks);
        let group = layout
            .groups
            .iter()
            .find(|group| {
                group
                    .rect
                    .contains(Point::new(eye.center_x(), eye.center_y()))
            })
            .unwrap();
        assert_eq!(group.rect.left, markup.left);
        assert_eq!(group.rect.right, eye.right);
        assert_eq!(group.seams, vec![eye.left]);

        // Nothing left of the group: no empty capsule.
        let bare = ToolSet {
            pen: false,
            show_marks: false,
            markup: false,
            ..ALL
        };
        let with = toolbar_layout(
            1200.0,
            DecorationVariant::Floating,
            ControlsSide::Left,
            ALL,
            None,
        );
        let without = toolbar_layout(
            1200.0,
            DecorationVariant::Floating,
            ControlsSide::Left,
            bare,
            None,
        );
        assert_eq!(without.groups.len(), with.groups.len() - 1);
        for group in &without.groups {
            assert!(group.rect.width() > 0.0);
        }
    }

    #[test]
    fn the_zoom_level_sits_between_zoom_out_and_zoom_in() {
        let layout = toolbar_layout(
            900.0,
            DecorationVariant::Floating,
            ControlsSide::Left,
            ToolSet::default(),
            None,
        );
        let label = layout.zoom_label.unwrap();
        assert!(button(&layout, Tool::ZoomOut).right <= label.left);
        assert!(label.right <= button(&layout, Tool::ZoomIn).left);
    }

    #[test]
    fn a_window_without_lights_starts_at_the_edge() {
        let layout = toolbar_layout(
            900.0,
            DecorationVariant::Hidden,
            ControlsSide::Left,
            ALL,
            None,
        );
        assert!(layout.lights.is_none());
        assert_eq!(button(&layout, Tool::Sidebar).left, EDGE);
    }

    /// The document's tools, everything but the chat's button.
    fn document_groups(layout: &ToolbarLayout, chat: Rect) -> Vec<Rect> {
        layout
            .groups
            .iter()
            .map(|group| group.rect)
            .filter(|rect| *rect != chat && *rect != button(layout, Tool::Sidebar))
            .collect()
    }

    #[test]
    fn with_the_chat_open_the_document_tools_end_where_the_document_does() {
        let (width, chat_left) = (1260.0, 900.0);
        for side in [ControlsSide::Left, ControlsSide::Right] {
            let layout = toolbar_layout(
                width,
                DecorationVariant::Floating,
                side,
                ALL,
                Some(chat_left),
            );
            let chat = button(&layout, Tool::Chat);
            let trailing = match side {
                ControlsSide::Left => width - EDGE,
                ControlsSide::Right => layout.lights.as_ref().unwrap().x - LIGHTS_GAP,
            };
            assert_eq!(chat.right, trailing, "{side:?}");
            assert!(chat.left >= chat_left + EDGE, "{side:?}");
            let document = document_groups(&layout, chat);
            let right = document.iter().map(|rect| rect.right).fold(0.0, f32::max);
            assert_eq!(right, chat_left - EDGE, "{side:?}");
            assert!(has(&layout, Tool::ZoomFit) && has(&layout, Tool::NextPage));
            assert!(layout.title.1 <= document.iter().map(|r| r.left).fold(width, f32::min));
            assert!(layout.title.1 - layout.title.0 >= TITLE_MIN);
            assert_eq!(layout.seam, Some(chat_left));
        }
    }

    #[test]
    fn a_narrow_document_column_drops_zoom_and_pages_before_the_title() {
        let width = 900.0;
        let chat_left = width - crate::chat::WIDTH;
        let layout = toolbar_layout(
            width,
            DecorationVariant::Floating,
            ControlsSide::Left,
            ALL,
            Some(chat_left),
        );
        let chat = button(&layout, Tool::Chat);
        assert_eq!(chat.right, width - EDGE);
        assert!(!has(&layout, Tool::ZoomIn) && !has(&layout, Tool::PreviousPage));
        assert!(has(&layout, Tool::Save) && has(&layout, Tool::Mark));
        let document = document_groups(&layout, chat);
        let right = document.iter().map(|rect| rect.right).fold(0.0, f32::max);
        assert_eq!(right, chat_left - EDGE);
        assert!(layout.title.1 - layout.title.0 >= TITLE_MIN);
    }

    #[test]
    fn a_column_too_narrow_for_its_tools_takes_the_whole_row() {
        let width = 600.0;
        let docked = toolbar_layout(
            width,
            DecorationVariant::Floating,
            ControlsSide::Left,
            ALL,
            Some(width - crate::chat::WIDTH),
        );
        let closed = toolbar_layout(
            width,
            DecorationVariant::Floating,
            ControlsSide::Left,
            ALL,
            None,
        );
        assert_eq!(docked.buttons, closed.buttons);
        assert_eq!(docked.title, closed.title);
        assert_eq!(docked.seam, None);
    }
}
