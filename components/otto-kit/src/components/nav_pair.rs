//! The Back/Forward split button of a browsing window's header.
//!
//! One capsule the width of two segments, on the segmented control's
//! recessed track, divided by a seam that stops short of its ends. Each half
//! carries an arrow, dimmed when there is nowhere for it to go, and the held
//! half darkens for as long as it is down.
//!
//! The caller places the capsule (a [`WIDTH`] × [`HEIGHT`] rect) and tracks
//! the pointer; [`side_at`] says which half a point falls on.

// Rust guideline compliant 2026-02-21

use skia_safe::{Canvas, Contains, Paint, Point, RRect, Rect};

use crate::common::Renderable;
use crate::components::icon::Icon;
use crate::icons;
use crate::theme::Theme;

/// Width of one half of the capsule, in points.
pub const SEGMENT_WIDTH: f32 = 30.0;
/// Width of the whole capsule, in points.
pub const WIDTH: f32 = SEGMENT_WIDTH * 2.0;
/// Height of the capsule, in points.
pub const HEIGHT: f32 = 26.0;
/// Corner radius of the capsule, in points: the header's toolbar buttons
/// share it.
pub const RADIUS: f32 = 7.0;
/// Side of an arrow glyph, in points.
const GLYPH_SIZE: f32 = 16.0;
/// Stroke of the arrows in the Solar grid: heavier than the other toolbar
/// glyphs, so the two halves read at a glance.
const GLYPH_STROKE: f32 = 2.5;
/// Side of the drawn chevron that stands in without the Solar set.
const CHEVRON_SIZE: f32 = 13.0;
/// How far the seam stops short of the capsule's top and bottom.
const SEAM_INSET: f32 = 5.0;

/// One half of the capsule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavSide {
    /// The left half, going back through the history.
    Back,
    /// The right half, going forward again.
    Forward,
}

/// What the capsule shows: which halves can go anywhere, and which is held.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NavPair {
    /// Whether there is anywhere to go back to.
    pub can_go_back: bool,
    /// Whether there is anywhere to go forward to.
    pub can_go_forward: bool,
    /// The half held down, if any.
    pub pressed: Option<NavSide>,
}

/// The rect of `side`'s half of the capsule filling `group`.
pub fn side_rect(group: Rect, side: NavSide) -> Rect {
    let left = match side {
        NavSide::Back => group.left,
        NavSide::Forward => group.left + SEGMENT_WIDTH,
    };
    Rect::from_xywh(left, group.top, SEGMENT_WIDTH, group.height())
}

/// The half of the capsule filling `group` that `(x, y)` falls on, if any.
pub fn side_at(group: Rect, x: f32, y: f32) -> Option<NavSide> {
    let point = Point::new(x, y);
    [NavSide::Back, NavSide::Forward]
        .into_iter()
        .find(|&side| side_rect(group, side).contains(point))
}

/// Draws the capsule `pair` describes, filling `group`.
pub fn draw(canvas: &Canvas, group: Rect, pair: NavPair, theme: &Theme) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(theme.control_track);
    canvas.draw_rrect(RRect::new_rect_xy(group, RADIUS, RADIUS), &paint);

    // A disabled half is never armed, so nothing here checks whether the
    // held one can go anywhere.
    if let Some(pressed) = pair.pressed {
        paint.set_color(theme.fill_secondary);
        canvas.draw_rrect(half_rrect(group, pressed), &paint);
    }

    paint.set_color(theme.fill_secondary);
    paint.set_stroke_width(1.0);
    let seam = group.left + SEGMENT_WIDTH;
    canvas.draw_line(
        Point::new(seam, group.top + SEAM_INSET),
        Point::new(seam, group.bottom - SEAM_INSET),
        &paint,
    );

    for (side, enabled) in [
        (NavSide::Back, pair.can_go_back),
        (NavSide::Forward, pair.can_go_forward),
    ] {
        draw_arrow(canvas, side_rect(group, side), side, enabled, theme);
    }
}

/// One half as its own shape: rounded on the capsule's outside edge, square
/// at the seam, so a held half fills its corner of the capsule.
fn half_rrect(group: Rect, side: NavSide) -> RRect {
    let round = Point::new(RADIUS, RADIUS);
    let square = Point::new(0.0, 0.0);
    // Radii run from the top left, clockwise.
    let radii = match side {
        NavSide::Back => [round, square, square, round],
        NavSide::Forward => [square, round, round, square],
    };
    RRect::new_rect_radii(side_rect(group, side), &radii)
}

fn draw_arrow(canvas: &Canvas, rect: Rect, side: NavSide, enabled: bool, theme: &Theme) {
    let color = if enabled {
        theme.text_primary
    } else {
        theme.text_tertiary
    };
    let (glyph, chevron) = match side {
        NavSide::Back => ("go-previous-symbolic", "chevron-left"),
        NavSide::Forward => ("go-next-symbolic", "chevron-right"),
    };
    let center = Point::new(rect.center_x(), rect.center_y());
    if icons::draw_solar_glyph(canvas, glyph, center, GLYPH_SIZE, color, GLYPH_STROKE) {
        return;
    }
    Icon::new(chevron)
        .with_size(CHEVRON_SIZE)
        .with_color(color)
        .at(center.x - CHEVRON_SIZE / 2.0, center.y - CHEVRON_SIZE / 2.0)
        .render(canvas);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_half_of_the_capsule_answers_for_its_own_side() {
        let group = Rect::from_xywh(10.0, 0.0, WIDTH, HEIGHT);
        assert_eq!(side_at(group, 12.0, 10.0), Some(NavSide::Back));
        assert_eq!(
            side_at(group, 10.0 + WIDTH - 2.0, 10.0),
            Some(NavSide::Forward)
        );
        assert_eq!(side_at(group, 5.0, 10.0), None);
    }
}
