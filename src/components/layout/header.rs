//! The page's opening band.

use std::time::Duration;

use gpui::{Animation, AnimationExt, Div, ParentElement, Styled, Window, div, px};

use crate::components::ui::ascii_art::ascii_art;

use crate::app::MOBILE_BREAKPOINT;

use crate::theme;
use crate::utils::ease_out_cubic;

/// Size of the ASCII mark, in pixels.
const MARK_SIZE: f32 = 9.0;

/// ASCII mark scale applied on narrow viewports.
const MOBILE_SCALE: f32 = 0.8;

/// How long the tagline takes to settle.
const TAGLINE_ENTER_DURATION: Duration = Duration::from_millis(400);

/// Pause before the tagline slides in.
const TAGLINE_ENTER_HOLD: Duration = Duration::from_millis(700);

/// How far the tagline slides from the left as it opens.
const TAGLINE_ENTER_SLIDE: f32 = 12.0;

/// The page's opening band: the XODIUM mark and its tagline.
pub(crate) fn header(window: &mut Window) -> Div {
    let mobile = window.viewport_size().width < px(MOBILE_BREAKPOINT);
    let scale = if mobile { MOBILE_SCALE } else { 1.0 };

    let enter = TAGLINE_ENTER_HOLD + TAGLINE_ENTER_DURATION;
    let hold = TAGLINE_ENTER_HOLD.as_secs_f32() / enter.as_secs_f32();

    let band = div()
        .flex()
        .flex_wrap()
        .gap(px(16.0))
        .py(px(8.0))
        .px(px(24.0));
    let band = if mobile {
        band.flex_col().items_start()
    } else {
        band.items_center()
    };

    band.child(
        ascii_art()
            .text_size(px(MARK_SIZE * scale))
            .line_height(px(MARK_SIZE * scale * 1.15))
            .text_color(theme::TERTIARY)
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
