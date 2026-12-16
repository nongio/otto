use layers::{
    engine::NodeRef,
    prelude::{taffy, Layer, LayerTree, LayerTreeBuilder, View},
    taffy::prelude::FromLength,
    types::{BorderRadius, PaintColor, Size},
};

use crate::config::Config;
use crate::workspaces::dock::{icon_color_filter, BASE_ICON_SIZE};

use super::{
    model::AppSwitcherModel,
    render::{draw_appswitcher_overlay, layout_metrics},
};

/// Build the full app-switcher layer tree from the current model state.
///
/// The panel and its children are rebuilt declaratively; the `View` engine
/// diffs the tree and only applies changed properties, so this is efficient.
pub fn render_appswitcher(state: &AppSwitcherModel, view: &View<AppSwitcherModel>) -> LayerTree {
    let layout = layout_metrics(state);
    let slot_size = layout.slot_px;
    // The switcher mirrors the same untinted icon sources the dock does, so it
    // has to re-apply the dock's tint to keep a themed desktop consistent —
    // unless the user opted the switcher out. The colour and strength still
    // come from `[dock]`; this only decides whether the tint reaches here.
    let icon_filter = if Config::with(|c| c.appswitcher.colorize_icons) {
        icon_color_filter()
    } else {
        None
    };
    // lay-rs reads a layer's `color_filter` only where it composites an
    // offscreen surface — see `drawing/scene.rs`, the image-cached branch — so
    // an uncached mirror silently drops the tint. The dock's mirror caches for
    // its own reasons and gets the tint for free; this one has to ask, and only
    // while there is a filter to apply, so an untinted switcher keeps painting
    // straight through as it always has.
    let cached = icon_filter.is_some();

    let apps_children: Vec<LayerTree> = state
        .apps
        .iter()
        .zip(state.icon_stacks.iter())
        .enumerate()
        .filter_map(|(index, (app, node_ref))| {
            let node_ref: NodeRef = (*node_ref)?;
            let identifier = app.identifier.clone();
            let view_ref = view.clone();
            let scale = if BASE_ICON_SIZE > 0.0 {
                layout.icon_box_px / BASE_ICON_SIZE
            } else {
                1.0
            };
            let wrap = LayerTreeBuilder::with_key(format!("switcher_wrap_{}", identifier))
                .layout_style(taffy::Style {
                    size: taffy::Size {
                        width: taffy::Dimension::Length(slot_size),
                        height: taffy::Dimension::Length(slot_size),
                    },
                    ..Default::default()
                })
                .children(vec![LayerTreeBuilder::with_key(format!(
                    "switcher_mirror_{}",
                    identifier
                ))
                .layout_style(taffy::Style {
                    position: taffy::Position::Absolute,
                    size: taffy::Size {
                        width: taffy::Dimension::Length(BASE_ICON_SIZE),
                        height: taffy::Dimension::Length(BASE_ICON_SIZE),
                    },
                    ..Default::default()
                })
                .opacity((1.0, None))
                .position(layers::prelude::Point {
                    x: slot_size / 2.0,
                    y: slot_size / 2.0,
                })
                .anchor_point(layers::prelude::Point { x: 0.5, y: 0.5 })
                .scale(layers::prelude::Point::new(scale, scale))
                .replicate_node(Some(node_ref))
                .color_filter(icon_filter.clone())
                .picture_cached(cached)
                .image_cache(cached)
                .on_pointer_in(move |_: &Layer, _x, _y| {
                    view_ref.update_state(&AppSwitcherModel {
                        current_app: index,
                        ..view_ref.get_state()
                    });
                })
                .build()
                .unwrap()])
                .build()
                .unwrap();
            Some(wrap)
        })
        .collect();

    LayerTreeBuilder::with_key("appswitcher_apps_container")
        .layout_style(taffy::Style {
            position: taffy::Position::Absolute,
            display: taffy::Display::Flex,
            justify_content: Some(taffy::JustifyContent::Center),
            align_items: Some(taffy::AlignItems::Center),
            gap: taffy::Size::<taffy::LengthPercentage>::from_length(layout.gap_px),
            // The icon row only: the label band below it is drawn by the
            // panel's overlay.
            size: taffy::Size {
                width: taffy::Dimension::Length(layout.width_px),
                height: taffy::Dimension::Length(slot_size + 2.0 * layout.padding_px),
            },
            ..Default::default()
        })
        .pointer_events(false)
        .background_color(PaintColor::Solid {
            color: layers::prelude::Color::new_rgba(0.0, 0.0, 0.0, 0.0),
        })
        .children(apps_children)
        .build()
        .unwrap()
}

/// Build a panel LayerTree that wraps the apps container with the blur background
/// and selection overlay drawing.
pub fn render_appswitcher_panel(
    state: &AppSwitcherModel,
    view: &View<AppSwitcherModel>,
) -> LayerTree {
    let layout = layout_metrics(state);
    let (w, h) = (layout.width_px, layout.height_px);
    let overlay = draw_appswitcher_overlay(state);
    let apps_tree = render_appswitcher(state, view);

    LayerTreeBuilder::with_key("appswitcher_panel")
        .blend_mode(crate::theme::chrome_blend_mode())
        .background_color(PaintColor::Solid {
            color: crate::theme::chrome_material(crate::theme::theme_colors().material_thin),
        })
        .size((
            Size::points(w, h),
            Some(layers::engine::animation::Transition::spring(0.4, 0.0)),
        ))
        .border_corner_radius((
            BorderRadius::new_single(otto_kit::corners::radius(layout.panel_radius_px)),
            None,
        ))
        .layout_style(taffy::Style {
            display: taffy::Display::Flex,
            justify_content: Some(taffy::JustifyContent::Center),
            align_items: Some(taffy::AlignItems::FlexStart),
            ..Default::default()
        })
        .content(Some(overlay))
        .pointer_events(false)
        .children(vec![apps_tree])
        .build()
        .unwrap()
}
