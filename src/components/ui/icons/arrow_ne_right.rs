//! Upward-right arrow, for the subproject cards.

use gpui::{ElementId, Hsla, InteractiveElement, Stateful, Styled, Svg, px, svg};

/// Upward-right arrow, for the subproject cards.
///
/// `Svg` paints from its own style rather than the inherited text style, so the
/// colour is a parameter instead of something an ancestor can supply. The id is a
/// parameter too: hover needs element state, and a fixed id would be shared by every
/// instance on the page.
pub(crate) fn arrow_ne_right(
    id: impl Into<ElementId>,
    size: f32,
    color: impl Into<Hsla>,
) -> Stateful<Svg> {
    svg()
        .data(RAW.as_bytes())
        .size(px(size))
        .text_color(color)
        .id(id)
}

#[allow(clippy::needless_raw_string_hashes)]
const RAW: &str = r###"
    <svg
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 24 24"
                fill="none"
                stroke="#e8e8e8"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <line x1="7" y1="17" x2="17" y2="7" />
                <polyline points="8 7 17 7 17 16" />
            </svg>
"###;
