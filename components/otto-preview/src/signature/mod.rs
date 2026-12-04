//! The person's signatures: drawn on a pad or lifted off a photo, kept, and
//! placed on any document after that.
//!
//! Each is a file of its own in `$XDG_DATA_HOME/otto/signatures/`, readable
//! by its owner only: a drawn one as its strokes (`<id>.json`), so it is as
//! sharp at any size and goes into the document as ink every reader draws;
//! one from a photo as its ink on nothing (`<id>.png`), placed as a picture.
//! `index.json` beside them keeps their order and the one used last. A
//! signature kept by an older Studio in `otto/signature.json` moves in as
//! the first.
//!
//! The cards over the window are here too: the pad a signature is drawn on
//! ([`pad`]), the one that takes it from a photo ([`photo`]), and the list
//! to delete one from ([`manage`]).

// Rust guideline compliant 2026-02-21

pub mod ink;
mod manage;
mod pad;
pub mod photo;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use otto_kit::components::label::Label;
use otto_kit::prelude::*;
use otto_kit::skia::{
    images, AlphaType, BlendMode, ColorType, Data, EncodedImageFormat, FilterMode, Image,
    ImageInfo, MipmapMode, PaintCap, PaintJoin, PaintStyle, PathBuilder, Point, RRect,
    SamplingOptions,
};
use otto_kit::typography::styles;
use serde::{Deserialize, Serialize};

pub use ink::InkImage;
pub use manage::Manage;
pub use pad::Pad;
pub use photo::Photo;

/// The colour a photo's ink is kept in: near-black, a touch blue, as a pen's.
pub const PHOTO_INK: [u8; 3] = [0x16, 0x1A, 0x2C];
/// The colour a drawn signature is placed in.
pub const DRAWN_INK: otto_pdf::Rgb = otto_pdf::Rgb(0.07, 0.12, 0.35);
/// Room around a card's edge.
const MARGIN: f32 = 20.0;
/// The card's title row.
const TITLE_H: f32 = 30.0;
/// The card's corner radius.
const CARD_RADIUS: f32 = 14.0;

/// A drawn signature: strokes in the pad's points.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Signature {
    pub strokes: Vec<Vec<(f32, f32)>>,
}

impl Signature {
    /// The box the strokes take up: left, top, right, bottom.
    fn bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let mut points = self.strokes.iter().flatten();
        let first = points.next()?;
        Some(points.fold(
            (first.0, first.1, first.0, first.1),
            |(l, t, r, b), (x, y)| (l.min(*x), t.min(*y), r.max(*x), b.max(*y)),
        ))
    }

    /// Width over height of the strokes.
    pub fn aspect(&self) -> f32 {
        self.bounds()
            .map(|(l, t, r, b)| (r - l).max(1.0) / (b - t).max(1.0))
            .unwrap_or(1.0)
    }

    /// The strokes scaled to fit `rect` and centred in it, keeping their
    /// shape.
    pub fn fitted(&self, rect: otto_pdf::Rect) -> Vec<Vec<(f32, f32)>> {
        self.fitted_ltrb((rect.left, rect.top, rect.right, rect.bottom))
            .0
    }

    /// The strokes fitted into `(left, top, right, bottom)`, and the scale
    /// they were drawn at.
    fn fitted_ltrb(
        &self,
        (left, top, right, bottom): (f32, f32, f32, f32),
    ) -> (Vec<Vec<(f32, f32)>>, f32) {
        let Some((l, t, r, b)) = self.bounds() else {
            return (Vec::new(), 1.0);
        };
        let (w, h) = ((r - l).max(1.0), (b - t).max(1.0));
        let (room_w, room_h) = (right - left, bottom - top);
        let scale = (room_w / w).min(room_h / h);
        let x0 = left + (room_w - w * scale) / 2.0;
        let y0 = top + (room_h - h * scale) / 2.0;
        let strokes = self
            .strokes
            .iter()
            .map(|stroke| {
                stroke
                    .iter()
                    .map(|(x, y)| (x0 + (x - l) * scale, y0 + (y - t) * scale))
                    .collect()
            })
            .collect();
        (strokes, scale)
    }
}

/// A signature from a photo: its ink on nothing, and that as an image to
/// draw.
#[derive(Debug, Clone)]
pub struct Picture {
    pub pixels: Arc<InkImage>,
    image: Image,
}

