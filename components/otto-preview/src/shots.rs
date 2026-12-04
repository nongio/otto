//! Pictures of the window to look at: the header's and the strip's tips,
//! the Markup menu as the bar shows it, the signature pad, the signature
//! button's menu, the photo card, a placed signature with its resize
//! handles, and the whole window with the chat open. Written into
//! `OTTO_RENDER_OUT`
//! (default `.`) by an ignored test.

// Rust guideline compliant 2026-02-21

use std::path::Path;
use std::sync::{Mutex, Weak};
use std::time::Instant;

use otto_kit::app_menu::MenuEntry;
use otto_kit::components::context_menu::{ContextMenuRenderer, ContextMenuStyle};
use otto_kit::components::menu_item::MenuItem;
use otto_kit::components::tooltip::{self, Tip};
use otto_kit::prelude::*;
use otto_kit::preview::{Page, Preview};
use otto_kit::skia::{
    image_filters, surfaces, BlurStyle, EncodedImageFormat, Image, MaskFilter, Point, RRect,
    Surface,
};

use otto_peek::session::Session;

use crate::chrome::Tool;
use crate::editing::MarkupTool;
use crate::signature::{Ink, InkImage, Signature};
use crate::viewer::Viewer;

const SCALE: f32 = 2.0;
const WINDOW: (f32, f32) = (900.0, 640.0);

/// A one-page PDF with a heading, a picture's place and a few lines.
fn pdf() -> Vec<u8> {
    let mut text = String::from("0.80 0.82 0.84 rg 56 470 483 250 re f\n0.12 g\n");
    let lines: [(&str, f32, f32); 9] = [
        ("F2", 30.0, 770.0),
        ("F1", 13.0, 745.0),
        ("F1", 11.0, 440.0),
        ("F1", 11.0, 424.0),
        ("F1", 11.0, 408.0),
        ("F1", 11.0, 392.0),
        ("F1", 11.0, 360.0),
        ("F1", 11.0, 344.0),
        ("F1", 11.0, 328.0),
    ];
    let words = [
        "Concrete and Light",
        "Notes on the Harbour Library, third floor reading room",
        "The reading room faces north. A single clerestory runs the length of",
        "the hall, and the board-marked concrete takes the light without glare.",
        "Shelving stands free of the walls so the joints of the formwork stay",
        "in view from every desk, a quiet grid under the changing sky.",
        "Typography on the signs follows the same grid: one weight, two sizes,",
        "set flush left and hung from the top of each panel, never centred.",
        "Materials: in-situ concrete, oiled oak, blackened steel, wool felt.",
    ];
    for ((font, size, y), line) in lines.iter().zip(words) {
        text.push_str(&format!("BT /{font} {size} Tf 56 {y} Td ({line}) Tj ET\n"));
    }
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R \
         /Resources << /Font << /F1 5 0 R /F2 6 0 R >> >> >>"
            .to_owned(),
        format!("<< /Length {} >>\nstream\n{text}endstream", text.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>".to_owned(),
    ];
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{body}\nendobj\n", index + 1).as_bytes());
    }
    let xref = out.len();
    out.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    out
}

/// A window on `path`, decoded, open for editing and with the markup strip
/// showing the highlighter, as the app has it once the file has landed.
/// The page sizes are read here, where the app has its decode worker.
fn viewer(path: &Path) -> Viewer {
    let mut viewer = Viewer::new(path.to_path_buf(), WINDOW);
    viewer.stamp = crate::viewer::Stamp::of(path);
    let bytes = std::fs::read(path).expect("the pdf");
    let doc = otto_pdf::Document::open_bytes(path.to_path_buf(), bytes.clone(), None)
        .expect("pdfium opens it");
    let preview = Preview::Pages {
        pages: vec![Page::blank(595.0, 842.0)],
        words: Vec::new(),
    };
    let session = Session::new(
        preview,
        viewer.name.clone(),
        Rect::new_empty(),
        Instant::now(),
    );
    assert!(viewer.land(viewer.generation, session));
    let weak: Weak<Mutex<Viewer>> = Weak::new();
    viewer.editing = Some(
        crate::editing::Editing::new(doc, bytes, viewer.stamp, viewer.generation, weak)
            .expect("an edit queue"),
    );
    viewer.toggle_markup();
    viewer.pick_tool(MarkupTool::Highlight);
    viewer.ink = 2;
    let doc = viewer.editing_doc().expect("the document");
    let (requests, _) = viewer.document_work(SCALE).expect("pages to draw");
    for request in requests {
        let pixels = crate::editing::draw_page(&doc, request.page as usize - 1, request.width);
        viewer.finish_page(viewer.generation, request.page, pixels);
    }
    viewer
}

