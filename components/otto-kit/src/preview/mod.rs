//! Drawing a file preview.
//!
//! The vocabulary a previewer produces, and the draw functions that paint it.
//! Deliberately split from whoever *decodes* the file: this half takes a
//! canvas, a rect, an already-decoded [`Preview`] and a theme, and paints. It
//! has no `AppContext`, no `wayland-client`, and no runtime — so the compositor
//! can draw a preview server-side (a file thumbnail in the dock) with none of
//! the client machinery, exactly as it already draws titlebars and menus.
//!
//! The set of [`Preview`] shapes is **closed on purpose**. A new content type
//! adds a decoder that produces one of these; it does not add a variant or a
//! drawing path. That is what keeps a PDF card and an audio card looking like
//! the same object rather than like two applications.
//!
//! State stays with the caller, per the toolkit's draw/hit-test convention:
//! [`layout`] computes the geometry once, [`draw`] paints it, and
//! [`PreviewLayout::row_at`] answers what is under a point. Both halves read
//! the same geometry, so they cannot drift.

pub mod document;
pub mod selection;

pub use document::{Block, Span, SpanStyle};
pub use selection::{
    draw_selection, selection_lines, selection_text, word_at, word_near, WordSelection,
};

use skia_safe::{BlurStyle, Canvas, Color, Contains, Image, MaskFilter, Paint, Rect};

use crate::common::Renderable;
use crate::components::label::Label;
use crate::theme::Theme;
use crate::typography::{styles, TextStyle};

/// Decoded pixels: premultiplied RGBA, tightly packed.
///
/// One picture, or an animation — a GIF, an animated WEBP — held as its
/// frames stacked in `data`, all the same size, in order. A still image is
/// the same thing with one frame and no delays, so everything that draws a
/// picture keeps working without knowing animations exist; only a host that
/// wants to *play* one asks [`Pixels::frames`] how many there are.
#[derive(Debug, Clone)]
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    /// The source's true size, which is what zoom is measured against. Larger
    /// than `width`/`height` for a scaled decode.
    pub intrinsic_width: u32,
    pub intrinsic_height: u32,
    /// Every frame, one after another. Frame `i` starts at
    /// `i * width * height * 4`.
    pub data: Vec<u8>,
    /// How long each frame is shown, in milliseconds. Empty for a still
    /// image, which is what all but the animated decoders produce.
    pub frame_delays: Vec<u32>,
    /// Text recognised in the picture, in reading order, with boxes in the
    /// coordinates of `data`. Empty when nothing was recognised or no
    /// recogniser ran; a picture with words draws exactly like one without
    /// until a selection is made.
    pub words: Vec<Word>,
}

/// One page of a [`Preview::Pages`] document.
///
/// The size is the page's own, in whatever unit the decoder measures pages in
/// — points, for a PDF — and is what the strip is laid out from. It is known
/// for every page from the moment the document is opened, which is what lets
/// a fifty-page document scroll immediately with two pages rasterised.
#[derive(Debug, Clone)]
pub struct Page {
    pub width: f32,
    pub height: f32,
    /// The rasterised page, once a host has asked for it and it has arrived.
    pub pixels: Option<Pixels>,
}

impl Page {
    /// A page whose size is known and whose pixels are not.
    pub fn blank(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            pixels: None,
        }
    }
}

/// One recognised word: where it is on the decoded picture and what it says.
///
/// `block`, `paragraph` and `line` are the recogniser's reading-order
/// groups, so a drag across words selects text in the order it reads rather
/// than the order the pointer swept it, and copying puts breaks where the
/// recogniser saw them.
#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    /// What the recogniser read, with no tab or newline in it.
    pub text: String,
    /// The word's box, in the coordinates of the decoded picture.
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
    /// 0–100, the recogniser's confidence in `text`.
    pub confidence: u8,
    /// The recogniser's reading-order groups, outermost first. A recogniser
    /// that reports none of them puts every word in the same one.
    pub block: u32,
    pub paragraph: u32,
    pub line: u32,
}

impl Word {
    /// The word's box as a rect, in decoded-picture coordinates.
    pub fn rect(&self) -> Rect {
        Rect::from_xywh(
            self.left as f32,
            self.top as f32,
            self.width as f32,
            self.height as f32,
        )
    }
}

impl Pixels {
    /// How far this decode can be zoomed before it starts inventing detail.
    pub fn native_scale(&self) -> f32 {
        if self.width == 0 {
            return 1.0;
        }
        self.intrinsic_width as f32 / self.width as f32
    }

    /// How many frames this holds. At least one: a still picture is an
    /// animation of length one that nobody has to treat as one.
    pub fn frames(&self) -> usize {
        self.frame_delays.len().max(1)
    }

    /// Whether this is worth running a clock for.
    pub fn is_animated(&self) -> bool {
        self.frames() > 1
    }

    /// How long frame `index` is shown.
    ///
    /// A GIF may ask for no delay at all, which every browser has read as
    /// "the author meant the default" since the format's first decade —
    /// honouring a 0 ms frame literally would spin an animation past what
    /// anyone can see. Anything below [`Self::MIN_DELAY_MS`] is treated as
    /// [`Self::DEFAULT_DELAY_MS`], which is what that convention amounts to.
    pub fn delay(&self, index: usize) -> std::time::Duration {
        let frames = self.frames();
        let millis = self
            .frame_delays
            .get(index % frames)
            .copied()
            .unwrap_or(Self::DEFAULT_DELAY_MS);
        let millis = if millis < Self::MIN_DELAY_MS {
            Self::DEFAULT_DELAY_MS
        } else {
            millis
        };
        std::time::Duration::from_millis(millis as u64)
    }

    /// Below this a frame delay is taken as unset rather than as a request.
    pub const MIN_DELAY_MS: u32 = 20;
    /// What an unset delay means, by the convention every GIF renderer shares.
    pub const DEFAULT_DELAY_MS: u32 = 100;

    /// Wrap one frame as a Skia image, wrapping round for an index past the
    /// end so a host's frame counter never has to be clamped. Copies once,
    /// because the image outlives the borrow in every caller here.
    pub fn frame_image(&self, index: usize) -> Option<Image> {
        if self.width == 0 || self.height == 0 {
            return None;
        }
        let info = skia_safe::ImageInfo::new(
            (self.width as i32, self.height as i32),
            skia_safe::ColorType::RGBA8888,
            skia_safe::AlphaType::Premul,
            None,
        );
        let row_bytes = self.width as usize * 4;
        let frame_bytes = row_bytes.checked_mul(self.height as usize)?;
        // A buffer that contradicts its dimensions must not be wrapped: Skia
        // would read past the end of it.
        if self.data.len() != frame_bytes.checked_mul(self.frames())? {
            return None;
        }
        let start = frame_bytes * (index % self.frames());
        let frame = self.data.get(start..start + frame_bytes)?;
        skia_safe::images::raster_from_data(&info, skia_safe::Data::new_copy(frame), row_bytes)
    }

    /// The first frame — the whole picture, for a still image.
    pub fn to_image(&self) -> Option<Image> {
        self.frame_image(0)
    }
}

/// How an image preview is zoomed and panned.
///
/// `scale` multiplies the *fitted* size rather than the source's own, so 1.0
/// is always "the whole picture, as large as the box allows" whatever the
/// image and the box happen to be. `offset` then drags that blown-up rect
/// away from the centre it is otherwise pinned to, as far as the picture has
/// slack over its box and no further. `band` is the exception to that "no
/// further": a host pulling the picture past its stop puts the overshoot
/// there, where nothing clamps it.
///
/// Only [`Preview::Pixels`] honours it. Everything else is laid out to fit by
/// construction and [`clamp_zoom`] pins it back to [`Zoom::FIT`], so a host
/// can carry one zoom for whatever the previewer happened to return without
/// asking what that was.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Zoom {
    /// Multiplier over the fitted size; 1.0 is fit.
    pub scale: f32,
    /// How far the zoomed content is dragged from centred, in the box's own
    /// pixels.
    pub offset: (f32, f32),
    /// How far the picture is pulled *past* its stop, in the same pixels —
    /// the rubber band, which a host holds only while a gesture is stretching
    /// it or a spring is bringing it home.
    ///
    /// Kept apart from `offset` rather than folded into it because the two
    /// answer different questions: `offset` is where the picture is allowed
    /// to be, and is clamped on every call, while this is a temporary
    /// displacement that is deliberately not. Everything that reads a `Zoom`
    /// to decide what may happen next — how far there is left to pan,
    /// whether the picture is at fit — reads `offset` and is unaffected;
    /// only the drawing adds this in.
    pub band: (f32, f32),
}

impl Default for Zoom {
    fn default() -> Self {
        Self::FIT
    }
}

impl Zoom {
    /// The whole picture, centred: where every preview starts.
    pub const FIT: Zoom = Zoom {
        scale: 1.0,
        offset: (0.0, 0.0),
        band: (0.0, 0.0),
    };

    /// The top of the content, whatever its size and whatever box it is
    /// drawn in: a document opens at its first page rather than half way
    /// down it.
    ///
    /// An offset is measured from the *centre* of the box, so "the top" is a
    /// different number for every document in every panel — and a session is
    /// built before anything knows which panel it will be drawn in. Asking
    /// for further than there is clears that up: every path that reads a zoom
    /// clamps it first, and clamping this lands on exactly the top.
    pub const TOP: Zoom = Zoom {
        scale: 1.0,
        offset: (0.0, f32::INFINITY),
        band: (0.0, 0.0),
    };

