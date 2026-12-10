//! Offscreen render of every pane to a PNG.
//!
//! Useful for iterating on layout without a compositor session, and for
//! comparing light against dark side by side.

use otto_kit::skia::{surfaces, Color, EncodedImageFormat, Paint, Rect};

use otto_kit::components::item_list::rows::RowIcons;
use otto_kit::theme::Theme;

use crate::model;
use crate::sidebar_search::{self, FieldView, Search};
use crate::view::{self, Settings, WINDOW_H, WINDOW_W};
use crate::widgets;

const MARGIN: f32 = 40.0;
const CAPTION_H: f32 = 26.0;
const COLS: usize = 2;

/// What a preview draws besides the pane as it opens.
#[derive(Debug, Default)]
pub struct Options {
    /// The sidebar's search field holding this, with the list of what it
    /// finds dropped over the window.
    pub query: Option<String>,
    /// The pane scrolled this far down, in points.
    pub scroll: f32,
    /// The shortcuts sheet up, its search field holding this.
    pub filter: Option<String>,
    /// A shortcuts table state; see [`crate::panes::keyboard::stage_preview`].
    pub shortcuts: Option<String>,
    /// The window at this size, in points, rather than the one it opens at.
    pub size: Option<(f32, f32)>,
}

/// `out` defaults to `otto-settings.png`; `only` limits it to one pane by name.
pub fn render_to_png(out: Option<&String>, only: Option<&String>, options: &Options) {
    let out = out
        .cloned()
        .unwrap_or_else(|| "otto-settings.png".to_string());
    let query = options.query.as_ref();
    if let Some(filter) = &options.filter {
        crate::panes::keyboard::open();
        crate::panes::keyboard::set_query(filter);
    }
    if let Some(state) = &options.shortcuts {
        if !crate::panes::keyboard::stage_preview(state) {
            eprintln!("unknown shortcuts state {state}; known: table, media, recording, conflict, modified, new, new-conflict, new-action, new-action-picked, custom, edit");
            std::process::exit(1);
        }
    }

    // The Sound pane's mixer is read from the sound server in the
    // background as the pane comes on screen; a preview draws once, so it
    // reads it first.
    crate::panes::sound::load_now();
    // So is the Network pane, from NetworkManager.
    crate::panes::network::load_now();
    // And the Dictation pane's models, from otto-stt.
    crate::panes::dictation::load_now();

    let mut cells: Vec<(String, Settings, Option<Search>)> = Vec::new();
    for (i, pane) in model::panes().iter().enumerate() {
        if let Some(only) = only {
            if !pane.name.eq_ignore_ascii_case(only) {
                continue;
            }
        }
        for dark in [false, true] {
            let scheme = if dark { "dark" } else { "light" };
            let mut settings = Settings::new(i, dark);
            if let Some((w, h)) = options.size {
                settings.width = w;
                settings.height = h;
            }
            let search = query.map(|query| {
                let mut search = Search::new(dark);
                search.input.set_value(query.clone());
                search.input.state.set_focused(true);
                search.refresh(&model::panes());
                settings = Settings::new(i, dark).with_search_field(Some(FieldView {
                    input: search.input.clone(),
                    focused: true,
                }));
                search
            });
            cells.push((format!("{} · {scheme}", pane.name), settings, search));
        }
    }

    if cells.is_empty() {
        eprintln!("no pane matched; known panes:");
        for pane in model::panes() {
            eprintln!("  {}", pane.name);
        }
        std::process::exit(1);
    }

    let (window_w, window_h) = options.size.unwrap_or((WINDOW_W, WINDOW_H));
    let cell_w = window_w + MARGIN * 2.0;
    let cell_h = window_h + MARGIN * 2.0 + CAPTION_H;
    let cols = COLS.min(cells.len());
    let rows = cells.len().div_ceil(cols);
    let width = (cell_w * cols as f32) as i32;
    let height = (cell_h * rows as f32) as i32;

    let mut surface = surfaces::raster_n32_premul((width, height)).expect("raster surface");
    let canvas = surface.canvas();

    let icons = RowIcons::default();
    for (i, (caption, settings, search)) in cells.iter().enumerate() {
        let col = i % cols;
        let row = i / cols;
        canvas.save();
        canvas.translate((col as f32 * cell_w, row as f32 * cell_h));

        // A flat wallpaper stand-in so the window edge and shadow are judged
        // against something realistic.
        let mut bg = Paint::default();
        bg.set_color(if settings.dark {
            Color::from_rgb(0x1B, 0x1F, 0x27)
        } else {
            Color::from_rgb(0x7E, 0x91, 0xAD)
        });
        canvas.draw_rect(Rect::from_wh(cell_w, cell_h), &bg);

        widgets::text_centered_y(
            canvas,
            caption,
            MARGIN,
            MARGIN / 2.0,
            otto_kit::typography::styles::CAPTION_1,
            Color::from_argb(0xD0, 0xFF, 0xFF, 0xFF),
        );

        view::render_on_desktop(canvas, settings, MARGIN, MARGIN + CAPTION_H, options.scroll);
        // A sheet is its own subsurface in the app; here it is drawn on a
        // layer over the window, which is what the compositor shows.
        if let Some(sheet) = crate::current_sheet() {
            canvas.save();
            canvas.translate((MARGIN, MARGIN + CAPTION_H));
            canvas.save_layer(&otto_kit::skia::canvas::SaveLayerRec::default());
            crate::sheet::paint(
                canvas,
                settings.width,
                settings.height,
                settings.dark,
                &sheet,
                None,
                otto_kit::components::grouped_table::Live::default(),
                false,
            );
            canvas.restore();
            canvas.restore();
        }
        if let Some(search) = search {
            let theme = if settings.dark {
                Theme::dark()
            } else {
                Theme::light()
            };
            canvas.save();
            canvas.translate((MARGIN, MARGIN + CAPTION_H));
            sidebar_search::paint_panel(
                canvas,
                (settings.width, settings.height),
                settings.dark,
                &theme,
                search,
                &icons,
            );
            canvas.restore();
        }
        canvas.restore();
    }

    let image = surface.image_snapshot();
    let data = image
        .encode(None, EncodedImageFormat::PNG, 100)
        .expect("encode png");
    std::fs::write(&out, data.as_bytes()).expect("write png");
    println!("wrote {out} ({width}x{height})");
}
