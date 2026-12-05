//! The balloon: a rounded rect with an arrow on one edge, pointing at what it
//! belongs to. The dock's labels and the dictation balloon under the caret
//! draw this one shape.

// Rust guideline compliant 2026-02-21

/// Which edge of a balloon its arrow sticks out of, i.e. which way it points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BalloonArrow {
    Top,
    Bottom,
    Left,
    Right,
}

/// A rounded rect with an arrow on one edge, filling `width` × `height` at
/// `(x, y)` — arrow included.
///
/// Only the bottom-arrow shape is built by hand; the others are that same
/// path turned, which keeps the rounded arrow tip and the corner radii
/// identical whichever way the balloon points. `arrow_position` runs left to
/// right on a top or bottom edge whichever way it points.
pub fn draw_balloon_rect(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    corner_radius: f32,
    arrow_width: f32,
    arrow_height: f32,
    arrow_position: f32, // Position of the arrow along the arrow edge (0.0 to 1.0)
    arrow_corner_radius: f32,
    arrow: BalloonArrow,
) -> skia_safe::Path {
    if arrow == BalloonArrow::Top {
        // Half a turn: the arrow edge moves to the top and left swaps with
        // right, so the position is mirrored to stay measured from the left.
        let base = draw_balloon_rect(
            0.0,
            0.0,
            width,
            height,
            corner_radius,
            arrow_width,
            arrow_height,
            1.0 - arrow_position,
            arrow_corner_radius,
            BalloonArrow::Bottom,
        );
        let rotated = base.with_transform(&skia_safe::Matrix::rotate_deg(180.0));
        return rotated.with_transform(&skia_safe::Matrix::translate((x + width, y + height)));
    }
    if arrow != BalloonArrow::Bottom {
        // Build it pointing down in a frame with the axes swapped, then turn it.
        let base = draw_balloon_rect(
            0.0,
            0.0,
            height,
            width,
            corner_radius,
            arrow_width,
            arrow_height,
            arrow_position,
            arrow_corner_radius,
            BalloonArrow::Bottom,
        );
        let (degrees, offset) = match arrow {
            // Clockwise: down becomes left, and the path lands at negative x.
            BalloonArrow::Left => (90.0, (x + width, y)),
            // Counter-clockwise: down becomes right, negative y.
            _ => (-90.0, (x, y + height)),
        };
        let rotated = base.with_transform(&skia_safe::Matrix::rotate_deg(degrees));
        return rotated.with_transform(&skia_safe::Matrix::translate(offset));
    }

    let mut builder = skia_safe::PathBuilder::new();

    // Calculate the arrow tip position
    let arrow_tip_x = x + arrow_position * width;
    let arrow_base_left_x = arrow_tip_x - arrow_width / 2.0;
    let arrow_base_right_x = arrow_tip_x + arrow_width / 2.0;

    // Move to the starting point (top-left corner)
    builder.move_to((x + corner_radius, y));

    // Top edge
    builder.line_to((x + width - corner_radius, y));
    builder.arc_to_tangent(
        (x + width, y),
        (x + width, y + corner_radius),
        corner_radius,
    );

    // Right edge
    builder.line_to((x + width, y + height - corner_radius - arrow_height));
    builder.arc_to_tangent(
        (x + width, y + height - arrow_height),
        (x + width - corner_radius, y + height - arrow_height),
        corner_radius,
    );

    // Arrow with rounded corners
    builder.line_to((
        arrow_base_right_x, //- arrow_corner_radius,
        y + height - arrow_height,
    ));
    builder.arc_to_tangent(
        (arrow_base_right_x, y + height - arrow_height),
        (arrow_tip_x, y + height),
        arrow_corner_radius,
    );
    builder.arc_to_tangent(
        (arrow_tip_x, y + height),
        (arrow_base_left_x, y + height - arrow_height),
        arrow_corner_radius,
    );
    builder.arc_to_tangent(
        (arrow_base_left_x, y + height - arrow_height),
        (x + corner_radius, y + height - arrow_height),
        arrow_corner_radius,
    );

    // Bottom edge
    builder.line_to((x + corner_radius, y + height - arrow_height));
    builder.arc_to_tangent(
        (x, y + height - arrow_height),
        (x, y + height - corner_radius - arrow_height),
        corner_radius,
    );

    // Left edge
    builder.line_to((x, y + corner_radius));
    builder.arc_to_tangent((x, y), (x + corner_radius, y), corner_radius);

    // Close the path
    builder.close();
    builder.detach()
}