    /// The furthest in a preview goes. Past roughly this a decode meant for a
    /// panel is only showing its own resampling, so more zoom buys nothing.
    pub const MAX: f32 = 8.0;

    /// Below this, a zoom is snapped back to fit. A pinch that ends a hair
    /// above 1.0 leaves an image very slightly larger than its box, which
    /// pans by a pixel or two and never quite looks centred; there is no
    /// useful state between "fit" and "visibly zoomed in".
    pub const SNAP: f32 = 1.02;

    /// Whether this is the resting state — nothing to pan, nothing to reset.
    pub fn is_fit(&self) -> bool {
        *self == Self::FIT
    }

    /// Where `preview` rests when it is first shown: at the top for
    /// something read from the top down — a paginated strip or a Markdown
    /// document — and at fit for everything else.
    pub fn resting(preview: &Preview) -> Zoom {
        match preview {
            Preview::Pages { .. } | Preview::Document { .. } => Self::TOP,
            _ => Self::FIT,
        }
    }
}

/// One row of a listing — an archive entry or a directory child.
#[derive(Debug, Clone, Default)]
pub struct Row {
    pub name: String,
    pub size: u64,
    /// Seconds since the epoch; 0 when the source carries no date.
    pub mtime: i64,
    /// Icon-theme name, resolved by whoever draws.
    pub icon: String,
    pub is_dir: bool,
}

/// A key/value fact on a metadata card.
#[derive(Debug, Clone)]
pub struct Fact {
    pub key: String,
    pub value: String,
}

/// What a previewer produced.
#[derive(Debug, Clone)]
pub enum Preview {
    /// An image, a rendered page, a poster frame.
    Pixels {
        pixels: Pixels,
        /// Total pages for paginated content; 1 for a plain image.
        pages: u32,
        /// Which page `pixels` holds, 1-based.
        page: u32,
    },
    /// A document of pages, stacked into one strip that scrolls.
    ///
    /// Distinct from [`Preview::Pixels`] because a document is not a picture
    /// that happens to have more of itself elsewhere: every page's geometry is
    /// known before any of them is rasterised, so the strip can be laid out,
    /// scrolled and reported on ("page 4 of 30") while most of it is still
    /// blank. A host fills pages in as they come into view and drops them
    /// again when they leave; nothing here requires that all of them, or any
    /// of them, have pixels.
    Pages {
        /// Every page, in order, however few of them are rasterised.
        pages: Vec<Page>,
        /// The document's text, in reading order, boxed in **strip
        /// coordinates** — see [`strip_size`]. One list for the whole
        /// document rather than one per page, because a selection dragged
        /// down a column runs across a page break and the words either side
        /// of it are neighbours in reading order.
        words: Vec<Word>,
    },
    /// Text, already validated as UTF-8 and bounded by the decoder.
    Text {
        lines: Vec<String>,
        truncated: bool,
        /// Carried for a future highlighter, so adding one is not a wire change.
        language: String,
    },
    /// A formatted document: Markdown, decoded into blocks the toolkit draws
    /// with its own typography. Distinct from [`Preview::Text`] because the
    /// two answer different questions — text shows a file's *bytes*, with
    /// line numbers, and this shows what the file *says*.
    Document { blocks: Vec<Block>, truncated: bool },
    /// A listing: archive entries, directory children.
    Rows {
        rows: Vec<Row>,
        truncated: bool,
        summary: String,
    },
    /// Everything described rather than rendered.
    Card {
        title: String,
        subtitle: String,
        facts: Vec<Fact>,
        hero: Option<Pixels>,
        /// Icon-theme names for the file, most specific first, drawn where the
        /// artwork would be when there is none. Empty means "draw nothing".
        icon: Vec<String>,
    },
    /// Nothing could be shown, and why. The file's icon still is.
    Unavailable { reason: String, icon: Vec<String> },
}

// ---------------------------------------------------------------------------
// Metrics
// ---------------------------------------------------------------------------

pub const PADDING: f32 = 20.0;

/// The mount around a picture, which is narrower than the gutter text gets.
///
/// Text and listings need room to breathe: a line that runs to the edge of
/// its card is hard to read and looks like it has been cut off. A photograph
/// is not read, it is looked at — the space around it is a frame, and a wide
/// frame on a preview that is already only part of the window wastes the part
/// the user came to see.
pub const IMAGE_PADDING: f32 = 8.0;

/// The padding this preview is laid out with.
fn padding_for(preview: &Preview) -> f32 {
    match preview {
        Preview::Pixels { .. } | Preview::Pages { .. } => IMAGE_PADDING,
        _ => PADDING,
    }
}
pub const ROW_HEIGHT: f32 = 26.0;
pub const LINE_HEIGHT: f32 = 17.0;
/// Width reserved for a row's size column.
pub const SIZE_COLUMN: f32 = 84.0;

/// Clear space between a row's name and the size beside it, so a cropped name
/// stops short of the number rather than touching it.
const NAME_GAP: f32 = 8.0;
/// Gutter width for line numbers.
pub const GUTTER: f32 = 46.0;
pub const HERO: f32 = 128.0;
/// The band under an icon that a reason is centred in.
const REASON_BAND: f32 = 40.0;
/// Below this an icon is not worth drawing: the theme has nothing that small
/// that reads, and a smudge is worse than the space it took.
const MIN_ICON: f32 = 16.0;
/// Band heights on a metadata card. Declared rather than inlined so drawing
/// centres text in the same box the layout advances by.
pub const TITLE_BAND: f32 = 34.0;
pub const SUBTITLE_BAND: f32 = 28.0;
pub const FACT_BAND: f32 = 22.0;
pub const CORNER_RADIUS: f32 = 8.0;

/// Clear space between two pages of a strip, in strip units.
///
/// Enough that a page ends visibly rather than running into the next one,
/// and not so much that scrolling spends its time on the gap.
pub const PAGE_GAP: f32 = 14.0;
/// The shadow under a document's page: how soft, and how far it drops.
const PAGE_SHADOW_BLUR: f32 = 5.0;
const PAGE_SHADOW_DROP: f32 = 2.0;

/// The whole document as one thing: the width of its widest page, and the
/// height of every page stacked with [`PAGE_GAP`] between them.
///
/// This is the **strip coordinate space** — the document's own units, with
/// pages laid end to end. Words are boxed in it, hit-testing converts panel
/// points into it, and the layout scales it into the panel. A page's own
/// pixels never enter it, so a strip does not change size as pages are
/// rasterised and dropped.
pub fn strip_size(pages: &[Page]) -> (f32, f32) {
    let width = pages
        .iter()
        .fold(0.0f32, |widest, page| widest.max(page.width));
    let height: f32 = pages.iter().map(|page| page.height).sum();
    let gaps = PAGE_GAP * pages.len().saturating_sub(1) as f32;
    (width.max(1.0), (height + gaps).max(1.0))
}

/// Where page `index` sits in strip coordinates: centred across the strip,
/// stacked down it.
pub fn page_in_strip(pages: &[Page], index: usize) -> Rect {
    let (strip_width, _) = strip_size(pages);
    let top: f32 = pages[..index.min(pages.len())]
        .iter()
        .map(|page| page.height + PAGE_GAP)
        .sum();
    let Some(page) = pages.get(index) else {
        return Rect::from_xywh(0.0, top, 0.0, 0.0);
    };
    Rect::from_xywh(
        (strip_width - page.width) / 2.0,
        top,
        page.width,
        page.height,
    )
}

/// Words boxed in one page's own pixels, moved into the strip's coordinates.
///
/// A recogniser reads a *page image* and answers in its pixels; a selection
/// runs down the whole document and is made in strip coordinates. This is the
/// one conversion between them, so a page recognised at any size lands in the
/// same place as one whose words came from the document's text layer.
pub fn words_in_strip(
    pages: &[Page],
    index: usize,
    words: &[Word],
    source_width: u32,
    source_height: u32,
) -> Vec<Word> {
    if source_width == 0 || source_height == 0 || index >= pages.len() {
        return Vec::new();
    }
    let rect = page_in_strip(pages, index);
    let sx = rect.width() / source_width as f32;
    let sy = rect.height() / source_height as f32;
    words
        .iter()
        .map(|word| Word {
            left: (rect.left + word.left as f32 * sx).max(0.0) as u32,
            top: (rect.top + word.top as f32 * sy).max(0.0) as u32,
            width: (word.width as f32 * sx) as u32,
            height: (word.height as f32 * sy) as u32,
            ..word.clone()
        })
        .collect()
}

/// Geometry shared by drawing and hit-testing.
#[derive(Debug, Clone)]
pub struct PreviewLayout {
    /// The whole content area.
    pub bounds: Rect,
    /// Where the content actually landed. For an image this is the fitted
    /// rectangle after the zoom has been applied to it; for a listing it is
    /// the table.
    pub content: Rect,
    /// The box the content is laid out inside: `bounds` less the padding.
    /// A zoomed image is clamped and clipped to this, so panning stops with
    /// the picture still covering it rather than sliding off the panel.
    pub inner: Rect,
    /// Where an image lands at [`Zoom::FIT`], whatever the zoom in force.
    /// Zoom is measured against this, so a gesture means the same thing on a
    /// wide picture and a tall one.
    pub fit: Rect,
    /// One rect per page, in panel coordinates, for a document. Every page
    /// is in it, including the ones scrolled off either end — which is what
    /// a host reads to decide which pages to ask for and which to drop.
    /// Empty for everything else.
    pub page_rects: Vec<Rect>,
    /// One rect per visible row, for listings. Empty otherwise.
    pub row_rects: Vec<Rect>,
    /// Every line of a wrapped document, visible or not — the count is what
    /// a host scrolls against. Empty for everything else.
    pub doc_lines: Vec<document::Line>,
    /// How many rows fit, whether or not that many exist.
    pub visible_rows: usize,
}

