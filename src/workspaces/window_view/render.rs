use layers::{prelude::*, types::Size};
use otto_kit::components::titlebar::{DecorationVariant, WindowControl, WindowDecoration};

use crate::config::{Config, WindowShadowConfig};

use super::model::{WindowDecorationModel, WindowViewBaseModel};

/// Map the model's control index back to otto-kit's enum. See
/// [`WindowDecorationModel::pressed`] for why it is stored as an index.
pub fn control_from_index(index: u8) -> Option<WindowControl> {
    match index {
        0 => Some(WindowControl::Close),
        1 => Some(WindowControl::Minimize),
        2 => Some(WindowControl::Zoom),
        _ => None,
    }
}

/// Build the otto-kit decoration for a model. Used both to draw the titlebar
/// and to hit-test it, so the click targets can't drift from the pixels.
pub fn decoration_for(state: &WindowDecorationModel) -> WindowDecoration {
    WindowDecoration {
        title: state.title.clone(),
        width: state.width,
        titlebar_height: state.height,
        // A tile's bar is the same component, one text line high and with the
        // close control alone. The height rides in the model — the client is
        // configured against it — so the variant only has to say which
        // controls and which corners.
        variant: if state.minimal {
            DecorationVariant::Minimal
        } else {
            DecorationVariant::Floating
        },
        corner_radius: state.corner_radius,
        active: state.active,
        dark: state.dark,
        controls_hovered: state.controls_hovered,
        pressed: state.pressed.and_then(control_from_index),
        sharing: state.sharing,
        // A window that cannot be resized cannot be zoomed: the dot stays
        // gray and shows no glyph, the way macOS marks a fixed-size panel.
        disabled: if state.fixed_size {
            vec![otto_kit::components::titlebar::WindowControl::Zoom]
        } else {
            Vec::new()
        },
        // The layer carries `BackgroundBlur` while the window is focused, so
        // the compositor already blurs what is behind it — blurring again in
        // the paint would double up. An unfocused window has no blur, so its
        // bar is filled in rather than left translucent over the desktop.
        backdrop_blur: 0.0,
        blurred: state.active && crate::theme::frosting(),
        // The tint rides on the decoration layer instead of this paint, next
        // to the blur it tints — see `WindowView::set_decoration_material`.
        tint_on_layer: true,
        ..Default::default()
    }
}

/// The server-side titlebar. Drawn by otto-kit's `WindowDecoration`, the same
/// component otto-kit clients draw their own titlebars with.
#[profiling::function]
pub fn view_window_decoration(
    state: &WindowDecorationModel,
    _view: &View<WindowDecorationModel>,
) -> LayerTree {
    let scale = state.scale.max(1.0);
    // The bar sits at the window layer's origin, so its own origin is already
    // on the grid and only the far edge needs snapping. Unsnapped, a 28pt bar
    // at scale 1.125 is 31.5px and its bottom hairline smears over three rows.
    // `update_window_view` rounds the content layer's y offset the same way,
    // so the client still starts exactly where the bar ends.
    let width_px = crate::workspaces::utils::snap_extent_px(0.0, state.width * scale);
    let height_px = crate::workspaces::utils::snap_extent_px(0.0, state.height * scale);
    let deco = decoration_for(state);

    let draw = move |canvas: &layers::skia::Canvas, _w: f32, _h: f32| {
        // The decoration is described in logical points; the layer is sized in
        // physical pixels, so the whole paint scales up by the output scale.
        canvas.save();
        canvas.scale((scale, scale));
        deco.draw(canvas);
        canvas.restore();
        layers::skia::Rect::from_wh(width_px, height_px)
    };

    LayerTreeBuilder::default()
        .key("window_decoration")
        .layout_style(taffy::Style {
            position: taffy::Position::Absolute,
            ..Default::default()
        })
        .position((Point { x: 0.0, y: 0.0 }, None))
        .size((
            Size {
                width: taffy::Dimension::Length(width_px),
                height: taffy::Dimension::Length(height_px),
            },
            None,
        ))
        // The blend mode and the tint are not set here: they follow the
        // focus on the layer itself, and a rebuild of this tree would put them
        // back to whatever this said. See
        // `WindowView::set_decoration_material`, which owns both.
        .content(Some(draw))
        .pointer_events(false)
        .build()
        .unwrap()
}

