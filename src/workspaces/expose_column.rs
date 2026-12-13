//! The side canvas's column as exposé shows it.
//!
//! While exposé is up and the canvas has items, the column sits at the right
//! edge of its output, where an open canvas has it, at its real width, and
//! the window grid gives up the room it takes. Its top moves down to clear
//! exposé's workspace selector strip (see
//! [`super::Workspaces::expose_selector_bottom_px`]) while its bottom stays
//! put, so the column is shorter there; its items are laid out for that
//! height once, as exposé starts opening. The canvas (`crate::otto_canvas`)
//! publishes an [`ExposeColumn`]; exposé drives the column layer's frame
//! from its own progress, in the same animation as the window previews, so
//! the whole scene moves together.
//!
//! Every value here is output-local physical pixels.

// Rust guideline compliant 2026-02-21

use layers::prelude::Layer;
use layers::types::Point;

/// The side canvas column, as handed to exposé.
#[derive(Clone)]
pub struct ExposeColumn {
    /// The output the column is on.
    pub output: String,
    /// The column layer (`canvas_column`).
    pub layer: Layer,
    /// Where it is and where it goes.
    pub frame: ColumnFrame,
}

/// Where the column is on its output, on the desktop and in exposé.
///
/// The edges are those of the items' area; the column's layer reaches
/// `bleed_px` past them on every side, room for the items' shadows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColumnFrame {
    /// Left edge of the items' area with exposé closed: where the canvas is
    /// shown, or past the right edge of the output when it is hidden.
    pub rest_left_px: f32,
    /// Left edge of the items' area when the canvas is shown, which is
    /// where exposé has it.
    pub shown_left_px: f32,
    /// Top edge of the items' area with exposé closed: the desktop top for
    /// a shown canvas, the exposé top for a hidden one, which comes in from
    /// the right already at its exposé size.
    pub top_px: f32,
    /// Top edge of the items' area in exposé, below the selector strip.
    pub expose_top_px: f32,
    /// Bottom edge of the items' area, the same in both.
    pub bottom_px: f32,
    /// Width of the items' area.
    pub width_px: f32,
    /// How far the column's layer reaches past the items' area.
    pub bleed_px: f32,
    /// Space kept between the column and the window grid.
    pub margin_px: f32,
}

/// The column layer's frame: its position and size, the bleed included.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColumnRect {
    /// The layer's position.
    pub position: Point,
    /// The layer's width.
    pub width_px: f32,
    /// The layer's height.
    pub height_px: f32,
}

impl ColumnFrame {
    /// The column layer's frame at `progress` of the way into exposé, from
    /// 0 to 1: from where it rests on the desktop to where exposé has it.
    ///
    /// The left edge goes from rest to shown, so a shown column does not
    /// move sideways and a hidden one comes in from the right. The top goes
    /// from the desktop top to the exposé top while the bottom stays, so
    /// the column shortens from above. Values outside 0..1 (a spring's
    /// overshoot) extrapolate the same lines.
    #[must_use]
    pub fn rect_at(&self, progress: f32) -> ColumnRect {
        let lerp = |a: f32, b: f32| a + (b - a) * progress;
        let left = lerp(self.rest_left_px, self.shown_left_px);
        let top = lerp(self.top_px, self.expose_top_px);
        ColumnRect {
            position: Point {
                x: left - self.bleed_px,
                y: top - self.bleed_px,
            },
            width_px: self.width_px + 2.0 * self.bleed_px,
            height_px: (self.bottom_px - top).max(0.0) + 2.0 * self.bleed_px,
        }
    }

    /// The right edge the window grid may reach in exposé: the margin left
    /// of the column.
    #[must_use]
    pub fn grid_right_px(&self) -> f32 {
        self.shown_left_px - self.margin_px
    }
}

#[cfg(test)]
mod tests {
    use super::ColumnFrame;

    fn shown() -> ColumnFrame {
        ColumnFrame {
            rest_left_px: 1500.0,
            shown_left_px: 1500.0,
            top_px: 60.0,
            expose_top_px: 262.0,
            bottom_px: 1060.0,
            width_px: 400.0,
            bleed_px: 100.0,
            margin_px: 12.0,
        }
    }

    #[test]
    fn on_the_desktop_the_column_is_as_it_was() {
        let rect = shown().rect_at(0.0);
        assert_eq!((rect.position.x, rect.position.y), (1400.0, -40.0));
        assert_eq!((rect.width_px, rect.height_px), (600.0, 1200.0));
    }

    #[test]
    fn in_expose_it_starts_below_the_selector_and_keeps_its_bottom() {
        let frame = shown();
        let rect = frame.rect_at(1.0);
        assert_eq!(rect.position.y + frame.bleed_px, frame.expose_top_px);
        assert_eq!(
            rect.position.y + rect.height_px - frame.bleed_px,
            frame.bottom_px
        );
    }

    #[test]
    fn a_shown_column_only_shortens_from_above() {
        let frame = shown();
        for progress in [0.0, 0.25, 0.5, 1.0, 1.1] {
            let rect = frame.rect_at(progress);
            assert_eq!(rect.position.x, 1400.0, "moved sideways at {progress}");
            assert!(
                (rect.position.y + rect.height_px - frame.bleed_px - frame.bottom_px).abs() < 1e-3,
                "bottom moved at {progress}"
            );
        }
        assert!(frame.rect_at(0.5).height_px < frame.rect_at(0.0).height_px);
    }

    #[test]
    fn a_hidden_column_comes_in_from_the_right() {
        let frame = ColumnFrame {
            rest_left_px: 2020.0,
            top_px: 262.0,
            ..shown()
        };
        let start = frame.rect_at(0.0).position.x;
        let middle = frame.rect_at(0.5).position.x;
        let end = frame.rect_at(1.0);
        assert!(start > middle && middle > end.position.x);
        assert_eq!(end, shown().rect_at(1.0));
        for progress in [0.0, 0.5, 1.0] {
            let rect = frame.rect_at(progress);
            assert_eq!(
                (rect.position.y, rect.height_px),
                (end.position.y, end.height_px),
                "a hidden column slides in at its exposé size"
            );
        }
    }

    #[test]
    fn the_grid_stops_short_of_the_column() {
        assert_eq!(shown().grid_right_px(), 1500.0 - 12.0);
    }
}
