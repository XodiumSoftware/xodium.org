//! The page's opening band.

use std::time::Duration;

use gpui::{App, Div, ParentElement, Styled, Window, div, px};
use gpui_base::motion::{Easing, Keyframe, Keyframes, Timing, animate_keyframes};

use crate::components::ui::ascii_art::ascii_art;

use crate::theme;

/// Size of the ASCII mark, in pixels.
const MARK_SIZE: f32 = 9.0;

/// How long the tagline takes to settle.
const TAGLINE_ENTER_DURATION: Duration = Duration::from_millis(400);

/// Pause before the tagline slides in.
const TAGLINE_ENTER_HOLD: Duration = Duration::from_millis(700);

/// How far the tagline slides from the left as it opens.
const TAGLINE_ENTER_SLIDE: f32 = 12.0;

/// The page's opening band: the XODIUM mark with its tagline beside it.
pub(crate) fn header(window: &mut Window, cx: &mut App) -> Div {
    let frames = Keyframes::try_new([Keyframe::new(0.0, 0.0), Keyframe::new(1.0, 1.0)])
        .expect("static keyframes are valid");
    let progress = animate_keyframes(
        ("header", "tagline"),
        &frames,
        Timing::new(TAGLINE_ENTER_DURATION)
            .delay(TAGLINE_ENTER_HOLD.into())
            .ease(Easing::EaseOut),
        window,
        cx,
    )
    .value;

    div()
        .flex()
        .items_center()
        .gap(px(16.0))
        .py(px(8.0))
        .px(px(24.0))
        .child(
            ascii_art()
                .text_size(px(MARK_SIZE))
                .line_height(px(MARK_SIZE * 1.15))
                .text_color(theme::TERTIARY),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_size(px(12.0))
                .relative()
                .left(px(TAGLINE_ENTER_SLIDE * (1.0 - progress)))
                .opacity(progress)
                .child(div().text_color(theme::TERTIARY).child(">"))
                .child("BECAUSE WE CAN."),
        )
}
