//! Package glyph.

use gpui::{Styled, Svg, px, svg};

use crate::theme;

/// Package glyph.
pub(crate) fn inspect(size: f32) -> Svg {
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
                <path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z" />
                <polyline points="3.27 6.96 12 12.01 20.73 6.96" />
                <line x1="12" y1="22.08" x2="12" y2="12" />
            </svg>
"###;
