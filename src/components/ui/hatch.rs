//! Repeating hatch fills painted behind a hero half.

use gpui::{Bounds, PathBuilder, Pixels, Window, fill, point, px, size};

use crate::theme;

/// Distance between neighbouring hatch lines or dots.
pub(crate) const STEP: f32 = 8.0;

/// Paints a one-pixel dot per cell of a square grid.
pub(crate) fn paint_dotted(bounds: Bounds<Pixels>, step: f32, window: &mut Window) {
    let mut y = bounds.origin.y;
    while y < bounds.bottom() {
        let mut x = bounds.origin.x;
        while x < bounds.right() {
            window.paint_quad(fill(
                Bounds {
                    origin: point(x, y),
                    size: size(px(1.0), px(1.0)),
                },
                theme::HATCH,
            ));
            x += px(step);
        }
        y += px(step);
    }
}

/// Paints 45-degree lines running top-left to bottom-right, `step` pixels apart.
///
/// Each line is defined by its x-intercept on the top edge and clipped to
/// `bounds`, so stripes near the edges draw only where they cross the box.
pub(crate) fn paint_diagonal(bounds: Bounds<Pixels>, step: f32, window: &mut Window) {
    let left: f32 = bounds.origin.x.into();
    let top: f32 = bounds.origin.y.into();
    let width: f32 = bounds.size.width.into();
    let height: f32 = bounds.size.height.into();

    let mut intercept = -height;
    while intercept < width {
        let from_x = intercept.max(0.0);
        let to_x = (intercept + height).min(width);
        if to_x > from_x {
            let from_y = from_x - intercept;
            let to_y = to_x - intercept;
            let mut path = PathBuilder::stroke(px(1.0));
            path.move_to(point(px(left + from_x), px(top + from_y)));
            path.line_to(point(px(left + to_x), px(top + to_y)));
            if let Ok(path) = path.build() {
                window.paint_path(path, theme::HATCH);
            }
        }
        intercept += step;
    }
}