impl Picture {
    /// The picture of `pixels`. `None` when they are not the size they say.
    pub fn new(pixels: InkImage) -> Option<Self> {
        let image = rgba_image(pixels.width, pixels.height, &pixels.rgba)?;
        Some(Self {
            pixels: Arc::new(pixels),
            image,
        })
    }
}

/// What a signature is made of.
#[derive(Debug, Clone)]
pub enum Ink {
    /// Drawn on the pad.
    Strokes(Signature),
    /// Lifted off a photo.
    Picture(Picture),
}

impl Ink {
    /// Width over height.
    pub fn aspect(&self) -> f32 {
        match self {
            Self::Strokes(signature) => signature.aspect(),
            Self::Picture(picture) => {
                picture.pixels.width as f32 / picture.pixels.height.max(1) as f32
            }
        }
    }

    /// Paint it fitted into `rect`, keeping its shape, in `color`.
    pub fn draw(&self, canvas: &Canvas, rect: Rect, color: Color) {
        match self {
            Self::Strokes(signature) => {
                let (strokes, scale) =
                    signature.fitted_ltrb((rect.left, rect.top, rect.right, rect.bottom));
                let mut paint = Paint::default();
                paint.set_anti_alias(true);
                paint.set_style(PaintStyle::Stroke);
                // The pad's pen, scaled, but never thinner than a hairline.
                paint.set_stroke_width((pad::PEN_WIDTH * scale).max(1.2));
                paint.set_stroke_cap(PaintCap::Round);
                paint.set_stroke_join(PaintJoin::Round);
                paint.set_color(color);
                for stroke in strokes {
                    let mut path = PathBuilder::new();
                    for (index, at) in stroke.into_iter().enumerate() {
                        if index == 0 {
                            path.move_to(at);
                        } else {
                            path.line_to(at);
                        }
                    }
                    canvas.draw_path(&path.detach(), &paint);
                }
            }
            Self::Picture(picture) => {
                let aspect = self.aspect();
                let (w, h) = if rect.width() / rect.height().max(1.0) > aspect {
                    (rect.height() * aspect, rect.height())
                } else {
                    (rect.width(), rect.width() / aspect)
                };
                let dst =
                    Rect::from_xywh(rect.center_x() - w / 2.0, rect.center_y() - h / 2.0, w, h);
                let mut paint = Paint::default();
                paint.set_anti_alias(true);
                paint.set_color_filter(otto_kit::skia::color_filters::blend(
                    color,
                    BlendMode::SrcIn,
                ));
                canvas.draw_image_rect_with_sampling_options(
                    &picture.image,
                    None,
                    dst,
                    SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear),
                    &paint,
                );
            }
        }
    }

    /// Itself drawn small in black on nothing, `size` points at `scale`, for
    /// a menu to tint.
    pub fn thumbnail(&self, size: (f32, f32), scale: f32) -> Option<Image> {
        let mut surface = otto_kit::skia::surfaces::raster_n32_premul((
            (size.0 * scale).round() as i32,
            (size.1 * scale).round() as i32,
        ))?;
        let canvas = surface.canvas();
        canvas.clear(Color::TRANSPARENT);
        canvas.scale((scale, scale));
        self.draw(
            canvas,
            Rect::from_wh(size.0, size.1).with_inset((1.0, 1.0)),
            Color::BLACK,
        );
        Some(surface.image_snapshot())
    }
}

/// A kept signature.
#[derive(Debug, Clone)]
pub struct Saved {
    /// Its file's name, without the extension.
    pub id: String,
    pub ink: Ink,
}

/// `index.json`: the signatures' order and the one used last.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Index {
    order: Vec<String>,
    current: Option<String>,
}

/// The signatures kept, in their order, and the one used last.
#[derive(Debug, Clone, Default)]
pub struct Store {
    /// Where they are kept; `None` keeps nothing, for a window with nowhere
    /// to keep them.
    dir: Option<PathBuf>,
    saved: Vec<Saved>,
    current: Option<String>,
}

impl Store {
    /// The person's signatures, from `$XDG_DATA_HOME/otto/signatures/`, the
    /// one an older Studio kept moved in first.
    pub fn load() -> Self {
        let Some(data) = otto_kit::xdg::data_home() else {
            return Self::default();
        };
        let otto = data.join("otto");
        Self::at(otto.join("signatures"), Some(&otto.join("signature.json")))
    }

