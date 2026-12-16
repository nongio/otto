use layers::{engine::Engine, prelude::*, skia, types::Size};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use crate::theme::theme_colors;

const PROGRESSBAR_STEPS: usize = 16;

// Embedded rather than loaded via resource_image: the OSD must render its
// icons regardless of the compositor's cwd (an installed binary usually
// isn't launched from the repo root) or the desktop's icon theme.
const BRIGHTNESS_SVG: &[u8] = include_bytes!("../../resources/brightness.svg");
const AUDIO_SVG: &[u8] = include_bytes!("../../resources/audio.svg");
const AUDIO_MUTE_SVG: &[u8] = include_bytes!("../../resources/audio-mute.svg");

fn osd_icon(svg_data: &[u8]) -> Option<skia::Image> {
    otto_kit::icons::svg_image_from_bytes(svg_data, skia::ISize::new(512, 512))
}

#[derive(Clone, Debug, PartialEq)]
pub enum OsdType {
    Brightness,
    Volume,
    // Future: Keyboard backlight, etc.
}

#[derive(Clone, Debug)]
pub struct OsdViewState {
    pub visible: bool,
    pub osd_type: OsdType,
    pub level: u8,        // 0-PROGRESSBAR_STEPS
    pub max_level: usize, // Number of squares/bars
    brightness_icon: Option<skia::Image>,
    audio_icon: Option<skia::Image>,
    audio_mute_icon: Option<skia::Image>,
}

impl Hash for OsdViewState {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.visible.hash(state);
        // Hash discriminant of enum
        std::mem::discriminant(&self.osd_type).hash(state);
        self.level.hash(state);
        self.max_level.hash(state);
        // Note: We don't hash the images as they're loaded once and don't change
    }
}

pub struct OsdView {
    pub view: View<OsdViewState>,
    pub wrap_layer: Layer,
    pub view_layer: Layer,
    brightness_icon: Option<skia::Image>,
    audio_icon: Option<skia::Image>,
    audio_mute_icon: Option<skia::Image>,
}

impl OsdView {
    pub fn new(layers_engine: Arc<Engine>) -> Self {
        // Create wrap layer with flex centering
        let wrap = layers_engine.new_layer();
        wrap.set_key("osd_container");
        wrap.set_size(Size::percent(1.0, 1.0), None);
        wrap.set_layout_style(taffy::style::Style {
            position: taffy::style::Position::Absolute,
            display: taffy::style::Display::Flex,
            justify_content: Some(taffy::JustifyContent::Center),
            align_items: Some(taffy::AlignItems::Center),
            justify_items: Some(taffy::JustifyItems::Center),
            ..Default::default()
        });
        wrap.set_pointer_events(false);

        // Create inner view layer
        let layer = layers_engine.new_layer();
        let _ = wrap.add_sublayer(&layer);
        layer.set_opacity(0.0_f32, None);
        layer.set_pointer_events(false);
        wrap.set_hidden(true);

        // Load icons at startup
        let brightness_icon = osd_icon(BRIGHTNESS_SVG);
        let audio_icon = osd_icon(AUDIO_SVG);
        let audio_mute_icon = osd_icon(AUDIO_MUTE_SVG);

        let state = OsdViewState {
            visible: false,
            osd_type: OsdType::Brightness,
            level: PROGRESSBAR_STEPS as u8,
            max_level: PROGRESSBAR_STEPS,
            brightness_icon: brightness_icon.clone(),
            audio_icon: audio_icon.clone(),
            audio_mute_icon: audio_mute_icon.clone(),
        };

        let view = View::new("osd_view".to_string(), state, Box::new(view_osd));

        view.mount_layer(layer.clone());

        Self {
            view,
            wrap_layer: wrap,
            view_layer: layer,
            brightness_icon,
            audio_icon,
            audio_mute_icon,
        }
    }

    /// Show brightness indicator
    pub fn show_brightness(&self, level: u8) {
        self.view.update_state(&OsdViewState {
            visible: true,
            osd_type: OsdType::Brightness,
            level: level.min(PROGRESSBAR_STEPS as u8),
            max_level: PROGRESSBAR_STEPS,
            brightness_icon: self.brightness_icon.clone(),
            audio_icon: self.audio_icon.clone(),
            audio_mute_icon: self.audio_mute_icon.clone(),
        });
        self.pulse();
    }

    /// Show volume indicator
    pub fn show_volume(&self, level: u8) {
        self.view.update_state(&OsdViewState {
            visible: true,
            osd_type: OsdType::Volume,
            level: level.min(PROGRESSBAR_STEPS as u8),
            max_level: PROGRESSBAR_STEPS,
            brightness_icon: self.brightness_icon.clone(),
            audio_icon: self.audio_icon.clone(),
            audio_mute_icon: self.audio_mute_icon.clone(),
        });
        self.pulse();
    }
    pub fn pulse(&self) {
        self.wrap_layer.set_hidden(false);
        let w = self.wrap_layer.clone();
        self.view_layer
            .set_opacity(
                1.0_f32,
                Some(Transition {
                    delay: 0.0,
                    timing: TimingFunction::ease_out_quad(0.2),
                }),
            )
            .on_finish(
                move |l: &Layer, _| {
                    let w = w.clone();

                    l.set_opacity(
                        0.0_f32,
                        Some(Transition {
                            delay: 0.5,
                            timing: TimingFunction::ease_out_quad(0.3),
                        }),
                    )
                    .on_finish(
                        move |_l: &Layer, _| {
                            w.set_hidden(true);
                        },
                        true,
                    );
                },
                true,
            );
    }
    /// Returns true if the OSD is currently visible (not hidden)
    pub fn is_visible(&self) -> bool {
        !self.wrap_layer.hidden()
    }