fn surface(size: (f32, f32)) -> Surface {
    let mut surface =
        surfaces::raster_n32_premul(((size.0 * SCALE) as i32, (size.1 * SCALE) as i32))
            .expect("a raster surface");
    surface.canvas().scale((SCALE, SCALE));
    surface
}

fn write(surface: &mut Surface, out: &Path, name: &str) {
    let png = surface
        .image_snapshot()
        .encode(None, EncodedImageFormat::PNG, None)
        .expect("a png");
    std::fs::write(out.join(name), png.as_bytes()).expect("written");
}

/// The window as its draw callback paints it.
fn draw_window(canvas: &Canvas, viewer: &Viewer, theme: &Theme) {
    canvas.clear(crate::app::ground(theme));
    crate::content::draw(canvas, viewer, theme);
    crate::chrome::draw(canvas, viewer, theme);
    if let Some(card) = &viewer.signature_card {
        card.draw(canvas, viewer.size, theme, &viewer.signatures);
    }
}

/// A popup's shadow, as the compositor draws it from the surface style.
fn shadow(canvas: &Canvas, shape: RRect, radius: f32, offset_y: f32, theme: &Theme) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(theme.shadow);
    paint.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, radius / 2.0, false));
    canvas.draw_rrect(shape.with_offset((0.0, offset_y)), &paint);
}

/// `tip`'s popup over `surface`: placed the way the positioner asks (under
/// the control, a gap away, centred and slid inside the window), blurred
/// behind, rounded and shaded.
fn draw_tip(surface: &mut Surface, tip: &Tip, theme: &Theme) {
    let (w, h) = tooltip::size(&tip.text, tip.shortcut.as_deref());
    let x = (tip.anchor.center_x() - w / 2.0)
        .clamp(0.0, WINDOW.0 - w)
        .round();
    let y = (tip.anchor.bottom + tooltip::GAP).round();
    let frame = Rect::from_xywh(x, y, w, h);
    let shape = RRect::new_rect_xy(frame, tooltip::CORNER, tooltip::CORNER);

    let behind = surface.image_snapshot();
    let mut label = self::surface((w, h));
    tooltip::draw(
        label.canvas(),
        (w, h),
        &tip.text,
        tip.shortcut.as_deref(),
        theme,
    );
    let label = label.image_snapshot();

    let canvas = surface.canvas();
    shadow(canvas, shape, 8.0, 2.0, theme);
    canvas.save();
    canvas.clip_rrect(shape, None, true);
    let mut blur = Paint::default();
    blur.set_image_filter(image_filters::blur((20.0, 20.0), None, None, None));
    draw_device_image(canvas, &behind, Point::new(0.0, 0.0), Some(&blur));
    draw_device_image(canvas, &label, Point::new(x, y), None);
    canvas.restore();
}

/// Draw an image made at [`SCALE`] at a point in logical coordinates: a
/// copy pixel for pixel.
fn draw_device_image(canvas: &Canvas, image: &Image, at: Point, paint: Option<&Paint>) {
    canvas.save();
    canvas.translate(at);
    canvas.scale((1.0 / SCALE, 1.0 / SCALE));
    canvas.draw_image_with_sampling_options(
        image,
        (0, 0),
        otto_kit::skia::SamplingOptions::new(
            otto_kit::skia::FilterMode::Nearest,
            otto_kit::skia::MipmapMode::None,
        ),
        paint,
    );
    canvas.restore();
}