/// How far the shadow band reaches outside the window box on every side, in
/// physical pixels.
///
/// A Gaussian blur has faded to nothing three sigmas out, so the band has to
/// hold the furthest of the two passes: the drop pass reaches its offset plus
/// three of its sigmas below the window. A band too narrow cuts the shadow off
/// with a hard edge; a wider one only costs damage and backdrop area.
pub(crate) fn shadow_safe_area(shadow: &WindowShadowConfig, draw_scale: f32) -> f32 {
    let drop = shadow.offset_y.abs() + 3.0 * shadow.blur.max(0.0);
    let ambient = 3.0 * shadow.ambient_blur.max(0.0);
    // The 3px contact line sits inside either pass; the 2pt pad keeps the
    // last faint row of the blur off the band's edge.
    (drop.max(ambient) + 2.0) * draw_scale
}

/// How far inside the window box the shadow is sure to be empty, in physical
/// pixels: it is cut out along the window's rounded frame, so past the corners
/// there is nothing left to draw.
pub(crate) fn shadow_hollow_inset(draw_scale: f32) -> f32 {
    let corner = otto_kit::components::titlebar::WindowDecoration::FLOATING_CORNER_RADIUS;
    corner * draw_scale + 1.0
}

/// Paint the shadow band a window sits in, into a canvas `safe_area` larger
/// than the window on every side.
///
/// Split out of the view so a test can look at the pixels: the passes below
/// are the only thing that decides whether a corner is reached. Every
/// distance is in points and multiplied by `draw_scale`, so the shadow looks
/// the same at any output scale.
pub(crate) fn paint_window_shadow(
    canvas: &layers::skia::Canvas,
    w: f32,
    h: f32,
    safe_area: f32,
    is_active: bool,
    shadow: &WindowShadowConfig,
    draw_scale: f32,
) {
    // The radius every floating window's frame is drawn with, so the shadow
    // and the outline follow the window's corner instead of cutting across.
    let window_corner_radius = otto_kit::corners::radius(
        otto_kit::components::titlebar::WindowDecoration::FLOATING_CORNER_RADIUS,
    ) * draw_scale;
    let rect = layers::skia::Rect::from_xywh(
        safe_area,
        safe_area,
        w - safe_area * 2.0,
        h - safe_area * 2.0,
    );

    let rrect = layers::skia::RRect::new_rect_xy(rect, window_corner_radius, window_corner_radius);
    canvas.clip_rrect(rrect, layers::skia::ClipOp::Difference, false);

    // Contact line: a tight, faint edge right at the window border.
    let inner_opacity = if is_active { 0.25 } else { 0.08 };
    let mut shadow_paint = layers::skia::Paint::new(
        layers::skia::Color4f::new(0.0, 0.0, 0.0, inner_opacity),
        None,
    );
    shadow_paint.set_mask_filter(layers::skia::MaskFilter::blur(
        layers::skia::BlurStyle::Normal,
        1.5 * draw_scale,
        false,
    ));
    canvas.draw_rrect(rrect, &shadow_paint);

    // Ambient shadow - no offset, so the top edge and the two top corners
    // get a falloff of their own. The drop pass below is pushed down to
    // read as a light from above, which leaves everything above the window
    // with nothing but the contact line: the corners came out bare against
    // a bright wallpaper.
    let ambient_opacity = if is_active {
        shadow.ambient_opacity
    } else {
        shadow.inactive_ambient_opacity
    };
    if let Some(blur) = layers::skia::MaskFilter::blur(
        layers::skia::BlurStyle::Normal,
        shadow.ambient_blur * draw_scale,
        false,
    ) {
        shadow_paint.set_mask_filter(blur);
        shadow_paint.set_color4f(
            layers::skia::Color4f::new(0.0, 0.0, 0.0, ambient_opacity.clamp(0.0, 1.0)),
            None,
        );
        canvas.draw_rrect(rrect, &shadow_paint);
    }

    // Drop shadow, pushed down to read as a light from above.
    let rect = layers::skia::Rect::from_xywh(
        safe_area,
        safe_area + shadow.offset_y * draw_scale,
        w - safe_area * 2.0,
        h - safe_area * 2.0,
    );
    let rrect = layers::skia::RRect::new_rect_xy(rect, window_corner_radius, window_corner_radius);
    let outer_opacity = if is_active {
        shadow.opacity
    } else {
        shadow.inactive_opacity
    };
    if let Some(blur) = layers::skia::MaskFilter::blur(
        layers::skia::BlurStyle::Normal,
        shadow.blur * draw_scale,
        false,
    ) {
        shadow_paint.set_mask_filter(blur);
        shadow_paint.set_color4f(
            layers::skia::Color4f::new(0.1, 0.1, 0.1, outer_opacity.clamp(0.0, 1.0)),
            None,
        );
        canvas.draw_rrect(rrect, &shadow_paint);
    }

    // Outline: a crisp hairline just outside the window box, which keeps the
    // edge readable where the shadow cannot show (a dark wallpaper, another
    // dark window). One point wide, never thinner than a pixel.
    if shadow.outline {
        let opacity = if is_active {
            shadow.outline_opacity
        } else {
            shadow.inactive_outline_opacity
        };
        let width = draw_scale.max(1.0);
        let outset = width / 2.0;
        let rect = layers::skia::Rect::from_xywh(
            safe_area - outset,
            safe_area - outset,
            w - safe_area * 2.0 + width,
            h - safe_area * 2.0 + width,
        );
        let radius = window_corner_radius + outset;
        let rrect = layers::skia::RRect::new_rect_xy(rect, radius, radius);
        let mut outline_paint = layers::skia::Paint::new(
            layers::skia::Color4f::new(0.0, 0.0, 0.0, opacity.clamp(0.0, 1.0)),
            None,
        );
        outline_paint.set_anti_alias(true);
        outline_paint.set_style(layers::skia::PaintStyle::Stroke);
        outline_paint.set_stroke_width(width);
        canvas.draw_rrect(rrect, &outline_paint);
    }
}