impl PreviewLayout {
    /// Which row is under a point, if any. The caller decides what that means.
    pub fn row_at(&self, x: f32, y: f32) -> Option<usize> {
        self.row_rects
            .iter()
            .position(|rect| rect.contains(skia_safe::Point::new(x, y)))
    }
}

impl PreviewLayout {
    /// Where a document's pages show: the inner box run out to the top and
    /// bottom of the bounds. Pages are laid out inside the padding but scroll
    /// through it, so they pass under whatever sits on the panel's edge (a
    /// header and its shadow) instead of being cut off a margin short of it.
    pub fn page_view(&self) -> Rect {
        Rect::from_ltrb(
            self.inner.left,
            self.bounds.top,
            self.inner.right,
            self.bounds.bottom,
        )
    }
}

/// The box the content is laid out inside: the bounds, less the padding that
/// keeps content off the edge of whatever card it is drawn on.
fn inner_of(bounds: Rect, preview: &Preview) -> Rect {
    let padding = padding_for(preview);
    Rect::from_ltrb(
        bounds.left + padding,
        bounds.top + padding,
        bounds.right - padding,
        bounds.bottom - padding,
    )
}

/// Bring a requested zoom into range for this preview in this box.
///
/// Two things are clamped, and both are geometry rather than policy, which is
/// why they live here beside the layout rather than in whatever host is
/// holding the gesture. The scale is held between fit and [`Zoom::MAX`], with
/// the low end snapped back to exactly fit. The offset is then held to the
/// slack the zoomed picture actually has over its box, so the image can never
/// be dragged so far that its own edge comes inside the frame — and a picture
/// with no slack, which is every picture at fit, cannot be panned at all.
///
/// Idempotent, and safe to call on a zoom that is already in range: the host
/// stores what this returns and drawing re-clamps it anyway, because the box
/// changes size underneath a stored zoom whenever the window is resized.
pub fn clamp_zoom(bounds: Rect, preview: &Preview, zoom: Zoom) -> Zoom {
    let inner = inner_of(bounds, preview);
    let Some(fitted) = fitted_content(inner, preview) else {
        // Text, listings and cards are laid out to fit by construction. A
        // zoom on one is not clamped, it is refused.
        return Zoom::FIT;
    };
    // A document is text set at the panel's width, not a picture of it:
    // it scrolls, but a pinch has nothing to magnify.
    let scale = if zoom.scale <= Zoom::SNAP || matches!(preview, Preview::Document { .. }) {
        1.0
    } else {
        zoom.scale.min(Zoom::MAX)
    };
    let slack_x = ((fitted.width() * scale - inner.width()) / 2.0).max(0.0);
    let slack_y = ((fitted.height() * scale - inner.height()) / 2.0).max(0.0);
    Zoom {
        scale,
        offset: (
            zoom.offset.0.clamp(-slack_x, slack_x),
            zoom.offset.1.clamp(-slack_y, slack_y),
        ),
        // Carried through untouched: the band is the one part of a zoom that
        // is meant to be out of range, and a host that is not banding has it
        // at zero anyway. A picture snapped back to fit has nothing to be
        // stretched past, though, so that case drops it.
        band: if scale == 1.0 { (0.0, 0.0) } else { zoom.band },
    }
}

/// The zoom that leaves the pixel under `focus` where it is while the scale
/// changes to `scale`.
///
/// This is what makes a pinch feel like it is grabbing the picture rather
/// than the panel: the point between the fingers is the one fixed point of
/// the transform. `focus` is in the same coordinates as `bounds`. The result
/// is already clamped, so a pinch that runs past either end of the range
/// simply stops moving instead of sliding the image away under the fingers.
pub fn zoom_about(
    bounds: Rect,
    preview: &Preview,
    current: Zoom,
    scale: f32,
    focus: (f32, f32),
) -> Zoom {
    let current = clamp_zoom(bounds, preview, current);
    // Clamp the target first: the ratio below has to be the scale change that
    // will actually be drawn, or the offset compensates for a zoom that never
    // happens and the picture drifts at the ends of the range.
    let target = clamp_zoom(bounds, preview, Zoom { scale, ..current });
    let inner = inner_of(bounds, preview);
    let ratio = target.scale / current.scale;
    // Where the content's centre is now, and where scaling about the focal
    // point sends it.
    let centre = (
        inner.center_x() + current.offset.0,
        inner.center_y() + current.offset.1,
    );
    let moved = (
        focus.0 + (centre.0 - focus.0) * ratio,
        focus.1 + (centre.1 - focus.1) * ratio,
    );
    clamp_zoom(
        bounds,
        preview,
        Zoom {
            scale: target.scale,
            offset: (moved.0 - inner.center_x(), moved.1 - inner.center_y()),
            // A pinch places the picture outright, so whatever it was being
            // stretched by is over.
            band: (0.0, 0.0),
        },
    )
}

/// The fitted rect blown up by `zoom` about the box's centre and dragged by
/// the zoom's offset.
fn zoomed(inner: Rect, fitted: Rect, zoom: Zoom) -> Rect {
    let (w, h) = (fitted.width() * zoom.scale, fitted.height() * zoom.scale);
    let cx = inner.center_x() + zoom.offset.0 + zoom.band.0;
    let cy = inner.center_y() + zoom.offset.1 + zoom.band.1;
    Rect::from_ltrb(cx - w / 2.0, cy - h / 2.0, cx + w / 2.0, cy + h / 2.0)
}

/// How far a decode of `pixels` may be blown back up to fill its box.
///
/// A still picture is decoded at the size it will be shown, so this is 1.0
/// and a small file stays small: a 48-pixel icon stretched across the panel
/// would be a worse preview than an honest little picture.
///
/// An animation is the exception. Its frames are shrunk to bring the whole
/// strip inside the budget — because the file is *long*, not because it is
/// small — so drawing them at their own size would show a large GIF as a
/// postage stamp. It may grow back to the size the file actually is, and no
/// further.
fn max_scale(pixels: &Pixels) -> f32 {
    if pixels.is_animated() {
        pixels.native_scale().max(1.0)
    } else {
        1.0
    }
}

/// Where the content will be drawn, computed without drawing it.
///
/// `zoom` applies to images only; pass [`Zoom::FIT`] for a host that does not
/// offer zooming. It is clamped here rather than trusted, because the box a
/// stored zoom was clamped against is not the box it is drawn in after a
/// resize.
pub fn layout(bounds: Rect, preview: &Preview, first_row: usize, zoom: Zoom) -> PreviewLayout {
    let inner = inner_of(bounds, preview);

    match preview {
        Preview::Pages { pages, .. } => {
            let fitted = fitted_content(inner, preview).unwrap_or(inner);
            let zoom = clamp_zoom(bounds, preview, zoom);
            let content = zoomed(inner, fitted, zoom);
            let (strip_width, strip_height) = strip_size(pages);
            let page_rects = (0..pages.len())
                .map(|index| {
                    let page = page_in_strip(pages, index);
                    Rect::from_ltrb(
                        content.left + content.width() * page.left / strip_width,
                        content.top + content.height() * page.top / strip_height,
                        content.left + content.width() * page.right / strip_width,
                        content.top + content.height() * page.bottom / strip_height,
                    )
                })
                .collect();
            PreviewLayout {
                bounds,
                content,
                inner,
                fit: fitted,
                page_rects,
                row_rects: Vec::new(),
                doc_lines: Vec::new(),
                visible_rows: 0,
            }
        }
        Preview::Pixels { pixels, .. } => {
            let fitted = fit_up_to(
                inner,
                pixels.width as f32,
                pixels.height as f32,
                max_scale(pixels),
            );
            let zoom = clamp_zoom(bounds, preview, zoom);
            PreviewLayout {
                bounds,
                content: zoomed(inner, fitted, zoom),
                inner,
                fit: fitted,
                page_rects: Vec::new(),
                row_rects: Vec::new(),
                doc_lines: Vec::new(),
                visible_rows: 0,
            }
        }
        Preview::Rows { rows, .. } => {
            let visible = ((inner.height() / ROW_HEIGHT).floor().max(0.0)) as usize;
            let shown = visible.min(rows.len().saturating_sub(first_row));
            let row_rects = (0..shown)
                .map(|index| {
                    let top = inner.top + index as f32 * ROW_HEIGHT;
                    Rect::from_ltrb(inner.left, top, inner.right, top + ROW_HEIGHT)
                })
                .collect();
            PreviewLayout {
                bounds,
                content: inner,
                inner,
                fit: inner,
                page_rects: Vec::new(),
                row_rects,
                doc_lines: Vec::new(),
                visible_rows: visible,
            }
        }
        Preview::Document { blocks, .. } => {
            let lines = document::wrap(blocks, inner.width());
            // Scrolled the way a strip of pages is, by the point: the lines
            // are one tall column at the panel's width, dragged by the zoom's
            // offset.
            let fitted = document_column(inner, &lines);
            let content = zoomed(inner, fitted, clamp_zoom(bounds, preview, zoom));
            // How many whole lines fit from `first_row`, which is what a page
            // key advances by. Measured from the lines themselves rather than
            // from a nominal height: a document's lines are not all one size,
            // so a division would be wrong wherever it mattered.
            let top = lines.get(first_row).map(|line| line.top).unwrap_or(0.0);
            let visible = lines
                .iter()
                .skip(first_row)
                .take_while(|line| line.top + line.height <= top + inner.height())
                .count()
                .max(1);
            PreviewLayout {
                bounds,
                content,
                inner,
                fit: fitted,
                page_rects: Vec::new(),
                row_rects: Vec::new(),
                doc_lines: lines,
                visible_rows: visible,
            }
        }
        Preview::Text { .. } => PreviewLayout {
            bounds,
            content: inner,
            inner,
            fit: inner,
            page_rects: Vec::new(),
            row_rects: Vec::new(),
            doc_lines: Vec::new(),
            visible_rows: ((inner.height() / LINE_HEIGHT).floor().max(0.0)) as usize,
        },
        Preview::Card { .. } | Preview::Unavailable { .. } => PreviewLayout {
            bounds,
            content: inner,
            inner,
            fit: inner,
            page_rects: Vec::new(),
            row_rects: Vec::new(),
            doc_lines: Vec::new(),
            visible_rows: 0,
        },
    }
}