/// The Markup menu's entries as the bar turns them into rows.
fn menu_rows(entries: &[MenuEntry]) -> Vec<MenuItem> {
    let gutter = entries
        .iter()
        .any(|entry| matches!(entry, MenuEntry::Item(item) if item.checked.is_some()));
    entries
        .iter()
        .filter_map(|entry| match entry {
            MenuEntry::Separator => Some(MenuItem::separator()),
            MenuEntry::Item(item) => {
                let mut row = MenuItem::action(&item.label).with_action_id(item.id.clone());
                if let Some(shortcut) = &item.shortcut {
                    row = row.with_shortcut(shortcut.glyphs());
                }
                row = match item.checked {
                    Some(checked) => row.with_checked(checked),
                    None if gutter => row.with_check_gutter(),
                    None => row,
                };
                Some(if item.enabled { row } else { row.disabled() })
            }
            MenuEntry::Submenu(_) => None,
        })
        .collect()
}

/// Run once as is and once with `OTTO_COLOR_SCHEME=dark`, which the
/// window reads once per process: the dark run writes only the header's.
#[test]
#[ignore = "writes PNGs to look at"]
fn render_tips_menu_and_pad() {
    let out =
        std::path::PathBuf::from(std::env::var("OTTO_RENDER_OUT").unwrap_or_else(|_| ".".into()));
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir.path().join("Harbour Library.pdf");
    std::fs::write(&path, pdf()).expect("the pdf written");
    let mut viewer = viewer(&path);
    let dark = viewer.dark();
    let theme = if dark { Theme::dark() } else { Theme::light() };
    let crop = (WINDOW.0, 240.0);

    // 1. The pen's tip, the pointer resting on it: it shows while the chat
    // is open. The chat panel itself is drawn by the app, not here; the
    // window keeps its width, as on a screen with no room to grow.
    viewer.room = Some(WINDOW);
    viewer.toggle_chat();
    let pen = viewer
        .toolbar()
        .buttons
        .into_iter()
        .find(|(tool, _)| *tool == Tool::Mark)
        .map(|(_, rect)| rect)
        .expect("the pen in the header");
    viewer.hovered_tool = Some(Tool::Mark);
    let mut shot = surface(crop);
    draw_window(shot.canvas(), &viewer, &theme);
    let tip = crate::chrome::tip_at(&viewer, Point::new(pen.center_x(), pen.center_y()))
        .expect("a tip for the pen");
    draw_tip(&mut shot, &tip, &theme);
    let name = if dark {
        "1-header-tooltip-dark.png"
    } else {
        "1-header-tooltip.png"
    };
    write(&mut shot, &out, name);
    viewer.hovered_tool = None;
    viewer.toggle_chat();
    if dark {
        return;
    }

    // 2. The highlighter's tip, in the strip.
    let strip = viewer.strip().expect("the strip");
    let (tool, highlight) = strip.tools[1];
    assert_eq!(tool, MarkupTool::Highlight);
    viewer.hovered_tool = None;
    let mut shot = surface(crop);
    draw_window(shot.canvas(), &viewer, &theme);
    let at = Point::new(highlight.center_x(), highlight.center_y());
    let tip = crate::chrome::tip_at(&viewer, at).expect("a tip for the highlighter");
    draw_tip(&mut shot, &tip, &theme);
    write(&mut shot, &out, "2-strip-tooltip.png");

    // 3. The Markup menu, as the bar opens it.
    let markup = crate::commands::menus(&viewer)
        .into_iter()
        .find(|menu| menu.title == otto_kit::t_owned!("studio-menu-markup"))
        .expect("the Markup menu");
    let rows = menu_rows(&markup.items);
    let style = ContextMenuStyle::default()
        .with_theme(theme.clone())
        .with_draw_scale(SCALE);
    let (w_px, h_px) = ContextMenuRenderer::measure_items(&rows, &style);
    let (w, h) = (w_px / SCALE, h_px / SCALE);
    let margin = 28.0;
    let mut shot = surface((w + 2.0 * margin, h + 2.0 * margin));
    let canvas = shot.canvas();
    canvas.clear(crate::app::ground(&theme));
    let frame = Rect::from_xywh(margin, margin, w, h);
    let shape = RRect::new_rect_xy(frame, style.corner_radius, style.corner_radius);
    shadow(canvas, shape, 24.0, 8.0, &theme);
    canvas.save();
    canvas.translate((margin, margin));
    canvas.scale((1.0 / SCALE, 1.0 / SCALE));
    ContextMenuRenderer::render_depth(canvas, &rows, None, &style, w_px, h_px, 0.0);
    canvas.restore();
    write(&mut shot, &out, "3-markup-menu.png");

    // 4. The signature pad, as Draw New Signature opens it.
    viewer.new_signature();
    let mut shot = surface(WINDOW);
    draw_window(shot.canvas(), &viewer, &theme);
    write(&mut shot, &out, "4-signature-pad.png");
    viewer.signature_card = None;

    // 5. The signature button's menu with three kept: two drawn, one from a
    // photo, the photo the one placed next. Kept in a folder of the test's
    // own, never the person's.
    let mut store = crate::signature::Store::at(dir.path().join("signatures"), None);
    store.add(Ink::Strokes(drawn_signature(0.0))).expect("kept");
    let photo_id = store.add(photo_signature()).expect("kept");
    store.add(Ink::Strokes(drawn_signature(1.0))).expect("kept");
    store.choose(&photo_id).expect("chosen");
    viewer.signatures = store;
    viewer.pick_tool(MarkupTool::Highlight);
    let button = viewer
        .strip()
        .expect("the strip")
        .tools
        .into_iter()
        .find(|(tool, _)| *tool == MarkupTool::Signature)
        .map(|(_, rect)| rect)
        .expect("the signature button");
    viewer.pointer = Some(Point::new(button.center_x(), button.center_y()));
    let rows = crate::app::signature_menu_items(&viewer, SCALE);
    let style = ContextMenuStyle::default()
        .with_theme(theme.clone())
        .with_min_width(button.width())
        .with_draw_scale(SCALE);
    let (w_px, h_px) = ContextMenuRenderer::measure_items(&rows, &style);
    let (w, h) = (w_px / SCALE, h_px / SCALE);
    let mut shot = surface((WINDOW.0, (button.bottom + 4.0 + h + 40.0).min(WINDOW.1)));
    draw_window(shot.canvas(), &viewer, &theme);
    let behind = shot.image_snapshot();
    let canvas = shot.canvas();
    let frame = Rect::from_xywh(button.left, button.bottom + 4.0, w, h);
    let shape = RRect::new_rect_xy(frame, style.corner_radius, style.corner_radius);
    shadow(canvas, shape, 24.0, 8.0, &theme);
    // The compositor frosts what is under a menu.
    canvas.save();
    canvas.clip_rrect(shape, None, true);
    let mut blur = Paint::default();
    blur.set_image_filter(image_filters::blur((30.0, 30.0), None, None, None));
    draw_device_image(canvas, &behind, Point::new(0.0, 0.0), Some(&blur));
    canvas.restore();
    canvas.save();
    canvas.translate((frame.left, frame.top));
    canvas.scale((1.0 / SCALE, 1.0 / SCALE));
    ContextMenuRenderer::render_depth(canvas, &rows, None, &style, w_px, h_px, 0.0);
    canvas.restore();
    write(&mut shot, &out, "5-signature-dropdown.png");
    viewer.pointer = None;

    // 6. The photo card, the photo standing in for the camera's frame, the
    // slider halfway.
    let mut photo = crate::signature::Photo::new();
    photo.set_picture(&photo_of_signature());
    photo.set_contrast(0.5);
    viewer.signature_card = Some(crate::signature::Card::Photo(photo));
    let mut shot = surface(WINDOW);
    draw_window(shot.canvas(), &viewer, &theme);
    write(&mut shot, &out, "6-camera-card.png");
    viewer.signature_card = None;

    // 7. A drawn signature just placed: the tool back to selecting, the
    // signature selected with its handles.
    let drawn = viewer
        .signatures
        .add(Ink::Strokes(drawn_signature(0.3)))
        .expect("kept");
    viewer.signatures.choose(&drawn).expect("chosen");
    viewer.pick_tool(MarkupTool::Signature);
    let page = viewer.frames()[0];
    let click = page.to_screen((300.0, 600.0));
    assert!(viewer.edit_press(click, 1));
    viewer.edit_release();
    assert_eq!(viewer.markup, Some(MarkupTool::Select));
    let before = annotation_count(&viewer);
    settle(&mut viewer, |snapshot| snapshot.annotations.len() > before);
    let selected = viewer
        .editing
        .as_ref()
        .and_then(|editing| editing.selected)
        .expect("the signature placed is selected");
    let editing = viewer.editing.as_ref().expect("editing");
    let annotation = editing
        .snapshot
        .annotation(selected)
        .expect("on the page")
        .clone();
    assert!(annotation.resizable(), "{annotation:?}");
    let mut shot = surface(WINDOW);
    draw_window(shot.canvas(), &viewer, &theme);
    write(&mut shot, &out, "7-signature-resize.png");

    // Its bottom-right handle pulled out: one resize, keeping its shape.
    let corner = page.to_screen((annotation.rect.right, annotation.rect.bottom));
    let handle = Point::new(corner.x + 3.0, corner.y + 3.0);
    assert_eq!(
        viewer.edit_cursor(handle),
        Some(otto_kit::CursorShape::NwseResize)
    );
    assert!(viewer.edit_press(handle, 1));
    assert!(viewer.edit_motion(Point::new(handle.x + 80.0, handle.y + 10.0)));
    viewer.edit_release();
    let old = annotation.rect;
    settle(&mut viewer, |snapshot| {
        snapshot
            .annotation(selected)
            .is_some_and(|now| now.rect.width() > old.width() + 1.0)
    });
    let now = viewer
        .editing
        .as_ref()
        .and_then(|editing| editing.snapshot.annotation(selected))
        .expect("still there")
        .rect;
    assert!((now.left - old.left).abs() < 1.0 && (now.top - old.top).abs() < 1.0);
    let ratio = |r: otto_pdf::Rect| r.width() / r.height();
    assert!((ratio(now) - ratio(old)).abs() < 0.05, "{old:?} → {now:?}");
}