    /// Hide the OSD
    pub fn hide(&self) {
        let w = self.wrap_layer.clone();

        self.view_layer
            .set_opacity(
                0.0_f32,
                Some(Transition {
                    delay: 1.0,
                    timing: TimingFunction::ease_out_quad(0.4),
                }),
            )
            .on_finish(
                move |_l: &Layer, _| {
                    w.set_hidden(true);
                },
                true,
            );
    }
}

pub fn view_osd(state: &OsdViewState, _view: &View<OsdViewState>) -> LayerTree {
    let level = state.level;
    let max_level = state.max_level;

    // Select icon based on OSD type from state
    let icon_image = match (&state.osd_type, level) {
        (OsdType::Brightness, _) => state.brightness_icon.clone(),
        (OsdType::Volume, 0) => state.audio_mute_icon.clone(),
        (OsdType::Volume, _) => state.audio_icon.clone(),
    };

    // Combined draw function for icon and progress
    let draw_osd_content = move |canvas: &skia::Canvas, w: f32, h: f32| {
        let text_color = theme_colors().text_secondary.c4f();

        // Icon dimensions and position (centered at top)
        let icon_size = h * 0.55;
        let icon_y = h * 0.16;
        let icon_x = (w - icon_size) / 2.0;

        // Draw icon if available
        if let Some(icon) = &icon_image {
            let icon_color = theme_colors().text_secondary.c4f();

            let mut paint = skia::Paint::default();
            paint.set_color_filter(skia::color_filters::blend(
                icon_color.to_color(),
                skia::BlendMode::SrcIn,
            ));
            paint.set_anti_alias(true);

            let resampler = skia::CubicResampler::catmull_rom();

            canvas.draw_image_rect_with_sampling_options(
                icon,
                None,
                skia::Rect::from_xywh(icon_x, icon_y, icon_size, icon_size),
                resampler,
                &paint,
            );
        }

        // Level steps: a row of rounded segments spanning the card, inset
        // from the sides by the same margin that sits below them. Filled
        // steps use the icon colour, the rest the same colour faded, so the
        // row reads at any output scale.
        let inset = w * 0.12;
        let seg_gap = w * 0.011;
        let seg_height = w * 0.06;
        let seg_radius = otto_kit::corners::radius(seg_gap);
        let steps = max_level.max(1);
        let seg_width = (w - 2.0 * inset - seg_gap * (steps - 1) as f32) / steps as f32;
        let seg_y = icon_y + icon_size + h * 0.1;

        let mut on_paint = skia::Paint::new(text_color, None);
        on_paint.set_anti_alias(true);
        let mut off_paint = skia::Paint::new(
            skia::Color4f::new(
                text_color.r,
                text_color.g,
                text_color.b,
                text_color.a * 0.25,
            ),
            None,
        );
        off_paint.set_anti_alias(true);

        for i in 0..steps {
            let x = inset + i as f32 * (seg_width + seg_gap);
            let rect = skia::Rect::from_xywh(x, seg_y, seg_width, seg_height);
            let paint = if i < level as usize {
                &on_paint
            } else {
                &off_paint
            };
            canvas.draw_rrect(
                skia::RRect::new_rect_xy(rect, seg_radius, seg_radius),
                paint,
            );
        }

        skia::Rect::from_xywh(0.0, 0.0, w, h)
    };
    let scale_factor = crate::config::Config::with(|c| c.screen_scale) as f32;
    LayerTreeBuilder::default()
        .key("osd_view")
        .size((Size::percent(1.0, 1.0), None))
        .layout_style(taffy::style::Style {
            display: taffy::style::Display::Flex,
            justify_content: Some(taffy::JustifyContent::Center),
            align_items: Some(taffy::AlignItems::Center),
            ..Default::default()
        })
        .pointer_events(false)
        .children(vec![LayerTreeBuilder::default()
            .key("osd_inner")
            .size((
                Size {
                    width: taffy::Dimension::Length(180.0 * scale_factor),
                    height: taffy::Dimension::Length(180.0 * scale_factor),
                },
                None,
            ))
            .background_color(crate::theme::chrome_material(theme_colors().material_thin))
            .blend_mode(crate::theme::chrome_blend_mode())
            .border_corner_radius(BorderRadius::new_single(otto_kit::corners::radius(
                24.0 * scale_factor,
            )))
            .content(Some(draw_osd_content))
            .pointer_events(false)
            .build()
            .unwrap()])
        .build()
        .unwrap()
}
