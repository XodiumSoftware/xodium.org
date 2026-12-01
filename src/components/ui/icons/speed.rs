//! Bolt glyph.

use gpui::{Styled, Svg, px, svg};

use crate::theme;

/// Bolt glyph.
pub(crate) fn speed(size: f32) -> Svg {
    svg()
        .data(RAW.as_bytes())
        .size(px(size))
        .text_color(theme::BASE_CONTENT)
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
                <polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2" />
            </svg>
"###;