fn annotation_count(viewer: &Viewer) -> usize {
    viewer
        .editing
        .as_ref()
        .map(|editing| editing.snapshot.annotations.len())
        .unwrap_or_default()
}

/// Wait for the edit queue to make what was sent, until `done` says so, then hand the window the
/// outcome and the page drawn again, as the queue's thread does in the app
/// (the window here has no viewer for it to reach).
fn settle(viewer: &mut Viewer, done: impl Fn(&otto_pdf::Snapshot) -> bool) {
    use crate::edit_queue::{Kind, Outcome};
    let doc = viewer.editing_doc().expect("the document");
    let deadline = Instant::now() + std::time::Duration::from_secs(10);
    let snapshot = loop {
        let snapshot = doc.lock().unwrap().snapshot();
        if done(&snapshot) {
            break snapshot;
        }
        assert!(Instant::now() < deadline, "the edit was never made");
        std::thread::yield_now();
    };
    let outcome = Outcome {
        kind: Kind::Apply,
        result: Ok(()),
        snapshot: std::sync::Arc::new(snapshot),
        numbering: 0,
        pages: vec![0],
        undo: 1,
        redo: 0,
        unsaved: true,
        path: viewer.path.clone(),
        stamp: viewer.stamp,
    };
    viewer.finish_batch(&doc, &outcome);
    for (page, width) in viewer.redraw_widths(&outcome.pages) {
        let pixels = crate::editing::draw_page(&doc, page, width);
        viewer.finish_redraw(page as u32 + 1, pixels);
    }
}