/// How much of the configured outline opacity the light scheme draws.
const LIGHT_OUTLINE_FACTOR: f32 = 0.75;

#[profiling::function]
pub fn view_window_shadow(
    state: &WindowViewBaseModel,
    _view: &View<WindowViewBaseModel>,
) -> LayerTree {
    let w = state.w;
    let h = state.h;
    let is_active = state.active;
    let (draw_scale, mut shadow, light) = Config::with(|config| {
        (
            config.screen_scale as f32,
            config.window_shadow.clone(),
            matches!(config.theme_scheme, crate::theme::ThemeScheme::Light),
        )
    });
    // A dark line reads stronger against light windows, so the light scheme
    // draws the outline a little fainter than configured.
    if light {
        shadow.outline_opacity *= LIGHT_OUTLINE_FACTOR;
        shadow.inactive_outline_opacity *= LIGHT_OUTLINE_FACTOR;
    }
    let safe_area = shadow_safe_area(&shadow, draw_scale);
    let draw_shadow = move |canvas: &layers::skia::Canvas, w: f32, h: f32| {
        paint_window_shadow(canvas, w, h, safe_area, is_active, &shadow, draw_scale);
        layers::skia::Rect::from_xywh(0.0, 0.0, w, h)
    };
    LayerTreeBuilder::default()
        .key("window_shadow")
        .size((
            Size {
                width: taffy::Dimension::Length(w),
                height: taffy::Dimension::Length(h),
            },
            None,
        ))
        .pointer_events(false)
        .image_cache(true)
        .children(vec![LayerTreeBuilder::default()
            .key("window_shadow_inner")
            .layout_style(taffy::Style {
                position: taffy::Position::Absolute,
                ..Default::default()
            })
            .position((
                Point {
                    x: -safe_area,
                    y: -safe_area,
                },
                None,
            ))
            .size((
                Size {
                    width: taffy::Dimension::Length(w + safe_area * 2.0),
                    height: taffy::Dimension::Length(h + safe_area * 2.0),
                },
                None,
            ))
            .content(Some(draw_shadow))
            .pointer_events(false)
            .build()
            .unwrap()])
        .build()
        .unwrap()
}
