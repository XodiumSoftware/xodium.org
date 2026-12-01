//! Upward-right arrow, for the subproject cards.

use gpui::{Styled, Svg, px, svg};

use crate::theme;

/// Upward-right arrow, for the subproject cards.
pub(crate) fn arrow_ne_right(size: f32) -> Svg {
    svg()
        .data(RAW.as_bytes())
        .size(px(size))
        .text_color(theme::SECONDARY)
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
