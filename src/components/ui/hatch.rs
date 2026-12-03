//! Repeating hatch fills painted behind a hero half.

use gpui::{
    Background, Bounds, Div, IntoElement, ParentElement, Pixels, Styled, Window, canvas, div, fill,
    pattern_slash, point, px, size,
};

use crate::theme;

/// Hatch pattern painted behind a half.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hatch {
    /// A dot per cell of a square grid, painted on a canvas.
    Dotted,
    /// 45-degree lines, drawn by the background shader.
    Diagonal,
}

impl Hatch {
    /// Starts a hatch layer with the given pattern.
    pub(crate) fn new(hatch: Self) -> Self {
        hatch
    }

    /// Builds the full-size background layer for this pattern.
    ///
    /// Diagonal stripes are a shader-tiled background, a single quad per repaint;
    /// the dotted fill has no shader counterpart and stays on the canvas.
    fn build(self) -> Div {
        let layer = div().absolute().top_0().left_0().size_full();
        match self {
            Self::Diagonal => layer.bg(Self::diagonal()),
            Self::Dotted => layer.child(
                canvas(
                    move |bounds, _, _| bounds,
                    move |bounds, _, window, _| Self::dotted(bounds, 8.0, window),
                )
                .size_full(),
            ),
        }
    }

    /// The 45-degree line fill, tiled by the background shader.
    fn diagonal() -> Background {
        pattern_slash(theme::HATCH, 1.0, 7.0)
    }

    /// Paints a one-pixel dot per cell of a square grid.
    fn dotted(bounds: Bounds<Pixels>, step: f32, window: &mut Window) {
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
}

impl IntoElement for Hatch {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        self.build()
    }
}
