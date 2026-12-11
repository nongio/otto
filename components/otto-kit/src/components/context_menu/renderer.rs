use super::{ContextMenuState, ContextMenuStyle};
use crate::components::menu_item::{MenuItem, MenuItemGroup, VisualState};
use skia_safe::{Canvas, Paint, RRect, Rect};

/// Pure rendering functions for ContextMenu
///
/// Stateless drawing - all data passed as parameters.
pub struct ContextMenuRenderer;

/// Height of the strip a scroll arrow sits in, at either end of a capped menu.
const ARROW_STRIP: f32 = 14.0;

/// The narrowest a slider row is: room for a toggle, a name, a track worth
/// dragging and the percentage.
const SLIDER_MIN_WIDTH: f32 = 300.0;

/// How strongly a menu draws the controls' lit edge.
const MENU_EDGE_OPACITY: f32 = 0.4;

impl ContextMenuRenderer {
    /// Calculate menu dimensions from items and style
    ///
    /// Returns (width, height) in logical pixels.
    pub fn measure(state: &ContextMenuState, style: &ContextMenuStyle) -> (f32, f32) {
        Self::measure_items(state.items(), style)
    }

    /// The height the items want, padding included, in logical points and
    /// before any [`ContextMenuStyle::max_height`] cap.
    pub fn content_height(items: &[MenuItem], style: &ContextMenuStyle) -> f32 {
        items
            .iter()
            .map(|item| style.item_height_of(item))
            .sum::<f32>()
            + style.vertical_padding * 2.0
    }

    /// How much taller the items are than the menu is allowed to be — what
    /// there is to scroll. Zero when everything fits.
    pub fn overflow(items: &[MenuItem], style: &ContextMenuStyle) -> f32 {
        match style.max_height {
            Some(max) => (Self::content_height(items, style) - max).max(0.0),
            None => 0.0,
        }
    }

    /// The scroll offset that brings the row at `index` inside the box a
    /// capped list is drawn in, given where it is scrolled now.
    ///
    /// Keyboard navigation needs this: the arrows move a highlight that the
    /// pointer never has to reach, so a selection walking past the last
    /// visible row would otherwise disappear under the menu's edge. Returns
    /// the offset unchanged when the row is already in view, and zero when
    /// there is nothing to scroll.
    ///
    /// The row is kept clear of [`ARROW_STRIP`] at either end so it does not
    /// come to rest under a scroll arrow — at the very ends of the list the
    /// clamp takes that margin back, which is exactly where no arrow is drawn.
    pub fn scroll_to_reveal(
        items: &[MenuItem],
        style: &ContextMenuStyle,
        index: usize,
        scroll: f32,
    ) -> f32 {
        let overflow = Self::overflow(items, style);
        if overflow <= 0.0 {
            return 0.0;
        }
        let box_height = Self::content_height(items, style) - overflow;

        let mut top = style.vertical_padding;
        for item in items.iter().take(index) {
            top += style.item_height_of(item);
        }
        let bottom = top + items.get(index).map_or(0.0, |i| style.item_height_of(i));

        let scroll = scroll.clamp(0.0, overflow);
        let target = if top - ARROW_STRIP < scroll {
            top - ARROW_STRIP
        } else if bottom + ARROW_STRIP > scroll + box_height {
            bottom + ARROW_STRIP - box_height
        } else {
            scroll
        };
        target.clamp(0.0, overflow)
    }

    /// Calculate dimensions for specific items (used for submenus)
    ///
    /// Returned dimensions are already multiplied by `style.draw_scale`.
    pub fn measure_items(items: &[MenuItem], style: &ContextMenuStyle) -> (f32, f32) {
        let s = style.draw_scale;

        // Calculate height from items (item heights are in logical pixels).
        // A list longer than the menu may be tall is capped here, not cut
        // short: the surplus scrolls (see `render_depth`).
        let height = Self::content_height(items, style);
        let height = match style.max_height {
            Some(max) => height.min(max),
            None => height,
        } * s;

        // Use provided width or compute from content, then scale
        let width = style
            .width
            .unwrap_or_else(|| Self::compute_optimal_width(items, style).max(style.min_width))
            * s;

        (width, height)
    }