    /// The signatures kept in `dir`, with `legacy`, a lone signature kept
    /// as strokes, moved in first if there is no index yet.
    pub fn at(dir: PathBuf, legacy: Option<&Path>) -> Self {
        let mut store = Self {
            dir: Some(dir),
            ..Self::default()
        };
        if let Some(legacy) = legacy {
            store.migrate(legacy);
        }
        store.reload();
        store
    }

    /// Read them again, for a change another window made.
    pub fn reload(&mut self) {
        let Some(dir) = self.dir.clone() else {
            return;
        };
        let index: Index = std::fs::read_to_string(dir.join("index.json"))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        // Every signature file, in the index's order, then any the index
        // misses in the order they were made (their ids are the time).
        let mut ids: Vec<String> = std::fs::read_dir(&dir)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter_map(|entry| {
                        let path = entry.path();
                        let stem = path.file_stem()?.to_str()?.to_owned();
                        let kind = path.extension()?.to_str()?;
                        (stem != "index"
                            && !stem.starts_with('.')
                            && matches!(kind, "json" | "png"))
                        .then_some(stem)
                    })
                    .collect()
            })
            .unwrap_or_default();
        ids.sort();
        ids.dedup();
        let mut ordered: Vec<String> = index
            .order
            .iter()
            .filter(|id| ids.contains(id))
            .cloned()
            .collect();
        ordered.extend(ids.into_iter().filter(|id| !index.order.contains(id)));
        self.saved = ordered
            .into_iter()
            .filter_map(|id| {
                let ink = read_ink(&dir, &id)?;
                Some(Saved { id, ink })
            })
            .collect();
        self.current = index.current.filter(|id| self.find(id).is_some());
    }

    /// Move a signature kept as `legacy` in as the first, if there is no
    /// index yet. Left where it is if anything goes wrong.
    fn migrate(&mut self, legacy: &Path) {
        let Some(dir) = self.dir.clone() else {
            return;
        };
        if dir.join("index.json").exists() {
            return;
        }
        let Ok(text) = std::fs::read_to_string(legacy) else {
            return;
        };
        let Ok(signature) = serde_json::from_str::<Signature>(&text) else {
            return;
        };
        if signature.strokes.is_empty() {
            return;
        }
        let id = new_id();
        let index = Index {
            order: vec![id.clone()],
            current: Some(id.clone()),
        };
        let moved = write_private(&dir.join(format!("{id}.json")), text.as_bytes())
            .and_then(|()| write_index(&dir, &index))
            .and_then(|()| std::fs::remove_file(legacy));
        if let Err(err) = moved {
            tracing::warn!(%err, "could not move the signature into the signatures folder");
        }
    }

    /// The signatures, in order.
    pub fn list(&self) -> &[Saved] {
        &self.saved
    }

    pub fn is_empty(&self) -> bool {
        self.saved.is_empty()
    }

    fn find(&self, id: &str) -> Option<&Saved> {
        self.saved.iter().find(|saved| saved.id == id)
    }

    /// The one used last, else the newest.
    pub fn current(&self) -> Option<&Saved> {
        self.current
            .as_deref()
            .and_then(|id| self.find(id))
            .or_else(|| self.saved.last())
    }

    /// Make `id` the one placed next.
    ///
    /// # Errors
    ///
    /// When the index cannot be written.
    pub fn choose(&mut self, id: &str) -> std::io::Result<()> {
        if self.find(id).is_none() {
            return Ok(());
        }
        self.current = Some(id.to_owned());
        self.write_index()
    }

    /// Keep `ink` as a new signature, after the others, and make it the
    /// one placed next. Returns its id.
    ///
    /// # Errors
    ///
    /// When there is nowhere to keep it, or it cannot be written.
    pub fn add(&mut self, ink: Ink) -> std::io::Result<String> {
        let dir = self
            .dir
            .clone()
            .ok_or_else(|| std::io::Error::other("no data folder"))?;
        let id = new_id();
        match &ink {
            Ink::Strokes(signature) => {
                let text = serde_json::to_string(signature).map_err(std::io::Error::other)?;
                write_private(&dir.join(format!("{id}.json")), text.as_bytes())?;
            }
            Ink::Picture(picture) => {
                let png = encode_png(&picture.pixels)
                    .ok_or_else(|| std::io::Error::other("the picture would not encode"))?;
                write_private(&dir.join(format!("{id}.png")), &png)?;
            }
        }
        self.saved.push(Saved {
            id: id.clone(),
            ink,
        });
        self.current = Some(id.clone());
        self.write_index()?;
        Ok(id)
    }

    /// Delete `id`, its file and its place in the order.
    ///
    /// # Errors
    ///
    /// When its file or the index cannot be changed.
    pub fn remove(&mut self, id: &str) -> std::io::Result<()> {
        let Some(dir) = self.dir.clone() else {
            return Ok(());
        };
        let Some(at) = self.saved.iter().position(|saved| saved.id == id) else {
            return Ok(());
        };
        let saved = self.saved.remove(at);
        let file = match saved.ink {
            Ink::Strokes(_) => format!("{id}.json"),
            Ink::Picture(_) => format!("{id}.png"),
        };
        match std::fs::remove_file(dir.join(file)) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        if self.current.as_deref() == Some(id) {
            self.current = None;
        }
        self.write_index()
    }

    fn write_index(&self) -> std::io::Result<()> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        let index = Index {
            order: self.saved.iter().map(|saved| saved.id.clone()).collect(),
            current: self.current.clone(),
        };
        write_index(dir, &index)
    }
}