/// A signature as the pad keeps it: a capital, a run of loops and an
/// underline, `lean` changing the loops' heights.
fn drawn_signature(lean: f32) -> Signature {
    let capital = vec![
        (34.0, 104.0),
        (44.0, 70.0),
        (58.0, 30.0),
        (62.0, 26.0),
        (60.0, 60.0),
        (52.0, 100.0),
        (56.0, 90.0),
        (74.0, 72.0),
    ];
    let loops: Vec<(f32, f32)> = (0..=260)
        .map(|step| {
            let t = step as f32 / 260.0 * 6.0 * std::f32::consts::TAU;
            let height = 12.0 + 9.0 * (0.55 * t + lean).sin().abs();
            (
                74.0 + 7.0 * t - 11.0 * t.sin(),
                92.0 - height * (1.0 - t.cos()),
            )
        })
        .collect();
    let tail_start = *loops.last().expect("a loop");
    let tail = vec![
        tail_start,
        (tail_start.0 + 20.0, 84.0),
        (tail_start.0 + 34.0, 70.0),
    ];
    let underline = vec![(40.0, 120.0), (180.0, 114.0), (tail_start.0 + 30.0, 118.0)];
    Signature {
        strokes: vec![capital, loops, tail, underline],
    }
}

/// A photo of a signature in blue ballpoint on paper lit unevenly, as a
/// phone or a webcam takes it.
fn photo_of_signature() -> InkImage {
    use otto_kit::skia::{gradient_shader, AlphaType, ColorType, ImageInfo, TileMode};
    let (width, height) = (960, 540);
    let mut surface = surfaces::raster_n32_premul((width, height)).expect("a raster surface");
    let canvas = surface.canvas();
    let mut paper = Paint::default();
    paper.set_shader(gradient_shader::linear(
        ((0.0, 0.0), (width as f32, height as f32 * 0.6)),
        &[
            Color::from_rgb(0xB8, 0xB4, 0xAA),
            Color::from_rgb(0xEC, 0xEA, 0xE4),
            Color::from_rgb(0xD6, 0xD3, 0xCB),
        ][..],
        None,
        TileMode::Clamp,
        None,
        None,
    ));
    canvas.draw_rect(Rect::from_wh(width as f32, height as f32), &paper);
    let mut ink = Paint::default();
    ink.set_anti_alias(true);
    ink.set_style(otto_kit::skia::PaintStyle::Stroke);
    ink.set_stroke_width(5.0);
    ink.set_stroke_cap(otto_kit::skia::PaintCap::Round);
    ink.set_stroke_join(otto_kit::skia::PaintJoin::Round);
    ink.set_color(Color::from_rgb(0x22, 0x2A, 0x5C));
    let signature = drawn_signature(0.6);
    for stroke in &signature.strokes {
        let mut path = otto_kit::skia::PathBuilder::new();
        for (index, (x, y)) in stroke.iter().enumerate() {
            let at = (180.0 + x * 1.8, 120.0 + y * 1.8);
            if index == 0 {
                path.move_to(at);
            } else {
                path.line_to(at);
            }
        }
        canvas.draw_path(&path.detach(), &ink);
    }
    // A fleck of dust, for the clean-up to deal with.
    ink.set_style(otto_kit::skia::PaintStyle::Fill);
    canvas.draw_circle((90.0, 470.0), 2.0, &ink);
    let info = ImageInfo::new(
        (width, height),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    assert!(surface.read_pixels(&info, &mut rgba, width as usize * 4, (0, 0)));
    InkImage {
        width: width as u32,
        height: height as u32,
        rgba,
    }
}

/// [`photo_of_signature`] as Use keeps it.
fn photo_signature() -> Ink {
    use crate::signature::ink;
    let photo = photo_of_signature();
    let gray = ink::Gray::from_rgb4(photo.width, photo.height, &photo.rgba, true).expect("grey");
    let prepared = ink::prepare(&gray);
    let found = ink::extract(&prepared, ink::otsu(&prepared), crate::signature::PHOTO_INK)
        .expect("ink in the photo");
    Ink::Picture(crate::signature::Picture::new(found).expect("a picture"))
}

/// The whole window with the chat open beside the document and the markup
/// strip showing: wide enough for every tool, then with the chat taking its
/// width from the document.
#[test]
#[ignore = "writes PNGs to look at"]
fn render_chat_open_header() {
    let out =
        std::path::PathBuf::from(std::env::var("OTTO_RENDER_OUT").unwrap_or_else(|_| ".".into()));
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir.path().join("Harbour Library.pdf");
    std::fs::write(&path, pdf()).expect("the pdf written");
    let theme = if Viewer::new(path.clone(), WINDOW).dark() {
        Theme::dark()
    } else {
        Theme::light()
    };
    for (room, name) in [
        ((1920.0, 1080.0), "8-chat-open-header.png"),
        (WINDOW, "8-chat-open-header-narrow.png"),
    ] {
        let mut viewer = viewer(&path);
        viewer.room = Some(room);
        viewer.toggle_chat();
        let mut chat = crate::chat::Chat::new(path.clone(), viewer.dark());
        let mut shot = surface(viewer.size);
        let canvas = shot.canvas();
        canvas.clear(crate::app::ground(&theme));
        crate::content::draw(canvas, &viewer, &theme);
        let panel = viewer.chat_rect().expect("the chat showing");
        crate::chat::draw_ground(canvas, panel, &theme);
        chat.draw(canvas, panel, &theme);
        crate::chrome::draw(canvas, &viewer, &theme);
        write(&mut shot, &out, name);
    }
}
