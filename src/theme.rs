//! Site-wide palette, adapted from the daisyUI "halloween" theme.
//!
//! Components reference these rather than hardcoded hex values, so a palette change
//! is a single edit here.

use gpui::Rgba;

/// Page background and default surface.
pub(crate) const BASE: Rgba = Rgba {
    r: 0x1bu8 as f32 / 255.0,
    g: 0x18u8 as f32 / 255.0,
    b: 0x16u8 as f32 / 255.0,
    a: 1.0,
};

/// Muted surface for raised cards.
pub(crate) const NEUTRAL: Rgba = Rgba {
    r: 0x2fu8 as f32 / 255.0,
    g: 0x1bu8 as f32 / 255.0,
    b: 0x05u8 as f32 / 255.0,
    a: 1.0,
};

/// Highlight colour for calls to action.
pub(crate) const PRIMARY: Rgba = Rgba {
    r: 0xffu8 as f32 / 255.0,
    g: 0x8fu8 as f32 / 255.0,
    b: 0x00u8 as f32 / 255.0,
    a: 1.0,
};

/// Default body text.
pub(crate) const SECONDARY: Rgba = Rgba {
    r: 0xcdu8 as f32 / 255.0,
    g: 0xcdu8 as f32 / 255.0,
    b: 0xcdu8 as f32 / 255.0,
    a: 1.0,
};

/// Supporting text, dimmed from [`SECONDARY`].
pub(crate) const TERTIARY: Rgba = Rgba {
    r: 0x98u8 as f32 / 255.0,
    g: 0x97u8 as f32 / 255.0,
    b: 0x96u8 as f32 / 255.0,
    a: 1.0,
};
