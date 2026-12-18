//! The page's opening band.

use std::time::Duration;

use gpui::{Animation, AnimationExt, Div, ParentElement, Pixels, Styled, Window, div, font, px};

use crate::components::ui::ascii_art::{MARK_COLUMNS, ascii_art};

use crate::app::is_mobile;

use crate::theme;
use crate::utils::ease_out_cubic;

/// Size of the ASCII mark, in pixels.
const MARK_SIZE: f32 = 9.0;

/// ASCII mark scale applied on narrow viewports.
const MOBILE_SCALE: f32 = 0.8;

/// Horizontal padding of the header band, in pixels.
const BAND_PADDING: f32 = 24.0;

/// Gap between the mark and the tagline, in pixels.
const BAND_GAP: f32 = 16.0;

/// How long the tagline takes to settle.
const TAGLINE_ENTER_DURATION: Duration = Duration::from_millis(400);

/// Pause before the tagline slides in.
const TAGLINE_ENTER_HOLD: Duration = Duration::from_millis(700);

/// How far the tagline slides from the left as it opens.
const TAGLINE_ENTER_SLIDE: f32 = 12.0;

/// Largest mark size that fits the band's content, in pixels.
fn mark_size(window: &Window, mobile: bool, content_width: Pixels) -> Pixels {
    let cap = if mobile {
        MARK_SIZE * MOBILE_SCALE
    } else {
        MARK_SIZE
    };

    let available = content_width - px(2.0 * BAND_PADDING);
    let font_id = window.text_system().resolve_font(&font(theme::FONT_MONO));
    let advance = window.text_system().layout_width(font_id, px(1.0), 'M');
    let fit = available / (MARK_COLUMNS * advance);

    px(fit.clamp(0.0, cap))
}

/// The page's opening band: the XODIUM mark and its tagline.
pub(crate) fn header(window: &mut Window, content_width: Pixels) -> Div {
    let mobile = is_mobile(window);
    let size = mark_size(window, mobile, content_width);

    let enter = TAGLINE_ENTER_HOLD + TAGLINE_ENTER_DURATION;
    let hold = TAGLINE_ENTER_HOLD.as_secs_f32() / enter.as_secs_f32();

    let band = div().flex().py(px(8.0)).px(px(BAND_PADDING));
    let band = if mobile {
        band.flex_col().items_start().pb(px(8.0 + BAND_GAP))
    } else {
        band.flex_wrap().items_center().gap(px(BAND_GAP))
    };

    band.child(
        ascii_art()
            .text_size(size)
            .line_height(size * 1.15)
            .text_color(theme::TERTIARY)
            .whitespace_nowrap()
            .flex_shrink_0(),
    )
    .child(
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .text_size(px(12.0))
            .relative()
            .flex_shrink_0()
            .child(div().text_color(theme::TERTIARY).child(">"))
            .child("BECAUSE WE CAN.")
            .with_animation(
                "header-tagline",
                Animation::new(enter)
                    .with_easing(move |progress| ease_out_cubic((progress - hold) / (1.0 - hold))),
                |tagline, progress| {
                    tagline
                        .left(px(TAGLINE_ENTER_SLIDE * (1.0 - progress)))
                        .opacity(progress)
                },
            ),
    )
}