fn write_index(dir: &Path, index: &Index) -> std::io::Result<()> {
    let text = serde_json::to_string(index).map_err(std::io::Error::other)?;
    write_private(&dir.join("index.json"), text.as_bytes())
}

/// A new signature's id: the time in nanoseconds, in hex, so ids sort in
/// the order they were made.
fn new_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    // Two made in the same nanosecond still differ.
    let mut last = LAST.load(Ordering::Relaxed);
    let id = loop {
        let id = now.max(last + 1);
        match LAST.compare_exchange_weak(last, id, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => break id,
            Err(seen) => last = seen,
        }
    };
    format!("{id:016x}")
}

/// The signature `id` in `dir`, whichever kind it is.
fn read_ink(dir: &Path, id: &str) -> Option<Ink> {
    if let Ok(text) = std::fs::read_to_string(dir.join(format!("{id}.json"))) {
        let signature: Signature = serde_json::from_str(&text).ok()?;
        return (!signature.strokes.is_empty()).then_some(Ink::Strokes(signature));
    }
    let bytes = std::fs::read(dir.join(format!("{id}.png"))).ok()?;
    let pixels = decode_rgba(&bytes, None)?;
    Picture::new(pixels).map(Ink::Picture)
}

/// An image of unpremultiplied RGBA pixels.
fn rgba_image(width: u32, height: u32, rgba: &[u8]) -> Option<Image> {
    if rgba.len() != width as usize * height as usize * 4 || width == 0 || height == 0 {
        return None;
    }
    let info = ImageInfo::new(
        (width as i32, height as i32),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    images::raster_from_data(&info, Data::new_copy(rgba), width as usize * 4)
}

/// `pixels` as a PNG.
fn encode_png(pixels: &InkImage) -> Option<Vec<u8>> {
    let image = rgba_image(pixels.width, pixels.height, &pixels.rgba)?;
    let png = image.encode(None, EncodedImageFormat::PNG, None)?;
    Some(png.as_bytes().to_vec())
}

/// A picture file's pixels, as unpremultiplied RGBA, shrunk to fit
/// `max_side` when given.
pub fn decode_rgba(bytes: &[u8], max_side: Option<u32>) -> Option<InkImage> {
    let image = Image::from_encoded(Data::new_copy(bytes))?;
    let (w, h) = (image.width().max(1) as f32, image.height().max(1) as f32);
    let scale = max_side.map_or(1.0, |side| (side as f32 / w.max(h)).min(1.0));
    let (width, height) = (
        (w * scale).round().max(1.0) as u32,
        (h * scale).round().max(1.0) as u32,
    );
    let info = ImageInfo::new(
        (width as i32, height as i32),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let mut surface = otto_kit::skia::surfaces::raster(&info, None, None)?;
    let canvas = surface.canvas();
    canvas.clear(Color::TRANSPARENT);
    canvas.draw_image_rect_with_sampling_options(
        &image,
        None,
        Rect::from_wh(width as f32, height as f32),
        SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear),
        &Paint::default(),
    );
    let mut rgba = vec![0u8; width as usize * height as usize * 4];
    surface
        .read_pixels(&info, &mut rgba, width as usize * 4, (0, 0))
        .then_some(InkImage {
            width,
            height,
            rgba,
        })
}

/// Write `bytes` to `path` for the person alone to read: into a new file
/// beside it, readable by its owner only from the moment it exists, synced,
/// then renamed over `path`, so nobody else ever reads it and nobody reads
/// half of it. The folder is made for its owner alone too.
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::hash::{BuildHasher, Hasher};
    use std::io::Write;
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};

    let dir = path
        .parent()
        .ok_or_else(|| std::io::Error::other("no folder to keep it in"))?;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    // A name nobody can guess ahead of time: the standard library's random
    // hash keys over the clock and the process.
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    hasher.write_u128(now.as_nanos());
    hasher.write_u32(std::process::id());
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let temp = dir.join(format!(".{name}.{:016x}", hasher.finish()));
    // `create_new` never opens a file, or a link, already there.
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)?;
    let written = file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .and_then(|()| std::fs::rename(&temp, path));
    drop(file);
    if let Err(err) = written {
        let _ = std::fs::remove_file(&temp);
        return Err(err);
    }
    if let Ok(dir) = std::fs::File::open(dir) {
        let _ = dir.sync_all();
    }
    Ok(())
}