/// Where the content lands at [`Zoom::FIT`], for the previews that have a
/// size of their own to be fitted. `None` for everything laid out to fit by
/// construction, which is everything a zoom is refused for.
fn fitted_content(inner: Rect, preview: &Preview) -> Option<Rect> {
    match preview {
        Preview::Pixels { pixels, .. } => Some(fit_up_to(
            inner,
            pixels.width as f32,
            pixels.height as f32,
            max_scale(pixels),
        )),
        Preview::Pages { pages, .. } if !pages.is_empty() => {
            // A document rests at **one page in the box**: a glance says what
            // the page is — its shape, its margins, where the text sits — and
            // the rest of it is a scroll away. Filling the panel's width
            // instead would crop the first page at the fold, which reads as a
            // picture that did not fit rather than as a document.
            //
            // Fitting the *whole strip* is the other thing this is not: fifty
            // pages shrunk into one box is fifty thumbnails nobody can read.
            Some(fit_page(inner, pages))
        }
        Preview::Document { blocks, .. } => Some(document_column(
            inner,
            &document::wrap(blocks, inner.width()),
        )),
        _ => None,
    }
}

/// How far a document's column has been scrolled up past its box, plus
/// whatever line a host stepping by the line has named.
fn document_offset(geometry: &PreviewLayout, first_row: usize) -> f32 {
    let stepped = geometry
        .doc_lines
        .get(first_row)
        .map_or(0.0, |line| line.top);
    stepped + geometry.inner.top - geometry.content.top
}

/// The link under a point of a Markdown preview laid out as `geometry`, in
/// the same space as the bounds it was laid out in — the hit-test half of
/// [`draw`] for a document.
pub fn link_at(geometry: &PreviewLayout, first_row: usize, x: f32, y: f32) -> Option<&str> {
    document::link_at_scrolled(
        geometry.inner,
        &geometry.doc_lines,
        document_offset(geometry, first_row),
        (x, y),
    )
}

/// The wrapped lines as one column at the box's width, centred on the box
/// the way every fitted rect is. Never shorter than the box, so a document
/// that fits has no slack and rests at its top.
fn document_column(inner: Rect, lines: &[document::Line]) -> Rect {
    let length = lines
        .last()
        .map_or(0.0, |line| line.top + line.height)
        .max(inner.height());
    let top = inner.center_y() - length / 2.0;
    Rect::from_ltrb(inner.left, top, inner.right, top + length)
}

/// How wide page `index` is drawn when the document rests in `bounds` — which
/// is what a rasteriser should be asked for, and no more.
///
/// A page is drawn at a fraction of the panel's width, since it rests whole
/// with a gutter either side. Rasterising a PDF is superlinear in width, so
/// asking for the panel's width instead of the page's is not a little
/// wasteful: on a photograph-heavy page it is the difference between a fifth
/// of a second and two seconds.
pub fn page_raster_width(bounds: Rect, pages: &[Page], index: usize) -> f32 {
    let (strip_width, _) = strip_size(pages);
    let strip = fit_page(bounds, pages);
    let Some(page) = pages.get(index) else {
        return strip.width();
    };
    page.width * strip.width() / strip_width
}

/// The whole strip, at the scale that puts the document's first page inside
/// the box — so the strip itself usually runs a long way past it.
///
/// The width comes from the strip rather than from that page, so a landscape
/// page later in a portrait document is inside the box too rather than
/// hanging over its edges.
fn fit_page(bounds: Rect, pages: &[Page]) -> Rect {
    let (strip_width, strip_height) = strip_size(pages);
    let first = page_in_strip(pages, 0);
    if strip_width <= 0.0 || first.height() <= 0.0 {
        return bounds;
    }
    let scale = (bounds.width() / strip_width).min(bounds.height() / first.height());
    let (w, h) = (strip_width * scale, strip_height * scale);
    let cx = bounds.center_x();
    let cy = bounds.center_y();
    Rect::from_ltrb(cx - w / 2.0, cy - h / 2.0, cx + w / 2.0, cy + h / 2.0)
}

/// The largest rect of the content's aspect ratio that fits inside `bounds`,
/// centred. Content smaller than the box is centred rather than upscaled —
/// blowing up a 16×16 icon to fill a window makes it look broken.
fn fit(bounds: Rect, width: f32, height: f32) -> Rect {
    fit_up_to(bounds, width, height, 1.0)
}

/// [`fit`], but allowed to grow the content up to `max_scale` times its own
/// size. Anything above 1.0 is drawing pixels the decode does not have, so
/// only a caller that knows the decode is smaller than the file asks for it.
fn fit_up_to(bounds: Rect, width: f32, height: f32, max_scale: f32) -> Rect {
    if width <= 0.0 || height <= 0.0 {
        return bounds;
    }
    let scale = (bounds.width() / width)
        .min(bounds.height() / height)
        .min(max_scale.max(1.0));
    let (w, h) = (width * scale, height * scale);
    let cx = bounds.center_x();
    let cy = bounds.center_y();
    Rect::from_ltrb(cx - w / 2.0, cy - h / 2.0, cx + w / 2.0, cy + h / 2.0)
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Paint a preview into `bounds`.
///
/// `first_row` says where in the content the host is: the scroll offset for
/// a listing or a text preview, and the frame for an animated image, which
/// is the same thing — which part of the content is on screen. The caller
/// owns it, as it owns every other piece of interaction state.
///
/// `zoom` magnifies an image and drags it about; it is ignored by everything
/// else. A host with no zoom gesture passes [`Zoom::FIT`] and gets exactly
/// what it got before there was one.
///
/// `resolve_icon` turns a row's icon name into an image. It is a callback
/// rather than a direct call so this module stays free of the icon cache and
/// therefore of any runtime — the compositor and an application resolve icons
/// differently, and neither dependency belongs here.
pub fn draw(
    canvas: &Canvas,
    bounds: Rect,
    preview: &Preview,
    theme: &Theme,
    first_row: usize,
    zoom: Zoom,
    resolve_icon: &dyn Fn(&str, i32) -> Option<Image>,
) {
    let geometry = layout(bounds, preview, first_row, zoom);
    match preview {
        Preview::Pages { pages, .. } => draw_pages(canvas, &geometry, pages, theme),
        Preview::Pixels { pixels, .. } => draw_pixels(canvas, &geometry, pixels, first_row, theme),
        Preview::Text { lines, .. } => draw_text(canvas, &geometry, lines, first_row, theme),
        Preview::Document { .. } => document::draw_scrolled(
            canvas,
            geometry.inner,
            &geometry.doc_lines,
            document_offset(&geometry, first_row),
            theme,
            None,
        ),
        Preview::Rows { rows, .. } => {
            draw_rows(canvas, &geometry, rows, first_row, theme, resolve_icon)
        }
        Preview::Card {
            title,
            subtitle,
            facts,
            hero,
            icon,
        } => draw_card(
            canvas,
            &geometry,
            title,
            subtitle,
            facts,
            hero.as_ref(),
            icon,
            theme,
            resolve_icon,
        ),
        Preview::Unavailable { reason, icon } => {
            draw_unavailable(canvas, &geometry, reason, icon, theme, resolve_icon)
        }
    }
}

/// Paint the pages of a document down their strip.
///
/// A page that has not been rasterised is still drawn — as the paper it will
/// be — so scrolling never runs into a hole where the next page should be,
/// and so the strip's length is visible before its content is. The host sees
/// the same rects in [`PreviewLayout::page_rects`] and asks for the pixels of
/// the ones on screen.
fn draw_pages(canvas: &Canvas, geometry: &PreviewLayout, pages: &[Page], theme: &Theme) {
    let view = geometry.page_view();
    canvas.save();
    canvas.clip_rect(view, None, true);

    let mut paper = Paint::default();
    paper.set_anti_alias(true);
    paper.set_color(theme.fill_quaternary);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    // A soft drop under each page, so it sits on the ground like paper.
    let mut shadow = Paint::default();
    shadow.set_anti_alias(true);
    shadow.set_color(Color::from_argb(
        if theme.is_dark() { 140 } else { 50 },
        0,
        0,
        0,
    ));
    shadow.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, PAGE_SHADOW_BLUR, false));
    let reach = 3.0 * PAGE_SHADOW_BLUR + PAGE_SHADOW_DROP;

    for (index, rect) in geometry.page_rects.iter().enumerate() {
        // Off the top or the bottom of the panel, shadow and all: nothing to
        // draw, and no image to hold on to for it.
        if rect.bottom + reach < view.top || rect.top - reach > view.bottom {
            continue;
        }
        canvas.draw_rect(rect.with_offset((0.0, PAGE_SHADOW_DROP)), &shadow);
        if rect.bottom < view.top || rect.top > view.bottom {
            continue;
        }
        let image = pages
            .get(index)
            .and_then(|page| page.pixels.as_ref())
            .and_then(|pixels| pixels.to_image());
        match image {
            Some(image) => {
                canvas.draw_image_rect_with_sampling_options(
                    &image,
                    None,
                    *rect,
                    skia_safe::sampling_options::SamplingOptions::from(
                        skia_safe::sampling_options::CubicResampler::mitchell(),
                    ),
                    &paint,
                );
            }
            None => {
                canvas.draw_rect(*rect, &paper);
            }
        }
    }
    canvas.restore();
}

