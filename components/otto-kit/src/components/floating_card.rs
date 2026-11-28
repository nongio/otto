//! The ground of a card floating over a window: a palette, a panel.
//!
//! Translucent material under the [lit edge](crate::components::control_edge),
//! frosted either by the compositor, when the card is a surface of its own,
//! or by the canvas itself, when it is drawn into the window it floats over.

// Rust guideline compliant 2026-02-21

use skia_safe::{
    canvas::SaveLayerRec, image_filters, BlurStyle, Canvas, MaskFilter, Paint, RRect, Rect,
};

use crate::components::control_edge;
use crate::frosting;
use crate::theme::Theme;

/// Blur sigma of the frost drawn in the canvas, in points.
const FROST_SIGMA: f32 = 24.0;
/// Blur sigma of the shadow drawn in the canvas, in points.
const SHADOW_SIGMA: f32 = 14.0;
/// How far the canvas-drawn shadow drops below the card, in points.
const SHADOW_DROP: f32 = 8.0;

/// Who frosts what is behind the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frost {
    /// The card is a surface of its own: the compositor blurs behind it and
    /// casts its shadow, so the card draws only its material and edge.
    Compositor,
    /// The card is drawn into the window it floats over, which the
    /// compositor's blur never sees: the canvas blurs what is under the card
    /// and casts its shadow itself.
    Canvas,
}

/// Draws the card's ground filling `card`, with corner `radius`.
///
/// Draw the card's content after it.
pub fn draw(canvas: &Canvas, card: Rect, radius: f32, frost: Frost, theme: &Theme) {
    let outer = RRect::new_rect_xy(card, radius, radius);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    match frost {
        Frost::Compositor => {
            paint.set_color(frosting::material(theme.card_material()));
            canvas.draw_rrect(outer, &paint);
        }
        Frost::Canvas => {
            paint.set_color(theme.shadow);
            paint.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, SHADOW_SIGMA, None));
            canvas.draw_rrect(
                RRect::new_rect_xy(card.with_offset((0.0, SHADOW_DROP)), radius, radius),
                &paint,
            );
            paint.set_mask_filter(None);

            canvas.save();
            canvas.clip_rrect(outer, None, true);
            if let Some(blur) = image_filters::blur(
                (FROST_SIGMA, FROST_SIGMA),
                None,
                None,
                image_filters::CropRect::from(card),
            ) {
                canvas.save_layer(&SaveLayerRec::default().bounds(&card).backdrop(&blur));
                canvas.restore();
            }
            paint.set_color(frosting::material(theme.material_popup));
            canvas.draw_rrect(outer, &paint);
            canvas.restore();
        }
    }
    control_edge::draw(canvas, card, radius, Theme::HAIRLINE_WIDTH, 1.0, theme);
}
