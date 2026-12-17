use layers::prelude::*;

use crate::{config::Config, theme::theme_colors, utils::FONT_CACHE};

use super::model::AppSwitcherModel;

/// Share of a mirrored icon's box that its visible artwork fills.
///
/// Theme icons carry a transparent margin; spacing and radii follow the
/// artwork, not the box, or the corners would not line up with it.
const ICON_ART_FILL: f32 = 0.87;
/// Corner radius of a typical rounded-square icon, as a share of its artwork.
const ICON_ART_CORNER: f32 = 0.23;
/// The one inset of the panel, as a share of the icon artwork: between the
/// highlight and the artwork, and between the panel edge and the highlight.
const INSET_RATIO: f32 = 0.11;
/// Largest icon artwork, in points; the row shrinks below this to fit.
const MAX_ART_POINTS: f32 = 135.0;
/// Label font size as a share of the icon artwork.
const LABEL_FONT_RATIO: f32 = 0.15;

/// Geometry of the switcher panel, in physical pixels.
///
/// Corners are concentric: the highlight's radius is the artwork's plus the
/// inset, and the panel's is the highlight's plus the inset, so all three
/// top corners share a centre. The app name sits in a band under the row.
#[derive(Debug, Clone, Copy)]
pub struct SwitcherLayout {
    /// Panel width.
    pub width_px: f32,
    /// Panel height, label band included.
    pub height_px: f32,
    /// Side of the square slot the highlight fills around each icon.
    pub slot_px: f32,
    /// Side of the mirrored icon's box, margin included.
    pub icon_box_px: f32,
    /// Inset from the panel edge to the row, on the sides and the top.
    pub padding_px: f32,
    /// Space between two slots.
    pub gap_px: f32,
    /// Corner radius of the selection highlight.
    pub slot_radius_px: f32,
    /// Corner radius of the panel.
    pub panel_radius_px: f32,
    /// Font size of the app name.
    pub font_size_px: f32,
    /// Baseline of the app name, from the panel top.
    pub label_baseline_px: f32,
    /// Closest the app name may come to either side of the panel.
    pub label_margin_px: f32,
    /// Width of the panel's lit edge.
    pub hairline_px: f32,
}

/// Strength of the panel's lit edge, against the kit's full one.
const EDGE_OPACITY: f32 = 0.4;

/// Computes the panel geometry for the apps in `state`.
pub fn layout_metrics(state: &AppSwitcherModel) -> SwitcherLayout {
    // Scale of the output the panel is on; falls back to the configured
    // screen scale until the panel has been placed.
    let output_scale = if state.scale > 0.0 {
        state.scale
    } else {
        Config::with(|config| config.screen_scale) as f32
    };
    let draw_scale = output_scale * 0.8;
    let available_width_px = (state.width as f32 - 20.0 * draw_scale).max(0.0);
    let apps_len = state.apps.len().max(1) as f32;

    // Panel width in units of artwork: each slot is the artwork plus an inset
    // on both sides, gaps are half an inset, padding is one inset per side.
    let width_per_art = apps_len * (1.0 + 2.0 * INSET_RATIO)
        + (apps_len - 1.0) * INSET_RATIO / 2.0
        + 2.0 * INSET_RATIO;
    // With no apps there is nothing to switch to: the panel collapses to
    // nothing rather than showing an empty slot.
    let art_px = if state.apps.is_empty() {
        0.0
    } else {
        (available_width_px / width_per_art).min(MAX_ART_POINTS * draw_scale)
    };

    let inset_px = art_px * INSET_RATIO;
    let slot_px = art_px + 2.0 * inset_px;
    let gap_px = inset_px / 2.0;
    let slot_radius_px = art_px * ICON_ART_CORNER + inset_px;
    let panel_radius_px = slot_radius_px + inset_px;

    // The band under the row holds the name with three quarters of an inset
    // above and below it.
    let font_size_px = art_px * LABEL_FONT_RATIO;
    let label_height_px = font_size_px * 1.3;
    let label_space_px = inset_px * 0.75;
    let band_top_px = inset_px + slot_px;
    let label_top_px = band_top_px + label_space_px;
    let height_px = label_top_px + label_height_px + label_space_px;

    // The band is shorter than the panel corner, so the corner's arc reaches
    // the name's line: keep the name clear of the arc at the name's bottom,
    // and never closer than two insets to the panel's sides.
    let arc_dy_px = (panel_radius_px - label_space_px).max(0.0);
    let arc_clearance_px = panel_radius_px
        - (panel_radius_px.powi(2) - arc_dy_px.powi(2))
            .max(0.0)
            .sqrt();
    let label_margin_px = (arc_clearance_px + inset_px / 2.0).max(2.0 * inset_px);

    SwitcherLayout {
        width_px: art_px * width_per_art,
        height_px,
        slot_px,
        icon_box_px: art_px / ICON_ART_FILL,
        padding_px: inset_px,
        gap_px,
        slot_radius_px,
        panel_radius_px,
        font_size_px,
        label_baseline_px: label_top_px + font_size_px,
        label_margin_px,
        hairline_px: otto_kit::theme::Theme::HAIRLINE_WIDTH * draw_scale,
    }
}

