//! Offscreen gallery of the in-app command palette.
//!
//! Renders the palette in the states an app shows it in — a resting list of
//! commands, a query with its matches, the settings search, nothing found —
//! over a stand-in window, light beside dark, straight to PNGs with Skia's
//! raster backend. No compositor, no Wayland.
//!
//! ```sh
//! cargo run -p otto-kit --example command_palette_gallery -- /tmp/palette
//! ```

use std::path::PathBuf;

use otto_kit::components::command_palette::{
    self as palette, content_height, Hint, PaletteLayout, PaletteRow,
};
use otto_kit::components::floating_card::Frost;
use otto_kit::components::text_input::{TextInputRenderer, TextInputState};
use otto_kit::prelude::*;
use skia_safe::{surfaces, Color, EncodedImageFormat, Paint, PaintStyle, Point, RRect, Rect};

/// One window's worth of stand-in, a palette over it.
const WINDOW_W: f32 = 640.0;
const WINDOW_H: f32 = 520.0;
const GAP: f32 = 24.0;

struct Scene<'a> {
    name: &'a str,
    query: &'a str,
    placeholder: &'a str,
    rows: Vec<PaletteRow<'a>>,
    selected: Option<usize>,
    message: Option<&'a str>,
    hints: &'a [Hint<'a>],
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("command_palette_gallery"));
    std::fs::create_dir_all(&out).expect("create the output directory");

    let run = [
        Hint {
            label: "Run",
            key: "↵",
        },
        Hint {
            label: "Close",
            key: "Esc",
        },
    ];
    let open = [
        Hint {
            label: "Open",
            key: "↵",
        },
        Hint {
            label: "Close",
            key: "Esc",
        },
    ];
    let marks_doc: Vec<usize> = (0..3).collect();
    let marks_dark_mode: Vec<usize> = (0..4).collect();
    let marks_dark: Vec<usize> = (5..9).collect();

    let folder: &dyn Fn(&Canvas, Rect, Color) = &draw_folder;
    let gear: &dyn Fn(&Canvas, Rect, Color) = &draw_appearance;
    let display: &dyn Fn(&Canvas, Rect, Color) = &draw_display;

    let scenes = [
        Scene {
            name: "1-commands",
            query: "",
            placeholder: "Type a command or a place",
            rows: vec![
                PaletteRow::heading("Recent"),
                PaletteRow::item("New Folder").with_shortcut("Ctrl+Shift+N"),
                PaletteRow::item("Go to Path")
                    .with_badge("path")
                    .with_chevron()
                    .with_shortcut("Ctrl+L"),
                PaletteRow::heading("File"),
                PaletteRow::item("Rename")
                    .with_chevron()
                    .with_shortcut("F2"),
                PaletteRow::item("Compress to Zip").with_chevron(),
                PaletteRow::item("Move to Trash").with_shortcut("Delete"),
                PaletteRow::item("Show Hidden Files").with_shortcut("Ctrl+H"),
            ],
            selected: Some(2),
            message: None,
            hints: &run,
        },
        Scene {
            name: "2-query",
            query: "doc",
            placeholder: "",
            rows: vec![
                PaletteRow::item("Documents")
                    .with_icon(folder)
                    .with_marks(&marks_doc)
                    .with_detail("~/Documents"),
                PaletteRow::item("Docker")
                    .with_icon(folder)
                    .with_marks(&marks_doc[..2])
                    .with_detail("~/Projects/infra/Docker"),
                PaletteRow::item("docs")
                    .with_icon(folder)
                    .with_marks(&marks_doc)
                    .with_detail("~/Projects/otto/docs"),
                PaletteRow::item("Document Properties")
                    .with_marks(&marks_doc)
                    .with_shortcut("Ctrl+I"),
            ],
            selected: Some(0),
            message: None,
            hints: &open,
        },
        Scene {
            name: "3-settings",
            query: "dark",
            placeholder: "",
            rows: vec![
                PaletteRow::item("Dark mode")
                    .with_icon(gear)
                    .with_marks(&marks_dark_mode)
                    .with_detail("Appearance"),
                PaletteRow::item("Auto dark at sunset")
                    .with_icon(gear)
                    .with_marks(&marks_dark)
                    .with_detail("Appearance › Color scheme"),
                PaletteRow::item("Night light")
                    .with_icon(display)
                    .with_detail("Displays › Night light"),
            ],
            selected: Some(1),
            message: None,
            hints: &open,
        },
        Scene {
            name: "4-nothing",
            query: "zzz",
            placeholder: "",
            rows: Vec::new(),
            selected: None,
            message: Some("No commands match"),
            hints: &run,
        },
    ];

    for scene in &scenes {
        let path = out.join(format!("{}.png", scene.name));
        render(scene, &path);
        println!("wrote {}", path.display());
    }
}

fn render(scene: &Scene<'_>, path: &std::path::Path) {
    let scale = 2.0_f32;
    let width = ((WINDOW_W * 2.0 + GAP * 3.0) * scale) as i32;
    let height = ((WINDOW_H + GAP * 2.0) * scale) as i32;
    let mut surface = surfaces::raster_n32_premul((width, height)).expect("raster surface");
    let canvas = surface.canvas();
    canvas.scale((scale, scale));
    canvas.clear(Color::from_rgb(0x8A, 0x92, 0x9C));

    for (column, dark) in [false, true].into_iter().enumerate() {
        let theme = if dark { Theme::dark() } else { Theme::light() };
        canvas.save();
        canvas.translate((GAP + column as f32 * (WINDOW_W + GAP), GAP));
        draw_window(canvas, &theme, dark);
        draw_palette(canvas, scene, &theme);
        canvas.restore();
    }

    let image = surface.image_snapshot();
    let data = image
        .encode(None, EncodedImageFormat::PNG, 100)
        .expect("encode png");
    std::fs::write(path, data.as_bytes()).expect("write png");
}