fn draw_pixels(
    canvas: &Canvas,
    geometry: &PreviewLayout,
    pixels: &Pixels,
    frame: usize,
    theme: &Theme,
) {
    // Wrapping round is [`Pixels::frame_image`]'s job, so a host that counts
    // frames up for as long as a preview is open never has to wrap it.
    let Some(image) = pixels.frame_image(frame) else {
        return draw_unavailable(
            canvas,
            geometry,
            "this image could not be shown",
            &[],
            theme,
            &|_, _| None,
        );
    };

    // Zoomed in, the content runs past the box it is laid out in; the clip is
    // what turns that box into a window onto the picture rather than letting
    // it spill over the padding and, on a panel, over the card's own corners.
    canvas.save();
    canvas.clip_rect(geometry.inner, None, true);

    // A checkerboard under anything with alpha, so a transparent PNG reads as
    // transparent rather than as the theme's background colour.
    draw_checkerboard(canvas, geometry.content, theme);

    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    canvas.draw_image_rect_with_sampling_options(
        &image,
        None,
        geometry.content,
        // Mitchell: previews are almost always downscaled, and a box filter
        // makes fine detail shimmer.
        skia_safe::sampling_options::SamplingOptions::from(
            skia_safe::sampling_options::CubicResampler::mitchell(),
        ),
        &paint,
    );
    canvas.restore();
}

/// The hairline around a picture drawn into `rect` with corners of `radius`:
/// a single low-contrast edge that closes a white sky off from what is around
/// it and keeps a dark one from reading as a hole. Inset by half the stroke
/// so it lands on the picture's own edge. `faded` is for a picture drawn
/// dimmed, whose edge steps back with it.
///
/// Shared by every host that draws pictures — thumbnails, a wall of photos,
/// the preview panels — so a picture is framed the same wherever it appears.
pub fn draw_picture_edge(canvas: &Canvas, rect: Rect, radius: f32, faded: bool) {
    let mut edge = Paint::default();
    edge.set_anti_alias(true);
    edge.set_style(skia_safe::paint::Style::Stroke);
    edge.set_stroke_width(1.0);
    edge.set_color(Color::from_argb(if faded { 20 } else { 46 }, 0, 0, 0));
    let inner = (radius - 0.5).max(0.0);
    canvas.draw_rrect(
        skia_safe::RRect::new_rect_xy(rect.with_inset((0.5, 0.5)), inner, inner),
        &edge,
    );
}

/// Frame the pictures of a preview laid out in `bounds` the way
/// [`draw`] placed them: the image's own rect, or each page of a document
/// that is on screen. Everything else — text, listings, cards — has no edges
/// of its own and is left alone.
pub fn draw_picture_edges(
    canvas: &Canvas,
    bounds: Rect,
    preview: &Preview,
    first_row: usize,
    zoom: Zoom,
) {
    let geometry = layout(bounds, preview, first_row, zoom);
    canvas.save();
    let clip = match preview {
        Preview::Pages { .. } => geometry.page_view(),
        _ => geometry.inner,
    };
    canvas.clip_rect(clip, None, true);
    match preview {
        Preview::Pixels { .. } => draw_picture_edge(canvas, geometry.content, 0.0, false),
        Preview::Pages { .. } => {
            for rect in &geometry.page_rects {
                if rect.bottom >= clip.top && rect.top <= clip.bottom {
                    draw_picture_edge(canvas, *rect, 0.0, false);
                }
            }
        }
        _ => {}
    }
    canvas.restore();
}

/// The transparency checkerboard, drawn only where the content will land.
fn draw_checkerboard(canvas: &Canvas, rect: Rect, theme: &Theme) {
    const SQUARE: f32 = 8.0;
    canvas.save();
    canvas.clip_rect(rect, None, true);
    let mut paint = Paint::default();
    paint.set_color(theme.fill_quaternary);
    let mut y = rect.top;
    let mut row = 0;
    while y < rect.bottom {
        let mut x = rect.left + if row % 2 == 0 { 0.0 } else { SQUARE };
        while x < rect.right {
            canvas.draw_rect(Rect::from_xywh(x, y, SQUARE, SQUARE), &paint);
            x += SQUARE * 2.0;
        }
        y += SQUARE;
        row += 1;
    }
    canvas.restore();
}

fn draw_text(
    canvas: &Canvas,
    geometry: &PreviewLayout,
    lines: &[String],
    first_row: usize,
    theme: &Theme,
) {
    canvas.save();
    canvas.clip_rect(geometry.content, None, false);

    let mut y = geometry.content.top;
    for (offset, line) in lines
        .iter()
        .skip(first_row)
        .take(geometry.visible_rows + 1)
        .enumerate()
    {
        let number = first_row + offset + 1;
        // Both halves are centred on the *same* line centre. `.at()` with a
        // shared y would not align them: it places the baseline at
        // `y + size * 0.8`, and the gutter and the code are different styles,
        // so the same y would put them on two different baselines. Sharing a
        // centre is the one thing that keeps a small number level with the code
        // beside it whatever either style becomes.
        let centre = y + LINE_HEIGHT / 2.0;

        // The gutter is right-aligned and dimmer than the code: it is
        // reference, not content.
        Label::new(number.to_string())
            .with_style(styles::CAPTION_1)
            .with_color(theme.text_tertiary)
            .with_width(GUTTER - 12.0)
            .with_align(crate::components::label::TextAlign::Right)
            .centered_on(geometry.content.left, centre)
            .render(canvas);

        Label::new(line.clone())
            .with_style(mono())
            .with_color(theme.text_primary)
            .centered_on(geometry.content.left + GUTTER, centre)
            .render(canvas);
        y += LINE_HEIGHT;
    }
    canvas.restore();
}

fn draw_rows(
    canvas: &Canvas,
    geometry: &PreviewLayout,
    rows: &[Row],
    first_row: usize,
    theme: &Theme,
    resolve_icon: &dyn Fn(&str, i32) -> Option<Image>,
) {
    // Two paints, deliberately. A paint's alpha applies to images as well as to
    // fills, so painting the alternating bands with the same paint used for the
    // icons drags every icon after the first band down to the band's alpha and
    // they vanish. Keeping them separate is the fix; sharing one and resetting
    // the colour each time would work until someone added another fill.
    let mut band = Paint::default();
    band.set_anti_alias(true);
    let mut image_paint = Paint::default();
    image_paint.set_anti_alias(true);

    // The same clip the text preview takes. A listing is content of unknown
    // length in both directions, and a row that ends up half outside the panel
    // must be cut off by it rather than drawn across whatever is next to it.
    canvas.save();
    canvas.clip_rect(geometry.content, None, false);

    // Icons are rasterised in device pixels so they land 1:1.
    let scale = canvas.local_to_device_as_3x3().scale_x().abs().max(1.0);
    for (index, rect) in geometry.row_rects.iter().enumerate() {
        let Some(row) = rows.get(first_row + index) else {
            break;
        };
        // Alternating bands: a long listing is much easier to read across.
        if index % 2 == 1 {
            band.set_color(theme.fill_quaternary);
            canvas.draw_rect(*rect, &band);
        }

        let icon_size = 16;
        let mut text_left = rect.left;
        if let Some(icon) = resolve_icon(&row.icon, (icon_size as f32 * scale).round() as i32) {
            let top = rect.top + (ROW_HEIGHT - icon_size as f32) / 2.0;
            crate::icons::draw_icon(
                canvas,
                &icon,
                Rect::from_xywh(rect.left, top, icon_size as f32, icon_size as f32),
                &image_paint,
            );
            text_left += icon_size as f32 + 8.0;
        }

        let cy = rect.center_y();
        // The size column is reserved whether or not this row has a size in
        // it: cropping every name to the same edge keeps the listing a column,
        // where cropping only the rows that need it would leave a ragged one.
        let name_font = styles::SUBHEADLINE.font();
        let room = (rect.right - SIZE_COLUMN - NAME_GAP - text_left).max(0.0);
        Label::new(crate::typography::ellipsize(&name_font, &row.name, room))
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_primary)
            .centered_on(text_left, cy)
            .render(canvas);

        if !row.is_dir && row.size > 0 {
            Label::new(crate::format::file_size(row.size))
                .with_style(styles::CAPTION_1)
                .with_color(theme.text_secondary)
                .with_width(SIZE_COLUMN)
                .with_align(crate::components::label::TextAlign::Right)
                .centered_on(rect.right - SIZE_COLUMN, cy)
                .render(canvas);
        }
    }

    canvas.restore();
}

