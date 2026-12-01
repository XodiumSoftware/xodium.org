//! Branch glyph.

use gpui::{Styled, Svg, px, svg};

use crate::theme;

/// Branch glyph.
pub(crate) fn branch(size: f32) -> Svg {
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
                <line x1="6" y1="3" x2="6" y2="15" />
                <circle cx="18" cy="6" r="3" />
                <circle cx="6" cy="18" r="3" />
                <path d="M18 9a9 9 0 0 1-9 9" />
            </svg>
"###;
