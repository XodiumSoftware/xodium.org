//! Site-wide palette and shape tokens, adapted from the daisyUI "halloween" theme.
//!
//! Components reference these rather than hardcoded hex values, so a palette change
//! is a single edit here.

#![allow(clippy::mistyped_literal_suffixes)]

use gpui::{Pixels, Rgba, px};

/// Builds an opaque colour from a `0xRRGGBB` literal at compile time.
const fn color(hex: u32) -> Rgba {
    let [_, r, g, b] = hex.to_be_bytes();
    Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

/// Page background and default surface.
pub(crate) const BASE_100: Rgba = color(0x1b_18_16);

/// Default body text.
pub(crate) const BASE_CONTENT: Rgba = color(0xcd_cd_cd);

/// Highlight colour for calls to action.
pub(crate) const PRIMARY: Rgba = color(0xff_8f_00);

/// Muted surface for raised cards.
pub(crate) const NEUTRAL: Rgba = color(0x2f_1b_05);

/// Hairline width for borders.
pub(crate) const BORDER: Pixels = px(1.0);

/// Border colour for tiles and dividers.
pub(crate) const DIVIDER: Rgba = BASE_CONTENT;

/// Background a half settles on while hovered.
pub(crate) const HOVER_SURFACE: Rgba = NEUTRAL;

/// Colour a clickable label settles on while hovered.
pub(crate) const HOVER_TEXT: Rgba = PRIMARY;