#[allow(clippy::too_many_arguments)]
fn draw_card(
    canvas: &Canvas,
    geometry: &PreviewLayout,
    title: &str,
    subtitle: &str,
    facts: &[Fact],
    hero: Option<&Pixels>,
    icon: &[String],
    theme: &Theme,
    resolve_icon: &dyn Fn(&str, i32) -> Option<Image>,
) {
    let inner = geometry.content;
    let mut y = inner.top;

    // Artwork, when there is any: cover art, an embedded thumbnail, a poster.
    // Failing that, the file's own icon in the same slot — a card describing a
    // file it could not draw is still a preview *of that kind of file*, and
    // the icon says so at a glance where a table of facts does not.
    let slot = Rect::from_xywh(inner.center_x() - HERO / 2.0, y, HERO, HERO);
    if let Some(image) = hero.and_then(|hero| hero.to_image()) {
        let rect = fit(slot, image.width() as f32, image.height() as f32);
        draw_scaled(canvas, &image, rect);
        y = rect.bottom + PADDING;
    } else if let Some(rect) = draw_icon(canvas, slot, icon, resolve_icon) {
        y = rect.bottom + PADDING;
    }

    Label::new(title.to_string())
        .with_style(styles::TITLE_3_EMPHASIZED)
        .with_color(theme.text_primary)
        .with_width(inner.width())
        .with_align(crate::components::label::TextAlign::Center)
        // `centered_on`, not `.at(y + constant)`: a constant nudge only lines
        // up at one font size, and ascent and descent are not symmetric about
        // the baseline, so a proportional one is wrong too. Each block below
        // declares its band and is centred in it.
        .centered_on(inner.left, y + TITLE_BAND / 2.0)
        .render(canvas);
    y += TITLE_BAND;

    if !subtitle.is_empty() {
        Label::new(subtitle.to_string())
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_secondary)
            .with_width(inner.width())
            .with_align(crate::components::label::TextAlign::Center)
            .centered_on(inner.left, y + SUBTITLE_BAND / 2.0)
            .render(canvas);
        y += SUBTITLE_BAND;
    }

    y += PADDING;
    // Facts as a two-column table, keys right-aligned against the centre so
    // the values line up as one column.
    let split = inner.center_x();
    for fact in facts {
        Label::new(fact.key.clone())
            .with_style(styles::FOOTNOTE)
            .with_color(theme.text_secondary)
            .with_width(120.0)
            .with_align(crate::components::label::TextAlign::Right)
            .centered_on(split - 132.0, y + FACT_BAND / 2.0)
            .render(canvas);
        Label::new(fact.value.clone())
            .with_style(styles::FOOTNOTE_EMPHASIZED)
            .with_color(theme.text_primary)
            // The key and the value are different styles in the same row, which
            // is exactly the case a shared constant cannot get right for both.
            .centered_on(split + 12.0, y + FACT_BAND / 2.0)
            .render(canvas);
        y += FACT_BAND;
    }
}

/// Why there is no preview — under the file's icon, when the icon theme has
/// one. A reason on its own is an apology; the icon above it is as much of the
/// file as can honestly be shown, and is what the browser's own listing was
/// already showing for it.
fn draw_unavailable(
    canvas: &Canvas,
    geometry: &PreviewLayout,
    reason: &str,
    icon: &[String],
    theme: &Theme,
    resolve_icon: &dyn Fn(&str, i32) -> Option<Image>,
) {
    let inner = geometry.content;
    // The icon and the line under it are centred as one block, so the pair
    // sits where the lone line used to rather than hanging off the top.
    let side = icon_side(inner);
    let block = side + REASON_BAND;
    let top = (inner.center_y() - block / 2.0).max(inner.top);
    let drawn = draw_icon(
        canvas,
        Rect::from_xywh(inner.center_x() - side / 2.0, top, side, side),
        icon,
        resolve_icon,
    );
    let baseline = match drawn {
        Some(rect) => rect.bottom + REASON_BAND / 2.0,
        None => inner.center_y(),
    };

    Label::new(reason.to_string())
        .with_style(styles::SUBHEADLINE)
        .with_color(theme.text_secondary)
        .with_width(inner.width())
        .with_align(crate::components::label::TextAlign::Center)
        .centered_on(inner.left, baseline)
        .render(canvas);
}

/// How large the icon is drawn: the hero slot, or as much of the box as there
/// is when the box is smaller than that. Never larger than the slot — an icon
/// blown up to fill a window looks broken, and the themes stop at 512 anyway.
fn icon_side(box_rect: Rect) -> f32 {
    box_rect.width().min(box_rect.height()).min(HERO)
}

/// Draw the first name in the chain the icon theme actually has, centred in
/// `slot`, and report where it landed.
///
/// The chain is tried here rather than by the caller because the callback
/// resolves one name at a time — that is what keeps this module free of the
/// icon cache — and every host would otherwise repeat the same loop.
fn draw_icon(
    canvas: &Canvas,
    slot: Rect,
    icon: &[String],
    resolve_icon: &dyn Fn(&str, i32) -> Option<Image>,
) -> Option<Rect> {
    let side = icon_side(slot);
    if side < MIN_ICON {
        return None;
    }
    let image = icon
        .iter()
        .find_map(|name| resolve_icon(name, side as i32))?;
    let rect = Rect::from_xywh(
        slot.center_x() - side / 2.0,
        slot.center_y() - side / 2.0,
        side,
        side,
    );
    draw_scaled(canvas, &image, rect);
    Some(rect)
}

/// One image into one rect, resampled the way every picture here is.
fn draw_scaled(canvas: &Canvas, image: &Image, rect: Rect) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    canvas.draw_image_rect_with_sampling_options(
        image,
        None,
        rect,
        skia_safe::sampling_options::SamplingOptions::from(
            skia_safe::sampling_options::CubicResampler::mitchell(),
        ),
        &paint,
    );
}

/// A monospaced style for code. Derived from the body style so it tracks the
/// theme's sizing rather than hardcoding a second scale.
fn mono() -> TextStyle {
    let mut style = styles::FOOTNOTE;
    style.family = "monospace";
    style
}