/// What a press or a key on a card asks the window for.
#[derive(Debug, Clone)]
pub enum CardAction {
    /// Nothing beyond the card's own change.
    None,
    /// Put the card away, keeping nothing.
    Close,
    /// Keep this as a new signature and put the card away.
    Keep(Ink),
    /// Delete the signature with this id; the card stays.
    Delete(String),
    /// Ask for a picture of a signature to take it from.
    ChoosePicture,
}

/// A card over the window, for the signatures.
#[derive(Debug)]
pub enum Card {
    /// Drawing a new one.
    Pad(Pad),
    /// Taking one from the camera or a picture.
    Photo(Photo),
    /// The kept ones, to delete.
    Manage(Manage),
}

impl Card {
    /// A press at `at` in a window of `size`.
    pub fn press(&mut self, size: (f32, f32), at: Point, store: &Store) -> CardAction {
        match self {
            Self::Pad(pad) => pad.press(size, at),
            Self::Photo(photo) => photo.press(size, at),
            Self::Manage(manage) => manage.press(size, at, store),
        }
    }

    /// The pointer moved. Returns whether the card changed.
    pub fn motion(&mut self, size: (f32, f32), at: Point, store: &Store) -> bool {
        match self {
            Self::Pad(pad) => pad.motion(size, at),
            Self::Photo(photo) => photo.motion(size, at),
            Self::Manage(manage) => manage.motion(size, at, store),
        }
    }

    /// The button went up at `at`.
    pub fn release(&mut self, size: (f32, f32), at: Point, store: &Store) -> CardAction {
        match self {
            Self::Pad(pad) => pad.release(size, at),
            Self::Photo(photo) => photo.release(size, at),
            Self::Manage(manage) => manage.release(size, at, store),
        }
    }

    /// Paint the card over a window of `size`.
    pub fn draw(&self, canvas: &Canvas, size: (f32, f32), theme: &Theme, store: &Store) {
        match self {
            Self::Pad(pad) => pad.draw(canvas, size, theme),
            Self::Photo(photo) => photo.draw(canvas, size, theme),
            Self::Manage(manage) => manage.draw(canvas, size, theme, store),
        }
    }

    /// Step what moves on its own: the camera's frames. Returns whether
    /// the card changed.
    pub fn tick(&mut self) -> bool {
        match self {
            Self::Photo(photo) => photo.tick(),
            Self::Pad(_) | Self::Manage(_) => false,
        }
    }

    /// Whether it needs a clock rather than waiting for input: the camera
    /// is starting, and is given up on if it never shows a frame.
    pub fn waiting(&self) -> bool {
        matches!(self, Self::Photo(photo) if photo.waiting())
    }
}

/// The window dimmed under a card, and the card's solid ground: nothing is
/// blurred behind a card drawn on the window itself.
fn draw_ground(canvas: &Canvas, size: (f32, f32), card: Rect, theme: &Theme) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(Color::from_argb(0x55, 0, 0, 0));
    canvas.draw_rect(Rect::from_wh(size.0, size.1), &paint);
    let shape = RRect::new_rect_xy(card, CARD_RADIUS, CARD_RADIUS);
    paint.set_color(theme.shadow);
    paint.set_mask_filter(otto_kit::skia::MaskFilter::blur(
        otto_kit::skia::BlurStyle::Normal,
        12.0,
        false,
    ));
    canvas.draw_rrect(shape.with_offset((0.0, 6.0)), &paint);
    paint.set_mask_filter(None);
    paint.set_color(theme.solid_card());
    canvas.draw_rrect(shape, &paint);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(Theme::HAIRLINE_WIDTH);
    paint.set_color(theme.hairline());
    canvas.draw_rrect(shape, &paint);
}

