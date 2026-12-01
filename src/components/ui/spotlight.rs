//! Cursor-following light inside hovered controls.
//!
//! Not wired into a band yet.

#![allow(dead_code)]

use gpui::{
    App, Div, Hsla, IntoElement, ParentElement, Pixels, Point, RenderOnce, Styled, Window, div,
    linear_color_stop, linear_gradient, px,
};

/// Diameter of the glow that follows the pointer.
const GLOW_SIZE: f32 = 220.0;

/// Glow layer that follows the pointer inside a surface.
#[derive(IntoElement)]
pub(crate) struct Spotlight {
    position: Point<Pixels>,
    color: Hsla,
}

impl Spotlight {
    /// Creates a glow anchored at `position`, in the surface's own coordinates.
    pub(crate) fn new(position: Point<Pixels>, color: Hsla) -> Self {
        Self { position, color }
    }
}

impl RenderOnce for Spotlight {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .absolute()
            .left(self.position.x - px(GLOW_SIZE / 2.0))
            .top(self.position.y - px(GLOW_SIZE / 2.0))
            .size(px(GLOW_SIZE))
            .rounded_full()
            .bg(linear_gradient(
                180.0,
                linear_color_stop(
                    Hsla {
                        a: 0.28,
                        ..self.color
                    },
                    0.0,
                ),
                linear_color_stop(
                    Hsla {
                        a: 0.0,
                        ..self.color
                    },
                    1.0,
                ),
            ))
    }
}

/// Draws `content` with a glow at `position`, in the surface's own coordinates.
///
/// The returned [`Div`] is the surface; give it a position and its own fill.
pub(crate) fn spotlight_surface<F>(position: Point<Pixels>, color: Hsla, content: F) -> Div
where
    F: FnOnce() -> Div,
{
    content().relative().child(Spotlight::new(position, color))
}