/// The material a preview sits on. Exposed so the compositor and an
/// application can paint the same ground.
///
/// A shade darker than the card material, so a white page or photograph
/// still has an edge against it.
pub fn background(theme: &Theme) -> Color {
    let card = theme.card_material();
    let shade = |c: u8| (f32::from(c) * 0.92).round() as u8;
    Color::from_argb(card.a(), shade(card.r()), shade(card.g()), shade(card.b()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixels(width: u32, height: u32) -> Pixels {
        Pixels {
            width,
            height,
            intrinsic_width: width,
            intrinsic_height: height,
            data: vec![0; (width * height * 4) as usize],
            frame_delays: Vec::new(),
            words: Vec::new(),
        }
    }

    fn document(pages: usize) -> Preview {
        Preview::Pages {
            pages: (0..pages).map(|_| Page::blank(612.0, 792.0)).collect(),
            words: Vec::new(),
        }
    }

    /// The strip is as wide as its widest page and as long as all of them,
    /// with a gap between each pair — and the pages sit in it in order.
    #[test]
    fn pages_stack_down_the_strip_in_order() {
        let pages = vec![
            Page::blank(612.0, 792.0),
            Page::blank(792.0, 612.0),
            Page::blank(612.0, 792.0),
        ];
        let (width, height) = strip_size(&pages);
        assert_eq!(width, 792.0, "the landscape page sets the width");
        assert_eq!(height, 792.0 + 612.0 + 792.0 + 2.0 * PAGE_GAP);

        let first = page_in_strip(&pages, 0);
        let second = page_in_strip(&pages, 1);
        assert_eq!(first.top, 0.0);
        assert_eq!(second.top, 792.0 + PAGE_GAP);
        assert_eq!(second.left, 0.0, "the widest page is flush across");
        assert_eq!(first.center_x(), second.center_x(), "pages are centred");
    }

    /// A document rests showing its first page whole, with the rest of the
    /// strip below the fold — and a single-page document is exactly that with
    /// nothing below it.
    #[test]
    fn a_document_rests_on_a_whole_page() {
        let bounds = Rect::from_xywh(0.0, 0.0, 600.0, 400.0);
        let many = layout(bounds, &document(10), 0, Zoom::TOP);
        assert_eq!(
            many.page_rects.len(),
            10,
            "every page has a place, rasterised or not"
        );
        // The first page is at the top, and all of it is in the box.
        let first = many.page_rects[0];
        assert!((first.top - many.inner.top).abs() < 0.5);
        assert!(first.height() <= many.inner.height() + 0.5);
        assert!(first.width() <= many.inner.width() + 0.5);
        assert!(
            (first.height() - many.inner.height()).abs() < 0.5,
            "and it fills the box it fits in"
        );
        assert!(
            many.content.height() > many.inner.height() * 9.0,
            "with nine more pages under it"
        );

        let one = layout(bounds, &document(1), 0, Zoom::TOP);
        assert!(one.content.height() <= one.inner.height() + 0.5);
        assert!(one.content.width() < one.inner.width());
    }

    /// A page recognised at its own pixel size lands where that page is in
    /// the strip, so words from a recogniser and words from a text layer are
    /// in the same coordinates.
    #[test]
    fn recognised_words_move_onto_the_strip() {
        let pages = vec![Page::blank(612.0, 792.0), Page::blank(612.0, 792.0)];
        let word = Word {
            text: "Appendix".into(),
            left: 612,
            top: 792,
            width: 1224,
            height: 396,
            confidence: 90,
            block: 0,
            paragraph: 0,
            line: 0,
        };
        // A page rasterised at ten times its points, on the second page.
        let moved = words_in_strip(&pages, 1, &[word], 6120, 7920);
        let second = page_in_strip(&pages, 1);
        assert_eq!(moved[0].left, 61);
        assert_eq!(moved[0].top, second.top as u32 + 79);
        assert_eq!(moved[0].width, 122);
    }

    #[test]
    fn small_content_is_centred_rather_than_upscaled() {
        let box_rect = Rect::from_xywh(0.0, 0.0, 400.0, 400.0);
        let fitted = fit(box_rect, 16.0, 16.0);
        assert_eq!(fitted.width(), 16.0);
        assert_eq!(fitted.center_x(), 200.0);
    }

    #[test]
    fn large_content_fits_inside_and_keeps_its_aspect() {
        let fitted = fit(Rect::from_xywh(0.0, 0.0, 100.0, 100.0), 400.0, 200.0);
        assert_eq!(fitted.width(), 100.0);
        assert_eq!(fitted.height(), 50.0);
    }

    /// A canvas to draw the icon tests into. Nothing asserts on the pixels —
    /// what is being tested is which name was asked for and where it landed.
    fn scratch() -> skia_safe::Surface {
        skia_safe::surfaces::raster_n32_premul((400, 400)).expect("surface")
    }

    fn an_image() -> Image {
        pixels(8, 8).to_image().expect("image")
    }

    #[test]
    fn the_icon_chain_is_tried_most_specific_first() {
        let asked = std::cell::RefCell::new(Vec::new());
        let resolve = |name: &str, _size: i32| {
            asked.borrow_mut().push(name.to_string());
            // The theme has the generic icon but not the specific one, which
            // is the common case and the reason there is a chain at all.
            (name == "video-x-generic").then(an_image)
        };
        let chain = [
            "video-mp4".to_string(),
            "video-x-generic".to_string(),
            "unknown".to_string(),
        ];
        let mut surface = scratch();
        let slot = Rect::from_xywh(0.0, 0.0, 400.0, 400.0);
        let drawn = draw_icon(surface.canvas(), slot, &chain, &resolve);

        assert_eq!(*asked.borrow(), ["video-mp4", "video-x-generic"]);
        let drawn = drawn.expect("the generic icon was drawn");
        // Capped at the hero size and centred in the slot, not blown up to
        // fill 400 points.
        assert_eq!(drawn.width(), HERO);
        assert_eq!(drawn.center_x(), slot.center_x());
    }

    #[test]
    fn an_icon_the_theme_does_not_have_draws_nothing() {
        let mut surface = scratch();
        let slot = Rect::from_xywh(0.0, 0.0, 400.0, 400.0);
        assert!(draw_icon(surface.canvas(), slot, &["nope".to_string()], &|_, _| None).is_none());
        // And neither does an empty chain, which is what a payload carries
        // when nothing could work out what the file was.
        assert!(draw_icon(surface.canvas(), slot, &[], &|_, _| Some(an_image())).is_none());
    }

    #[test]
    fn an_icon_shrinks_to_a_small_box_and_gives_up_on_a_tiny_one() {
        let mut surface = scratch();
        let chain = ["x".to_string()];
        let small = Rect::from_xywh(0.0, 0.0, 40.0, 60.0);
        let drawn = draw_icon(surface.canvas(), small, &chain, &|_, _| Some(an_image()));
        assert_eq!(drawn.expect("drawn").width(), 40.0);

        let tiny = Rect::from_xywh(0.0, 0.0, 8.0, 8.0);
        assert!(draw_icon(surface.canvas(), tiny, &chain, &|_, _| Some(an_image())).is_none());
    }

    #[test]
    fn a_card_with_artwork_prefers_it_to_the_icon() {
        let asked = std::cell::RefCell::new(false);
        let resolve = |_: &str, _: i32| {
            *asked.borrow_mut() = true;
            Some(an_image())
        };
        let preview = Preview::Card {
            title: "Song".into(),
            subtitle: "Artist".into(),
            facts: Vec::new(),
            hero: Some(pixels(16, 16)),
            icon: vec!["audio-x-generic".into()],
        };
        let mut surface = scratch();
        draw(
            surface.canvas(),
            Rect::from_xywh(0.0, 0.0, 400.0, 400.0),
            &preview,
            &Theme::light(),
            0,
            Zoom::FIT,
            &resolve,
        );
        assert!(
            !*asked.borrow(),
            "cover art is the file itself; the icon is only for when there is none"
        );
    }

    #[test]
    fn a_buffer_that_contradicts_its_size_is_refused() {
        let mut bad = pixels(4, 4);
        bad.data.truncate(8);
        assert!(bad.to_image().is_none(), "must not wrap a short buffer");
    }

    #[test]
    fn row_hit_testing_matches_the_drawn_rows() {
        let preview = Preview::Rows {
            rows: vec![Row::default(); 10],
            truncated: false,
            summary: String::new(),
        };
        let bounds = Rect::from_xywh(0.0, 0.0, 300.0, PADDING * 2.0 + ROW_HEIGHT * 4.0);
        let geometry = layout(bounds, &preview, 0, Zoom::FIT);
        assert_eq!(geometry.row_rects.len(), 4);
        // A point inside the second row must report the second row.
        let second = geometry.row_rects[1];
        assert_eq!(
            geometry.row_at(second.left + 1.0, second.center_y()),
            Some(1)
        );
        assert_eq!(
            geometry.row_at(second.left + 1.0, bounds.bottom + 10.0),
            None
        );
    }

    /// A zip full of long entry names must stay inside its panel. Without a
    /// bound the name is drawn at its natural width and runs straight through
    /// the size column and out of the preview.
    #[test]
    fn a_long_row_name_is_cropped_to_the_room_it_has() {
        let font = styles::SUBHEADLINE.font();
        let name = "a-very-long-archive-entry-name-that-keeps-going.tar.gz";
        let room = 120.0;

        let cropped = crate::typography::ellipsize(&font, name, room);

        assert!(cropped.ends_with('\u{2026}'), "not cropped: {cropped:?}");
        assert!(
            font.measure_str(&cropped, None).0 <= room,
            "cropped to {:?}, still {} wide for {room}",
            cropped,
            font.measure_str(&cropped, None).0
        );
    }

    /// The crop leaves short names exactly as they are — an ellipsis on a name
    /// that fits is a lie about the file.
    #[test]
    fn a_name_that_fits_is_left_alone() {
        let font = styles::SUBHEADLINE.font();
        assert_eq!(crate::typography::ellipsize(&font, "a.txt", 500.0), "a.txt");
    }

    /// Every row a listing draws is inside the panel it was laid out against,
    /// which is what the clip in `draw_rows` is there to guarantee even when
    /// the arithmetic above it changes.
    #[test]
    fn a_listing_lays_every_row_inside_its_panel() {
        let preview = Preview::Rows {
            rows: vec![Row::default(); 500],
            truncated: true,
            summary: String::new(),
        };
        let bounds = Rect::from_xywh(0.0, 0.0, 260.0, 300.0);
        let geometry = layout(bounds, &preview, 0, Zoom::FIT);

        assert!(!geometry.row_rects.is_empty(), "nothing was laid out");
        for rect in &geometry.row_rects {
            assert!(
                bounds.contains(*rect),
                "{rect:?} escapes the panel {bounds:?}"
            );
        }
    }

    #[test]
    fn scrolling_a_listing_shows_fewer_rows_at_the_end() {
        let preview = Preview::Rows {
            rows: vec![Row::default(); 6],
            truncated: false,
            summary: String::new(),
        };
        let bounds = Rect::from_xywh(0.0, 0.0, 300.0, PADDING * 2.0 + ROW_HEIGHT * 4.0);
        // Four fit, but only two remain past row four.
        assert_eq!(layout(bounds, &preview, 4, Zoom::FIT).row_rects.len(), 2);
    }

    /// A box whose inner area is exactly the 400x200 picture below, so the
    /// fit rect is the picture's own size and the arithmetic in the zoom
    /// tests is easy to follow. Sized off the *image* padding, since that is
    /// the one a picture is laid out with.
    fn image_box() -> Rect {
        Rect::from_xywh(
            0.0,
            0.0,
            400.0 + IMAGE_PADDING * 2.0,
            200.0 + IMAGE_PADDING * 2.0,
        )
    }

    fn image() -> Preview {
        Preview::Pixels {
            pixels: pixels(400, 200),
            pages: 1,
            page: 1,
        }
    }

    #[test]
    fn zoom_is_held_between_fit_and_the_maximum() {
        let bounds = image_box();
        let too_far = clamp_zoom(
            bounds,
            &image(),
            Zoom {
                scale: 40.0,
                ..Zoom::FIT
            },
        );
        assert_eq!(too_far.scale, Zoom::MAX);

        // Anything at or under the snap threshold is fit, exactly.
        let nearly = clamp_zoom(
            bounds,
            &image(),
            Zoom {
                scale: 1.01,
                offset: (30.0, 0.0),
                ..Zoom::FIT
            },
        );
        assert_eq!(nearly, Zoom::FIT);
    }

    #[test]
    fn a_fitted_image_cannot_be_panned() {
        let clamped = clamp_zoom(
            image_box(),
            &image(),
            Zoom {
                scale: 1.0,
                offset: (120.0, -80.0),
                ..Zoom::FIT
            },
        );
        assert_eq!(clamped.offset, (0.0, 0.0));
    }

    /// The picture may be dragged until its edge reaches the edge of the box
    /// and no further, so it always covers the frame it is being looked at
    /// through.
    #[test]
    fn a_zoomed_image_cannot_be_dragged_off_its_box() {
        let bounds = image_box();
        let clamped = clamp_zoom(
            bounds,
            &image(),
            Zoom {
                scale: 2.0,
                offset: (10_000.0, 10_000.0),
                ..Zoom::FIT
            },
        );
        // Twice 400 wide in a 400-wide box leaves 200 of slack sideways, and
        // twice 200 tall in a 200-tall box leaves 100 up and down.
        assert_eq!(clamped.offset, (200.0, 100.0));

        let drawn = layout(bounds, &image(), 0, clamped).content;
        let inner = inner_of(bounds, &image());
        assert!(drawn.left <= inner.left, "{drawn:?}");
        assert!(drawn.bottom >= inner.bottom, "{drawn:?}");
    }

    /// The band is the one displacement the clamp leaves alone: it is what a
    /// host stretches the picture by while a gesture pulls past its stop, and
    /// it draws exactly that far past it.
    #[test]
    fn a_banded_zoom_draws_past_the_stop() {
        let bounds = image_box();
        let stopped = clamp_zoom(
            bounds,
            &image(),
            Zoom {
                scale: 2.0,
                offset: (10_000.0, 0.0),
                ..Zoom::FIT
            },
        );
        let banded = clamp_zoom(
            bounds,
            &image(),
            Zoom {
                band: (30.0, 0.0),
                ..stopped
            },
        );
        // The pan itself is still at its stop — only the stretch is new.
        assert_eq!(banded.offset, stopped.offset);

        let held = layout(bounds, &image(), 0, stopped).content;
        let stretched = layout(bounds, &image(), 0, banded).content;
        assert!(
            (stretched.left - held.left - 30.0).abs() < 0.01,
            "{stretched:?} {held:?}"
        );

        // A picture snapped back to fit has nothing left to be stretched past.
        let refitted = clamp_zoom(
            bounds,
            &image(),
            Zoom {
                scale: 1.0,
                band: (30.0, 0.0),
                ..Zoom::FIT
            },
        );
        assert!(refitted.is_fit(), "{refitted:?}");
    }

    #[test]
    fn a_picture_is_framed_and_text_is_not() {
        let white = Pixels {
            width: 40,
            height: 20,
            intrinsic_width: 400,
            intrinsic_height: 200,
            data: vec![255; 40 * 20 * 4],
            frame_delays: Vec::new(),
            words: Vec::new(),
        };
        let picture = Preview::Pixels {
            pixels: white,
            pages: 1,
            page: 1,
        };
        let bounds = Rect::from_wh(200.0, 200.0);
        let content = layout(bounds, &picture, 0, Zoom::FIT).content;
        let edge_at = |preview: &Preview| {
            let mut surface = skia_safe::surfaces::raster_n32_premul((200, 200)).unwrap();
            surface.canvas().clear(Color::WHITE);
            draw_picture_edges(surface.canvas(), bounds, preview, 0, Zoom::FIT);
            let pixmap = surface.canvas().peek_pixels().unwrap();
            pixmap
                .get_color((content.left as i32, content.center_y() as i32))
                .r()
        };
        assert!(edge_at(&picture) < 250, "the picture's edge is drawn");
        let text = Preview::Text {
            lines: vec!["one".into()],
            truncated: false,
            language: String::new(),
        };
        assert_eq!(edge_at(&text), 255, "text has no frame");
    }

    #[test]
    fn only_images_zoom() {
        let text = Preview::Text {
            lines: vec!["one".into()],
            truncated: false,
            language: String::new(),
        };
        let asked = Zoom {
            scale: 4.0,
            offset: (12.0, 12.0),
            ..Zoom::FIT
        };
        assert!(clamp_zoom(image_box(), &text, asked).is_fit());
        assert_eq!(
            layout(image_box(), &text, 0, asked).content,
            inner_of(image_box(), &text)
        );
    }

    /// The pixel under the fingers is the one that does not move.
    #[test]
    fn pinching_keeps_the_focal_point_still() {
        let bounds = image_box();
        let preview = image();
        let inner = inner_of(bounds, &preview);
        // Off-centre, and near enough the middle that the clamp does not
        // truncate the offset the focal point asks for.
        let focus = (inner.center_x() + 40.0, inner.center_y() + 10.0);

        let before = layout(bounds, &preview, 0, Zoom::FIT).content;
        let zoom = zoom_about(bounds, &preview, Zoom::FIT, 2.0, focus);
        let after = layout(bounds, &preview, 0, zoom).content;

        // Where the focal point sat in the picture, as a fraction of it.
        let fx = |rect: Rect| (focus.0 - rect.left) / rect.width();
        let fy = |rect: Rect| (focus.1 - rect.top) / rect.height();
        assert!(
            (fx(before) - fx(after)).abs() < 1e-3,
            "{before:?} {after:?}"
        );
        assert!(
            (fy(before) - fy(after)).abs() < 1e-3,
            "{before:?} {after:?}"
        );
    }

    /// Three frames, each a flat value, so a frame can be told from its
    /// neighbours by one byte.
    fn animation() -> Pixels {
        let frame = |value: u8| vec![value; 2 * 2 * 4];
        Pixels {
            width: 2,
            height: 2,
            intrinsic_width: 2,
            intrinsic_height: 2,
            data: [frame(1), frame(2), frame(3)].concat(),
            frame_delays: vec![0, 50, 5],
            words: Vec::new(),
        }
    }

    #[test]
    fn a_frame_is_read_out_of_the_strip_and_the_count_wraps() {
        let strip = animation();
        assert_eq!(strip.frames(), 3);
        assert!(strip.is_animated());
        // Each frame is its own picture, and asking past the end comes back
        // round to the start rather than failing.
        for (index, expected) in [(0, 1), (1, 2), (2, 3), (3, 1), (7, 2)] {
            let image = strip.frame_image(index).expect("frame");
            assert_eq!(image.dimensions(), skia_safe::ISize::new(2, 2));
            let start = (index % 3) * 16;
            assert_eq!(strip.data[start], expected, "frame {index}");
        }
        // A still picture is one frame and nothing to run.
        assert!(!pixels(4, 4).is_animated());
        assert_eq!(pixels(4, 4).frames(), 1);
    }

    #[test]
    fn an_animation_shrunk_to_fit_the_budget_still_fills_its_box() {
        // What the decoder produces for a long GIF: frames far smaller than
        // the file, because there are many of them.
        let mut strip = animation();
        strip.intrinsic_width = 900;
        strip.intrinsic_height = 900;
        let preview = Preview::Pixels {
            pixels: strip.clone(),
            pages: 1,
            page: 1,
        };
        let box_rect = Rect::from_xywh(0.0, 0.0, 400.0, 400.0);
        let content = layout(box_rect, &preview, 0, Zoom::FIT).content;
        let inner = layout(box_rect, &preview, 0, Zoom::FIT).inner;
        assert_eq!(content.width(), inner.width(), "{content:?}");

        // A still picture of the same decoded size is still drawn small: it
        // is small because the file is, and stretching it would invent
        // detail the decode never had.
        let mut still = strip;
        still.frame_delays.clear();
        still.data.truncate(2 * 2 * 4);
        let preview = Preview::Pixels {
            pixels: still,
            pages: 1,
            page: 1,
        };
        assert_eq!(
            layout(box_rect, &preview, 0, Zoom::FIT).content.width(),
            2.0
        );
    }

    #[test]
    fn a_delay_below_the_floor_means_the_default() {
        let strip = animation();
        // 0 ms and 5 ms are what an author writes when they mean "whatever
        // the default is"; 50 ms is a request and is honoured.
        assert_eq!(strip.delay(0).as_millis(), Pixels::DEFAULT_DELAY_MS as u128);
        assert_eq!(strip.delay(1).as_millis(), 50);
        assert_eq!(strip.delay(2).as_millis(), Pixels::DEFAULT_DELAY_MS as u128);
        // And the index wraps here too, so a host's counter never has to.
        assert_eq!(strip.delay(4).as_millis(), 50);
    }

    #[test]
    fn a_strip_that_contradicts_its_frame_count_is_refused() {
        let mut short = animation();
        short.data.truncate(16 * 2);
        assert!(
            short.frame_image(0).is_none(),
            "must not wrap a strip missing a frame"
        );
    }

    #[test]
    fn native_scale_reports_the_headroom_a_scaled_decode_left() {
        let scaled = Pixels {
            width: 500,
            height: 500,
            intrinsic_width: 2000,
            intrinsic_height: 2000,
            data: vec![0; 500 * 500 * 4],
            frame_delays: Vec::new(),
            words: Vec::new(),
        };
        assert_eq!(scaled.native_scale(), 4.0);
    }
}