fn draw_palette(canvas: &Canvas, scene: &Scene<'_>, theme: &Theme) {
    let width = palette::WIDTH.min(WINDOW_W - 48.0);
    let layout = PaletteLayout::new(
        Point::new(WINDOW_W - width - 12.0, 22.0),
        width,
        content_height(&scene.rows),
        scene.message.is_some(),
        true,
    );
    palette::draw_card(canvas, &layout, Frost::Canvas, theme, scene.hints);

    let mut state = TextInputState::new(scene.query).with_placeholder(scene.placeholder);
    state.set_focused(true);
    let len = scene.query.chars().count();
    state.set_caret(len, false);
    canvas.save();
    canvas.translate((layout.field.left, layout.field.top));
    TextInputRenderer::render(
        canvas,
        &state,
        &palette::field_style(theme),
        layout.field.width(),
        layout.field.height(),
        true,
    );
    canvas.restore();

    match scene.message {
        Some(message) if scene.rows.is_empty() => {
            palette::draw_message(canvas, &layout, message, theme)
        }
        _ => palette::draw_rows(canvas, &layout, &scene.rows, scene.selected, 0.0, theme),
    }
}

/// A stand-in for the window under the palette: a title strip, a sidebar,
/// and a list of files, so the card's edge is judged against something.
fn draw_window(canvas: &Canvas, theme: &Theme, dark: bool) {
    let window = Rect::from_wh(WINDOW_W, WINDOW_H);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(if dark {
        Color::from_rgb(0x1F, 0x1F, 0x21)
    } else {
        Color::from_rgb(0xFF, 0xFF, 0xFF)
    });
    canvas.draw_rrect(RRect::new_rect_xy(window, 10.0, 10.0), &paint);

    paint.set_color(if dark {
        Color::from_rgb(0x2A, 0x2A, 0x2D)
    } else {
        Color::from_rgb(0xF2, 0xF2, 0xF4)
    });
    canvas.save();
    canvas.clip_rrect(RRect::new_rect_xy(window, 10.0, 10.0), None, true);
    canvas.draw_rect(Rect::from_wh(180.0, WINDOW_H), &paint);
    canvas.restore();

    let names = [
        "Applications",
        "Desktop",
        "Documents",
        "Downloads",
        "Music",
        "Pictures",
        "Projects",
        "Public",
        "Templates",
        "Videos",
        "notes.md",
        "invoice-2026-11.pdf",
        "screenshot.png",
        "todo.txt",
    ];
    for (i, name) in names.iter().enumerate() {
        let y = 60.0 + i as f32 * 30.0;
        if i % 2 == 1 {
            paint.set_color(theme.fill_quaternary);
            canvas.draw_rect(
                Rect::from_xywh(180.0, y - 15.0, WINDOW_W - 180.0, 30.0),
                &paint,
            );
        }
        Label::new(*name)
            .with_style(otto_kit::typography::styles::BODY)
            .with_color(theme.text_primary)
            .centered_on(200.0, y)
            .render(canvas);
    }
    for (i, name) in [
        "Home",
        "Recent",
        "Desktop",
        "Documents",
        "Downloads",
        "Trash",
    ]
    .iter()
    .enumerate()
    {
        Label::new(*name)
            .with_style(otto_kit::typography::styles::BODY)
            .with_color(theme.text_secondary)
            .centered_on(20.0, 60.0 + i as f32 * 28.0)
            .render(canvas);
    }
}

fn stroke(color: Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(1.4);
    paint.set_color(color);
    paint
}

fn draw_folder(canvas: &Canvas, r: Rect, color: Color) {
    let body = Rect::from_ltrb(r.left + 1.0, r.top + 4.0, r.right - 1.0, r.bottom - 2.0);
    canvas.draw_rrect(RRect::new_rect_xy(body, 2.0, 2.0), &stroke(color));
    canvas.draw_line(
        Point::new(r.left + 1.5, r.top + 4.0),
        Point::new(r.left + 6.0, r.top + 2.0),
        &stroke(color),
    );
}

fn draw_appearance(canvas: &Canvas, r: Rect, color: Color) {
    let c = Point::new(r.center_x(), r.center_y());
    canvas.draw_circle(c, 6.5, &stroke(color));
    let mut fill = Paint::default();
    fill.set_anti_alias(true);
    fill.set_color(color);
    canvas.draw_arc(
        Rect::from_ltrb(c.x - 6.5, c.y - 6.5, c.x + 6.5, c.y + 6.5),
        -90.0,
        180.0,
        true,
        &fill,
    );
}

fn draw_display(canvas: &Canvas, r: Rect, color: Color) {
    let screen = Rect::from_ltrb(r.left + 1.0, r.top + 2.0, r.right - 1.0, r.bottom - 5.0);
    canvas.draw_rrect(RRect::new_rect_xy(screen, 1.5, 1.5), &stroke(color));
    canvas.draw_line(
        Point::new(r.center_x() - 4.0, r.bottom - 1.5),
        Point::new(r.center_x() + 4.0, r.bottom - 1.5),
        &stroke(color),
    );
}
