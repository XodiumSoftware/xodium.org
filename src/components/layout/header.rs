//! The page's opening band.

use gpui::{Div, ParentElement, Styled, div, px};

use crate::components::ui::ascii_art::ascii_art;

/// Size of the ASCII mark, in pixels.
const MARK_SIZE: f32 = 9.0;

/// The page's opening band: the XODIUM mark with its tagline beside it.
pub(crate) fn header() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(16.0))
        .pb(px(24.0))
        .px(px(24.0))
        .child(ascii_art(MARK_SIZE))
        .child(div().text_size(px(12.0)).child("> BECAUSE WE CAN."))
}
