//! The page's opening band.

use gpui::{Div, ParentElement, Styled, div, px, rgb};

use crate::components::ui::ascii_art::ascii_art;

/// Size of the ASCII mark, in pixels.
const MARK_SIZE: f32 = 9.0;

/// The page's opening band: the XODIUM mark and tagline.
pub(crate) fn header() -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .pb(px(24.0))
        .px(px(24.0))
        .child(ascii_art(MARK_SIZE))
        .child(
            div()
                .text_size(px(12.0))
                .text_color(rgb(0xd4_d4_d4))
                .child("Because we can."),
        )
}
