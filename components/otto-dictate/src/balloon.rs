//! The balloon under the caret: the equaliser on the left and the words heard
//! so far on the right, settled words bright and the unsettled tail dimmed.
//! It grows with the text up to a few lines, then shows the latest ones.
//!
//! It is the dock label's balloon (`otto_kit::balloon`) in the label's
//! material, pointing up at the caret, light or dark with the desktop.

// Rust guideline compliant 2026-02-21

use otto_kit::balloon::{draw_balloon_rect, BalloonArrow};
use otto_kit::color_scheme::current_color_scheme;
use otto_kit::skia::font_style::{Slant, Weight, Width};
use otto_kit::skia::paint::Style;
use otto_kit::skia::textlayout::{
    FontCollection, Paragraph, ParagraphBuilder, ParagraphStyle, TextStyle,
};
use otto_kit::skia::{
    AlphaType, Color, ColorType, FontMgr, FontStyle, ImageInfo, Paint, RRect, Rect,
};
use otto_kit::text_rendering::TextRendering;
use otto_kit::theme::Theme;
use otto_kit::typography::styles;

/// Everything in logical pixels. The arrow is the dock label's.
const TAIL_H: f32 = 7.0;
const TAIL_W: f32 = 12.5;
const TAIL_TIP_RADIUS: f32 = 1.5;
/// Where the arrow's tip sits from the left edge: the popup's left edge is
/// the caret, and the arrow has to clear the corner's rounding.
const TAIL_TIP_X: f32 = RADIUS + TAIL_W / 2.0;
const RADIUS: f32 = 8.0;
const PAD_X: f32 = 10.0;
const PAD_Y: f32 = 6.0;
const BARS_W: f32 = 26.0;
const BARS_H: f32 = 14.0;
const GAP: f32 = 8.0;
const LINE_H: f32 = 18.0;
const MAX_TEXT_W: f32 = 340.0;
const MAX_LINES: f32 = 3.0;

/// Draws the balloon.
pub struct Balloon {
    fonts: FontCollection,
}

/// A balloon laid out for some text, ready to draw.
pub struct Layout {
    paragraph: Paragraph,
    /// Size in logical pixels, tail included.
    pub width: f32,
    pub height: f32,
}

impl Default for Balloon {
    fn default() -> Self {
        let mut fonts = FontCollection::new();
        fonts.set_default_font_manager(FontMgr::new(), None);
        Self { fonts }
    }
}

impl Balloon {
    /// Lay out `settled` and `tentative` text; with neither, a hint.
    pub fn layout(&self, settled: &str, tentative: &str) -> Layout {
        let mut builder = ParagraphBuilder::new(&ParagraphStyle::new(), &self.fonts);
        // Otto's body text, wrapped by Skia's paragraph layout.
        let body = styles::BODY;
        let theme = Theme::for_scheme(current_color_scheme());
        let style = |color: Color| {
            let mut style = TextStyle::new();
            style.set_font_size(body.size);
            style.set_font_families(&[body.family, "sans-serif"]);
            TextRendering::for_family(body.family).apply_to_text_style(&mut style);
            style.set_font_style(FontStyle::new(
                Weight::from(body.weight),
                Width::NORMAL,
                Slant::Upright,
            ));
            style.set_color(color);
            style.set_height(LINE_H / body.size);
            style.set_height_override(true);
            style
        };
        if settled.is_empty() && tentative.is_empty() {
            builder.push_style(&style(theme.text_tertiary));
            builder.add_text("Listening…");
        } else {
            builder.push_style(&style(theme.text_primary));
            builder.add_text(settled);
            builder.push_style(&style(theme.text_secondary));
            builder.add_text(tentative);
        }
        let mut paragraph = builder.build();
        paragraph.layout(MAX_TEXT_W);
        let text_w = paragraph.longest_line().ceil();
        let text_h = paragraph.height().min(LINE_H * MAX_LINES);
        let width = PAD_X + BARS_W + GAP + text_w + PAD_X;
        let height = TAIL_H + PAD_Y + text_h.max(LINE_H) + PAD_Y;
        Layout {
            paragraph,
            width: width.ceil(),
            height: height.ceil(),
        }
    }

    /// Draw `layout` with bars at `levels` into `pixels`, an ARGB8888 buffer
    /// of `width` × `height` pixels at `scale` pixels per logical pixel.
    pub fn draw(
        &self,
        layout: &Layout,
        levels: &[f32],
        pixels: &mut [u8],
        width: i32,
        height: i32,
        scale: f32,
    ) {
        // ARGB8888 on little endian is B, G, R, A in memory.
        let info = ImageInfo::new(
            (width, height),
            ColorType::BGRA8888,
            AlphaType::Premul,
            None,
        );
        let Some(mut surface) = otto_kit::skia::surfaces::wrap_pixels(&info, pixels, None, None)
        else {
            tracing::warn!("cannot draw into the popup buffer");
            return;
        };
        let canvas = surface.canvas();
        canvas.clear(Color::TRANSPARENT);
        canvas.scale((scale, scale));

        let theme = Theme::for_scheme(current_color_scheme());
        // Inset half a pixel so the hairline lands inside the buffer.
        let shape = draw_balloon_rect(
            0.5,
            0.5,
            layout.width - 1.0,
            layout.height - 1.0,
            RADIUS,
            TAIL_W,
            TAIL_H,
            TAIL_TIP_X / layout.width,
            TAIL_TIP_RADIUS,
            BalloonArrow::Top,
        );
        let mut fill = Paint::default();
        fill.set_anti_alias(true);
        fill.set_color(theme.material_tooltip);
        canvas.draw_path(&shape, &fill);
        let mut edge = Paint::default();
        edge.set_anti_alias(true);
        edge.set_style(Style::Stroke);
        edge.set_stroke_width(Theme::HAIRLINE_WIDTH);
        edge.set_color(theme.hairline());
        canvas.draw_path(&shape, &edge);

        // Bars, vertically centred on the first line.
        let first_line_mid = TAIL_H + PAD_Y + LINE_H / 2.0;
        let count = levels.len().max(1) as f32;
        let bar_w = 3.0;
        let step = (BARS_W - bar_w) / (count - 1.0).max(1.0);
        let mut bar = Paint::default();
        bar.set_anti_alias(true);
        bar.set_color(theme.text_primary);
        for (i, level) in levels.iter().enumerate() {
            let h = (BARS_H * level).max(bar_w);
            let x = PAD_X + i as f32 * step;
            let rect = Rect::from_xywh(x, first_line_mid - h / 2.0, bar_w, h);
            canvas.draw_rrect(RRect::new_rect_xy(rect, bar_w / 2.0, bar_w / 2.0), &bar);
        }

        // The text, scrolled so the latest lines show when it outgrows the
        // balloon.
        let text_x = PAD_X + BARS_W + GAP;
        let text_top = TAIL_H + PAD_Y;
        let visible = LINE_H * MAX_LINES;
        let scroll = (layout.paragraph.height() - visible).max(0.0);
        canvas.save();
        canvas.clip_rect(
            Rect::from_xywh(text_x, text_top, MAX_TEXT_W, visible),
            None,
            true,
        );
        layout.paragraph.paint(canvas, (text_x, text_top - scroll));
        canvas.restore();
    }
}
