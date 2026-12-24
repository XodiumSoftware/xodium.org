//! Site-wide palette, adapted from the daisyUI "halloween" theme.
//!
//! Components reference these rather than hardcoded hex values, so a palette change
//! is a single edit here.

use gpui::Rgba;

/// Monospaced font family used across the site, matching the embedded Lilex
/// files.
pub(crate) const FONT_MONO: &str = "Lilex";

/// Page background and default surface.
pub(crate) const BASE: Rgba = Rgba {
    r: 0x1bu8 as f32 / 255.0,
    g: 0x18u8 as f32 / 255.0,
    b: 0x16u8 as f32 / 255.0,
    a: 1.0,
};

/// Formats a palette token as a CSS `#rrggbb` colour string.
pub(crate) fn css_hex(color: Rgba) -> String {
    format!("#{:06x}", u32::from(color) >> 8)
}

/// Hairline rule between bands and inside the page frame.
pub(crate) const RULE: Rgba = Rgba {
    r: 0x62u8 as f32 / 255.0,
    g: 0x60u8 as f32 / 255.0,
    b: 0x5fu8 as f32 / 255.0,
    a: 1.0,
};

/// Hatch lines painted behind a hero half.
pub(crate) const HATCH: Rgba = Rgba {
    r: 0x48u8 as f32 / 255.0,
    g: 0x45u8 as f32 / 255.0,
    b: 0x44u8 as f32 / 255.0,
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
    r: 0x8au8 as f32 / 255.0,
    g: 0x89u8 as f32 / 255.0,
    b: 0x88u8 as f32 / 255.0,
    a: 1.0,
};

/// Fill a surface takes while it is hovered.
pub(crate) const HOVER_FILL: Rgba = Rgba {
    r: 0xcdu8 as f32 / 255.0,
    g: 0xcdu8 as f32 / 255.0,
    b: 0xcdu8 as f32 / 255.0,
    a: 0.05,
};

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn css_hex_formats_rgb() {
        assert_eq!(css_hex(PRIMARY), "#ff8f00");
        assert_eq!(css_hex(BASE), "#1b1816");
        assert_eq!(css_hex(RULE), "#62605f");
    }

    #[wasm_bindgen_test]
    fn css_hex_ignores_alpha() {
        let black = Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        let transparent_white = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.0,
        };

        assert_eq!(css_hex(black), "#000000");
        assert_eq!(css_hex(transparent_white), "#ffffff");
    }
}