    /// Compute the optimal menu width based on item label text measurements.
    ///
    /// Measures every label (and shortcut) with the actual font, adds padding
    /// for icons and submenu arrows, and returns the widest row in logical pixels.
    pub fn compute_optimal_width(items: &[MenuItem], style: &ContextMenuStyle) -> f32 {
        use crate::components::menu_item::MenuItemKind;

        let item_style = style.item_style();
        let font = item_style.font();
        let icon_size: f32 = 16.0;
        let icon_gap: f32 = 6.0;
        let submenu_arrow_space: f32 = 20.0;

        let mut max_width: f32 = 0.0;
        // Alternates are measured too, so the menu keeps its width when Cmd
        // swaps them in.
        let with_alternates = items
            .iter()
            .flat_map(|item| std::iter::once(item).chain(item.alternate.as_deref()));
        for item in with_alternates {
            let (label, shortcut, is_submenu) = match &item.kind {
                MenuItemKind::Action {
                    label, shortcut, ..
                } => (label.as_str(), shortcut.as_deref(), false),
                MenuItemKind::Submenu { label, .. } => (label.as_str(), None, true),
                MenuItemKind::Separator => continue,
                MenuItemKind::Header { label } => {
                    let caption = crate::typography::styles::CAPTION_1_EMPHASIZED.font();
                    let row_w = item_style.horizontal_padding * 2.0
                        + crate::typography::measure_runs(&caption, label);
                    max_width = max_width.max(row_w);
                    continue;
                }
                MenuItemKind::Slider(slider) => {
                    // A picker adds its button and a gap, so the track keeps
                    // the room it has in a row without one.
                    let picker = if slider.picker.is_some() {
                        crate::components::menu_item::PICKER_WIDTH + 10.0
                    } else {
                        0.0
                    };
                    max_width = max_width.max(SLIDER_MIN_WIDTH + picker);
                    continue;
                }
            };

            // Measured in the faces the label will be drawn in: a font with
            // no glyph for the script reports the width of its missing-glyph
            // box, and the row would be sized for boxes rather than the text.
            let label_w = match &item.picture {
                Some(picture) => picture.size.0,
                None => crate::typography::measure_runs(&font, label),
            };
            let mut row_w = item_style.horizontal_padding * 2.0 + label_w;

            if item.icon.is_some() {
                row_w += icon_size + icon_gap;
            }
            if item.check_gutter {
                row_w += crate::components::menu_item::CHECK_GUTTER;
            }
            if let Some(sc) = shortcut {
                let (sc_w, _) = font.measure_str(sc, None);
                row_w += sc_w + 20.0; // gap between label and shortcut
            }
            if is_submenu {
                row_w += submenu_arrow_space;
            }
            if item.switch.is_some() {
                row_w += crate::components::menu_item::SWITCH_WIDTH
                    + crate::components::menu_item::SWITCH_GAP;
            }

            max_width = max_width.max(row_w);
        }

        // Add context menu horizontal padding (both sides)
        max_width + style.horizontal_padding * 2.0
    }

    /// Render items at a specific depth with specific selection
    ///
    /// `width` and `height` are the layer's actual pixel dimensions (already scaled).
    /// The canvas is scaled by `draw_scale` so all drawing uses unscaled logical coords.
    pub fn render_depth(
        canvas: &Canvas,
        items: &[MenuItem],
        selected: Option<usize>,
        style: &ContextMenuStyle,
        width: f32,
        height: f32,
        scroll: f32,
    ) {
        let s = style.draw_scale;
        let logical_w = width / s;
        let logical_h = height / s;

        canvas.save();
        canvas.scale((s, s));

        // Draw background and border at logical (unscaled) dimensions
        Self::draw_background(canvas, style, logical_w, logical_h);

        // The list scrolls inside the menu's box, so it is clipped to it and
        // slid up by the offset. The clip is the menu's own rounded shape, so
        // a row passing the top or bottom edge is cut by the corner rather
        // than spilling square out of it.
        let scroll = scroll.clamp(0.0, Self::overflow(items, style));
        canvas.save();
        if scroll > 0.0 || style.max_height.is_some() {
            canvas.clip_rrect(
                RRect::new_rect_xy(
                    Rect::from_xywh(0.0, 0.0, logical_w, logical_h),
                    style.corner_radius,
                    style.corner_radius,
                ),
                None,
                Some(true),
            );
        }
        canvas.translate((0.0, -scroll));

        // Draw menu items with states
        Self::draw_items_with_selection(
            canvas, items, selected, style, logical_w, scroll, logical_h,
        );

        canvas.restore();

        // The arrows go on last, over the list: they mark which way there is
        // more to see, and a row sliding under one has to disappear behind it
        // rather than through it.
        let overflow = Self::overflow(items, style);
        if overflow > 0.0 {
            if scroll > 0.5 {
                Self::draw_scroll_arrow(canvas, style, logical_w, 0.0, true);
            }
            if scroll < overflow - 0.5 {
                Self::draw_scroll_arrow(canvas, style, logical_w, logical_h - ARROW_STRIP, false);
            }
        }

        canvas.restore();
    }

