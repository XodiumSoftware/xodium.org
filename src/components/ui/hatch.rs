//! Repeating hatch fills painted behind a hero half.

use gpui::{Bounds, Pixels, Window, fill, point, px, size};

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