/// A card's title, centred over `width` from `left`, in its title row.
fn draw_title(canvas: &Canvas, text: String, card: Rect, theme: &Theme) {
    Label::new(text)
        .with_style(styles::HEADLINE)
        .with_color(theme.text_primary)
        .with_width(card.width() - 2.0 * MARGIN)
        .centered_on(card.left + MARGIN, card.top + MARGIN + TITLE_H / 2.0 - 4.0)
        .render(canvas);
}

/// White paper with rounded corners, for ink to show on.
fn draw_paper(canvas: &Canvas, rect: Rect) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(Color::WHITE);
    canvas.draw_rrect(RRect::new_rect_xy(rect, 8.0, 8.0), &paint);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(1.0);
    paint.set_color(Color::from_argb(30, 0, 0, 0));
    canvas.draw_rrect(RRect::new_rect_xy(rect, 8.0, 8.0), &paint);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signature_is_written_for_its_owner_alone_and_whole() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("otto/signatures/index.json");
        write_private(&path, b"first").unwrap();
        write_private(&path, b"second").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"second");
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(path.parent().unwrap()), 0o700);
        let names: Vec<_> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, vec![std::ffi::OsString::from("index.json")]);
    }

    fn signature() -> Signature {
        Signature {
            strokes: vec![vec![(10.0, 20.0), (110.0, 70.0)]],
        }
    }

    fn picture() -> Ink {
        let mut rgba = vec![0u8; 4 * 3 * 4];
        rgba[3] = 255;
        Ink::Picture(
            Picture::new(InkImage {
                width: 4,
                height: 3,
                rgba,
            })
            .unwrap(),
        )
    }

    #[test]
    fn a_signature_fits_a_box_keeping_its_shape() {
        let fitted = signature().fitted(otto_pdf::Rect::new(0.0, 0.0, 100.0, 100.0));
        // 100 × 50 strokes in a 100 × 100 box: full width, centred down it.
        assert_eq!(fitted, vec![vec![(0.0, 25.0), (100.0, 75.0)]]);
        assert!((signature().aspect() - 2.0).abs() < 1e-4);
    }

    #[test]
    fn the_old_signature_moves_in_and_stays_the_one_used() {
        let home = tempfile::tempdir().unwrap();
        let legacy = home.path().join("signature.json");
        std::fs::write(&legacy, serde_json::to_string(&signature()).unwrap()).unwrap();
        let dir = home.path().join("signatures");
        let store = Store::at(dir.clone(), Some(&legacy));
        assert_eq!(store.list().len(), 1);
        assert!(!legacy.exists());
        let Some(Ink::Strokes(kept)) = store.current().map(|saved| &saved.ink) else {
            panic!("the old signature, as strokes");
        };
        assert_eq!(*kept, signature());
        // A second start finds it there and moves nothing again.
        std::fs::write(&legacy, "not a signature").unwrap();
        let again = Store::at(dir, Some(&legacy));
        assert_eq!(again.list().len(), 1);
        assert!(legacy.exists());
    }

    #[test]
    fn signatures_keep_their_order_the_last_used_and_their_kind() {
        let home = tempfile::tempdir().unwrap();
        let dir = home.path().join("signatures");
        let mut store = Store::at(dir.clone(), None);
        assert!(store.is_empty());
        let drawn = store.add(Ink::Strokes(signature())).unwrap();
        let photo = store.add(picture()).unwrap();
        assert_eq!(store.current().unwrap().id, photo);
        store.choose(&drawn).unwrap();

        let read = Store::at(dir.clone(), None);
        let ids: Vec<&str> = read.list().iter().map(|saved| saved.id.as_str()).collect();
        assert_eq!(ids, vec![drawn.as_str(), photo.as_str()]);
        assert_eq!(read.current().unwrap().id, drawn);
        let Ink::Picture(kept) = &read.list()[1].ink else {
            panic!("the photo, as a picture");
        };
        assert_eq!((kept.pixels.width, kept.pixels.height), (4, 3));
        assert_eq!(kept.pixels.rgba[3], 255);

        store.remove(&drawn).unwrap();
        let read = Store::at(dir.clone(), None);
        assert_eq!(read.list().len(), 1);
        // With the one used last gone, the newest is next.
        assert_eq!(read.current().unwrap().id, photo);
        assert!(!dir.join(format!("{drawn}.json")).exists());
    }
}