    /// One end's scroll affordance: a strip in the menu's own colour with a
    /// chevron in it, hiding the row that runs under it and pointing at the
    /// rows past the edge.
    fn draw_scroll_arrow(
        canvas: &Canvas,
        style: &ContextMenuStyle,
        width: f32,
        top: f32,
        up: bool,
    ) {
        let strip = Rect::from_xywh(0.0, top, width, ARROW_STRIP);
        let mut fill = Paint::default();
        fill.set_color(style.background_color());
        fill.set_anti_alias(true);
        canvas.draw_rect(strip, &fill);

        let mut chevron = Paint::default();
        chevron.set_color(style.theme.text_secondary);
        chevron.set_anti_alias(true);
        chevron.set_style(skia_safe::paint::Style::Stroke);
        chevron.set_stroke_width(1.4);
        chevron.set_stroke_cap(skia_safe::PaintCap::Round);
        chevron.set_stroke_join(skia_safe::PaintJoin::Round);

        let cx = width / 2.0;
        let cy = top + ARROW_STRIP / 2.0;
        let (half_w, half_h) = (4.5, 2.5);
        let tip_y = if up { cy - half_h } else { cy + half_h };
        let base_y = if up { cy + half_h } else { cy - half_h };
        let mut path = skia_safe::PathBuilder::new();
        path.move_to(skia_safe::Point::new(cx - half_w, base_y));
        path.line_to(skia_safe::Point::new(cx, tip_y));
        path.line_to(skia_safe::Point::new(cx + half_w, base_y));
        canvas.draw_path(&path.detach(), &chevron);
    }

    /// Draw menu background and border
    fn draw_background(canvas: &Canvas, style: &ContextMenuStyle, width: f32, height: f32) {
        let popup_rect = RRect::new_rect_xy(
            Rect::from_xywh(0.0, 0.0, width, height),
            style.corner_radius,
            style.corner_radius,
        );

        // Draw background
        let mut bg_paint = Paint::default();
        bg_paint.set_color(style.background_color());
        bg_paint.set_anti_alias(true);
        canvas.draw_rrect(popup_rect, &bg_paint);

        // The controls' lit edge, so a menu catches the same light as the
        // fields and buttons it opens from, dimmed so it reads as a highlight
        // rather than an outline. It falls inside the menu: a stroke centred
        // on the edge would lose its outer half to the surface's clip.
        crate::components::control_edge::draw(
            canvas,
            Rect::from_xywh(0.0, 0.0, width, height),
            style.corner_radius,
            style.border_width,
            MENU_EDGE_OPACITY,
            &style.theme,
        );
    }

    /// Draw items with explicit selection (for depth-specific rendering)
    /// Draw the rows, hover state applied, clipped to what the box can show.
    ///
    /// `scroll` is how far the list has slid up — the canvas is already
    /// translated by it — and `visible_height` the box it slides inside.
    /// Rows outside that band are not built at all: a menu listing every
    /// installed font is well over a thousand rows while a dozen are on
    /// screen, and each row costs a clone and a text layout whether or not
    /// the clip goes on to throw it away. Culling here is what keeps such a
    /// menu openable rather than a stall on every frame it is up.
    fn draw_items_with_selection(
        canvas: &Canvas,
        items: &[MenuItem],
        selected: Option<usize>,
        style: &ContextMenuStyle,
        width: f32,
        scroll: f32,
        visible_height: f32,
    ) {
        // Save canvas state and translate for padding
        canvas.save();
        canvas.translate((style.horizontal_padding, style.vertical_padding));

        let (offset, visible) = Self::visible_items(items, selected, style, scroll, visible_height);

        // Render using MenuItemGroup, offset to where the first drawn row
        // actually sits in the list rather than at the list's own origin.
        MenuItemGroup::new()
            .at(0.0, offset)
            .with_width(width - style.horizontal_padding * 2.0)
            .with_style(style.item_style())
            .items(visible)
            .render(canvas);

        // Restore canvas state
        canvas.restore();
    }