/// Returns a draw function that renders the selection highlight + app name overlay
/// onto the container layer.  Icon rendering is done by mirror layers (not here).
pub fn draw_appswitcher_overlay(state: &AppSwitcherModel) -> ContentDrawFunction {
    let layout = layout_metrics(state);
    let has_apps = !state.apps.is_empty();
    let current_app = state.current_app as f32;
    let font_size = layout.font_size_px;
    let app_name = if has_apps && state.current_app < state.apps.len() {
        state.apps[state.current_app]
            .desktop_name()
            .clone()
            .unwrap_or_default()
    } else {
        String::new()
    };

    let draw = move |canvas: &layers::skia::Canvas, w: f32, h: f32| -> layers::skia::Rect {
        let slot_width = layout.slot_px;
        let selection_x = layout.padding_px + current_app * (slot_width + layout.gap_px);
        let selection_y = layout.padding_px;

        if has_apps {
            // Selection highlight box
            let selection_bg = theme_colors().fill_primary.c4f();
            let mut paint = layers::skia::Paint::new(selection_bg, None);
            paint.set_anti_alias(true);
            let rrect = layers::skia::RRect::new_rect_xy(
                layers::skia::Rect::from_xywh(selection_x, selection_y, slot_width, slot_width),
                otto_kit::corners::radius(layout.slot_radius_px),
                otto_kit::corners::radius(layout.slot_radius_px),
            );
            canvas.draw_rrect(rrect, &paint);

            // App name text
            let font_family = Config::with(|c| c.font_family.clone());
            let font_style = layers::skia::FontStyle::new(
                layers::skia::font_style::Weight::MEDIUM,
                layers::skia::font_style::Width::CONDENSED,
                layers::skia::font_style::Slant::Upright,
            );
            let font = FONT_CACHE
                .with(|fc| fc.make_font_with_fallback(font_family, font_style, font_size));
            let mut text_paint =
                layers::skia::Paint::new(theme_colors().text_secondary.c4f(), None);
            text_paint.set_anti_alias(true);
            let text_bounds = font.measure_str(&app_name, Some(&text_paint)).1;
            // Centred under the selection, but kept clear of the panel's
            // corners when a long name sits under an end slot.
            let margin = layout.label_margin_px;
            let text_x = (selection_x + (slot_width - text_bounds.width()) / 2.0)
                .min(w - margin - text_bounds.width())
                .max(margin);
            let text_y = layout.label_baseline_px;
            canvas.draw_str(&app_name, (text_x, text_y), &font, &text_paint);
        }

        // The lit edge menus and windows wear, softer: on a backdrop the
        // frost happens to match, it is what tells the panel apart.
        let rect = layers::skia::Rect::from_wh(w, h);
        otto_kit::components::control_edge::draw(
            canvas,
            rect,
            otto_kit::corners::radius(layout.panel_radius_px),
            layout.hairline_px,
            EDGE_OPACITY,
            &crate::theme::kit_theme(),
        );

        rect
    };
    draw.into()
}