    /// The rows intersecting the visible band, and the y the first of them
    /// sits at in the list's own coordinates.
    ///
    /// Split out from the drawing so the culling can be tested without a
    /// canvas: the arithmetic is where an off-by-one shows up as a row that
    /// blinks out at the edge of a scroll.
    fn visible_items(
        items: &[MenuItem],
        selected: Option<usize>,
        style: &ContextMenuStyle,
        scroll: f32,
        visible_height: f32,
    ) -> (f32, Vec<MenuItem>) {
        let top = scroll;
        let bottom = scroll + visible_height;

        let mut y = 0.0_f32;
        let mut offset = 0.0_f32;
        let mut visible: Vec<MenuItem> = Vec::new();
        for (i, item_data) in items.iter().enumerate() {
            let height = style.item_height_of(item_data);
            if y + height >= top && y <= bottom {
                if visible.is_empty() {
                    offset = y;
                }
                let mut data = item_data.clone();
                data.height = height;
                if Some(i) == selected {
                    data.set_visual_state(VisualState::Hovered);
                }
                visible.push(data);
            }
            y += height;
        }
        (offset, visible)
    }

    /// Hit test to determine which menu item is at the given position
    ///
    /// Returns the index of the item at (x, y), or None if outside menu bounds.
    /// Considers padding and returns None for separators.
    pub fn hit_test(
        state: &ContextMenuState,
        style: &ContextMenuStyle,
        x: f32,
        y: f32,
    ) -> Option<usize> {
        Self::hit_test_items(state.items(), style, x, y, state.scroll())
    }

    /// Hit test specific items (for depth-specific testing)
    ///
    /// `scroll` is how far the list is scrolled inside the menu's box: the
    /// pointer arrives in the box's coordinates, and the items have moved up
    /// by that much underneath it.
    ///
    /// Only rows a pointer highlights count: not a separator, a header or a
    /// slider, whose parts take the pointer themselves (see [`Self::row_at`]).
    pub fn hit_test_items(
        items: &[MenuItem],
        style: &ContextMenuStyle,
        x: f32,
        y: f32,
        scroll: f32,
    ) -> Option<usize> {
        let (index, _) = Self::row_at(items, style, x, y, scroll)?;
        let item = &items[index];
        (item.is_selectable() && item.slider_data().is_none()).then_some(index)
    }

    /// The row a pointer at `(x, y)` points at: [`Self::hit_test_items`],
    /// except that a switch row counts only over its switch, so the row is
    /// neither highlighted nor flipped from anywhere else along it.
    pub fn hit_test_pointer(
        items: &[MenuItem],
        style: &ContextMenuStyle,
        x: f32,
        y: f32,
        scroll: f32,
    ) -> Option<usize> {
        let index = Self::hit_test_items(items, style, x, y, scroll)?;
        if items[index].switch.is_none() {
            return Some(index);
        }
        Self::row_at(items, style, x, y, scroll)
            .is_some_and(|(_, row)| Self::on_switch(row, style, x))
            .then_some(index)
    }

    /// Whether `x` falls on the switch of a switch row drawn in `row`: a
    /// switch row is flipped from its switch, not from anywhere along it.
    pub fn on_switch(row: Rect, style: &ContextMenuStyle, x: f32) -> bool {
        use crate::components::menu_item::{SWITCH_GAP, SWITCH_WIDTH};
        let right = row.right() - style.item_style().horizontal_padding;
        // A little slack either side, as a target the size of the switch
        // alone is hard to hit.
        let slack = SWITCH_GAP / 2.0;
        x >= right - SWITCH_WIDTH - slack && x <= right + slack
    }

    /// The row under `(x, y)`, whatever it is, and the rectangle it is drawn
    /// in, in the menu box's coordinates.
    pub fn row_at(
        items: &[MenuItem],
        style: &ContextMenuStyle,
        x: f32,
        y: f32,
        scroll: f32,
    ) -> Option<(usize, Rect)> {
        // Use the same width logic as measure_items
        let total_width = style
            .width
            .unwrap_or_else(|| Self::compute_optimal_width(items, style).max(style.min_width));
        if x < style.horizontal_padding || x > total_width - style.horizontal_padding {
            return None;
        }

        // The pointer must be inside the *box*, which a capped menu ends
        // before its items do.
        let content_height = Self::content_height(items, style);
        let box_height = match style.max_height {
            Some(max) => content_height.min(max),
            None => content_height,
        };
        if y < style.vertical_padding || y > box_height - style.vertical_padding {
            return None;
        }

        // Into the list's own coordinates, which have slid up by `scroll`.
        let scroll = scroll.clamp(0.0, Self::overflow(items, style));
        let y = y + scroll;

        // Calculate position relative to first item
        let mut current_y = style.vertical_padding;

        for (i, item) in items.iter().enumerate() {
            let height = style.item_height_of(item);
            let item_bottom = current_y + height;

            if y >= current_y && y < item_bottom {
                let row = Rect::from_xywh(
                    style.horizontal_padding,
                    current_y - scroll,
                    total_width - style.horizontal_padding * 2.0,
                    height,
                );
                return Some((i, row));
            }

            current_y = item_bottom;
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_state() -> ContextMenuState {
        use crate::components::menu_item::{MenuItem, MenuItemKind};

        ContextMenuState::new(vec![
            MenuItem::new(MenuItemKind::Action {
                label: "Item 1".to_string(),
                shortcut: None,
                action_id: None,
            }),
            MenuItem::new(MenuItemKind::Separator),
            MenuItem::new(MenuItemKind::Action {
                label: "Item 2".to_string(),
                shortcut: None,
                action_id: None,
            }),
        ])
    }

    #[test]
    fn test_measure() {
        let state = create_test_state();
        let style = ContextMenuStyle::default();

        let (width, height) = ContextMenuRenderer::measure(&state, &style);

        assert!(width >= style.min_width);
        assert!(height > 0.0);
    }

    /// Twenty rows of 20pt in a box capped at 100pt: only a few fit, so the
    /// arrows walking the selection have to drag the list along.
    fn scrolling_menu() -> (Vec<MenuItem>, ContextMenuStyle) {
        use crate::components::menu_item::MenuItemKind;

        let items: Vec<MenuItem> = (0..20)
            .map(|i| {
                MenuItem::new(MenuItemKind::Action {
                    label: format!("Item {i}"),
                    shortcut: None,
                    action_id: None,
                })
            })
            .collect();
        let style = ContextMenuStyle::default()
            .with_item_metrics(13.0, 20.0)
            .with_max_height(100.0);
        (items, style)
    }

    #[test]
    fn only_the_rows_in_the_box_are_built() {
        let (items, style) = scrolling_menu();

        // Twenty 20pt rows in a 100pt box: five fit, plus the ones straddling
        // the edges. Nothing near a list's worth.
        let (offset, visible) =
            ContextMenuRenderer::visible_items(&items, None, &style, 0.0, 100.0);
        assert_eq!(offset, 0.0);
        assert!(visible.len() < items.len());
        assert!(visible.len() >= 5, "the box should be full");

        // Scrolled down, the drawn rows start further down the list and are
        // offset to where they actually sit, so they land under the pointer
        // where the hit test says they are. The row straddling the top edge
        // is drawn too — half of it is on screen.
        let (offset, scrolled) =
            ContextMenuRenderer::visible_items(&items, None, &style, 200.0, 100.0);
        assert_eq!(offset, 180.0);
        assert!(scrolled.len() <= visible.len() + 1);
        assert!(scrolled.len() >= 5);
    }

    #[test]
    fn an_uncapped_menu_still_draws_all_of_itself() {
        let (items, _) = scrolling_menu();
        let style = ContextMenuStyle::default().with_item_metrics(13.0, 20.0);
        let height = ContextMenuRenderer::content_height(&items, &style);
        let (offset, visible) =
            ContextMenuRenderer::visible_items(&items, None, &style, 0.0, height);
        assert_eq!(offset, 0.0);
        assert_eq!(visible.len(), items.len());
    }

    #[test]
    fn reveal_leaves_a_visible_row_alone() {
        let (items, style) = scrolling_menu();
        // Row 2 sits inside the box while it is at the top.
        assert_eq!(
            ContextMenuRenderer::scroll_to_reveal(&items, &style, 2, 0.0),
            0.0
        );
    }

    #[test]
    fn reveal_follows_the_selection_down_and_back_up() {
        let (items, style) = scrolling_menu();

        // Walking off the bottom scrolls just far enough to bring the row in.
        let down = ContextMenuRenderer::scroll_to_reveal(&items, &style, 10, 0.0);
        assert!(down > 0.0);
        assert!(
            ContextMenuRenderer::hit_test_items(&items, &style, 20.0, 50.0, down).is_some(),
            "the box should be showing rows once scrolled"
        );
        // ...and the row is now inside it, so a second call is a no-op.
        assert_eq!(
            ContextMenuRenderer::scroll_to_reveal(&items, &style, 10, down),
            down
        );

        // Coming back up scrolls the other way, never past the top.
        let up = ContextMenuRenderer::scroll_to_reveal(&items, &style, 1, down);
        assert!(up < down);
        assert_eq!(
            ContextMenuRenderer::scroll_to_reveal(&items, &style, 0, up),
            0.0
        );
    }

    #[test]
    fn reveal_stays_within_what_there_is_to_scroll() {
        let (items, style) = scrolling_menu();
        let overflow = ContextMenuRenderer::overflow(&items, &style);

        assert_eq!(
            ContextMenuRenderer::scroll_to_reveal(&items, &style, 19, 0.0),
            overflow
        );

        // A list that fits has nothing to scroll, whatever is selected.
        let short = ContextMenuStyle::default().with_item_metrics(13.0, 20.0);
        assert_eq!(
            ContextMenuRenderer::scroll_to_reveal(&items, &short, 19, 0.0),
            0.0
        );
    }

    #[test]
    fn a_slider_row_takes_the_pointer_itself_and_a_header_takes_none() {
        use crate::components::menu_item::{slider_layout, MenuItemIcon, SLIDER_HEIGHT};

        let items = vec![
            MenuItem::header("Output"),
            MenuItem::slider("out", "Output volume", 0.5).with_slider_toggle(
                MenuItemIcon::Named("audio-volume-high-symbolic".into()),
                true,
                "Mute output",
            ),
            MenuItem::action("Speakers"),
        ];
        let style = ContextMenuStyle::default();
        let (width, _) = ContextMenuRenderer::measure_items(&items, &style);
        assert!(width >= SLIDER_MIN_WIDTH);

        let header_y = style.vertical_padding + 2.0;
        let slider_y = style.vertical_padding + items[0].height + SLIDER_HEIGHT / 2.0;
        let x = width / 2.0;
        assert_eq!(
            ContextMenuRenderer::hit_test_items(&items, &style, x, header_y, 0.0),
            None
        );
        assert_eq!(
            ContextMenuRenderer::hit_test_items(&items, &style, x, slider_y, 0.0),
            None
        );
        let (index, row) =
            ContextMenuRenderer::row_at(&items, &style, x, slider_y, 0.0).expect("a row");
        assert_eq!(index, 1);
        assert_eq!(row.height(), SLIDER_HEIGHT);

        // The parts sit left to right inside the row, and the track has room.
        let slider = items[1].slider_data().expect("a slider");
        let layout = slider_layout(
            slider,
            &style.item_style(),
            row.left,
            row.top,
            row.width(),
            row.height(),
        );
        let toggle = layout.toggle.expect("a toggle");
        assert!(toggle.right < layout.track.left);
        assert!(layout.track.right < layout.readout.left);
        assert!(layout.track.width() > 120.0);
    }

    #[test]
    fn a_picker_sits_after_the_percentage_and_the_track_keeps_its_room() {
        use crate::components::menu_item::slider_layout;

        let plain =
            MenuItem::slider("app:Firefox", "Firefox volume", 0.5).with_slider_label("Firefox");
        let picked = plain.clone().with_slider_picker(
            "Speakers",
            "Output for Firefox",
            vec![MenuItem::action("Speakers").with_checked(true)],
        );
        let style = ContextMenuStyle::default();
        let track_width = |item: &MenuItem| {
            let (width, _) = ContextMenuRenderer::measure_items(std::slice::from_ref(item), &style);
            let layout = slider_layout(
                item.slider_data().expect("a slider"),
                &style.item_style(),
                style.horizontal_padding,
                style.vertical_padding,
                width - style.horizontal_padding * 2.0,
                item.height,
            );
            (layout.track.width(), layout)
        };
        let (plain_track, plain_layout) = track_width(&plain);
        let (picked_track, layout) = track_width(&picked);
        assert!(plain_layout.picker.is_none());
        let picker = layout.picker.expect("a picker");
        assert!(layout.readout.right < picker.left);
        assert!((plain_track - picked_track).abs() < 1.0);
    }

    #[test]
    fn test_measure_with_custom_width() {
        let state = create_test_state();
        let style = ContextMenuStyle::default().with_width(300.0);

        let (width, _height) = ContextMenuRenderer::measure(&state, &style);

        assert_eq!(width, 300.0);
    }
}
