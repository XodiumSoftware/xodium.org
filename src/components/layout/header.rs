//! The page's opening band.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Div, IntoElement, ParentElement, Pixels, Styled, Window, div, font, px,
};

use crate::components::ui::ascii_art::{AsciiArt, MARK_COLUMNS, ascii_art};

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

/// How long the mark takes to cycle through every font.
const MARK_SWAP_DURATION: Duration = Duration::from_secs(12);

/// Tallest text-block height of the mark, in lines.
const MARK_LINES: f32 = 12.0;

/// Largest mark size that fits the band's content, and its character advance.
fn mark_metrics(window: &Window, mobile: bool, content_width: Pixels) -> (Pixels, Pixels) {
    let cap = if mobile {
        MARK_SIZE * MOBILE_SCALE
    } else {
        MARK_SIZE
    };

    let available = content_width - px(2.0 * BAND_PADDING);
    let font_id = window.text_system().resolve_font(&font(theme::FONT_MONO));
    let unit_advance = window.text_system().layout_width(font_id, px(1.0), 'M');
    let fit = available / (MARK_COLUMNS * unit_advance);
    let size = px(fit.clamp(0.0, cap));
    let advance = window.text_system().layout_width(font_id, size, 'M');

    (size, advance)
}

/// The mark, cycling through the fonts.
fn mark(size: Pixels, line_height: Pixels) -> impl IntoElement {
    div().with_animation(
        "header-mark-font",
        Animation::new(MARK_SWAP_DURATION).repeat().with_steps(4),
        move |element, progress| {
            let (font, font_index) = if progress < 0.25 {
                (AsciiArt::Chiseled, 0)
            } else if progress < 0.5 {
                (AsciiArt::Bloody, 1)
            } else if progress < 0.75 {
                (AsciiArt::Rebel, 2)
            } else {
                (AsciiArt::Fraktur, 3)
            };
            let columns = u16::try_from(font.columns()).unwrap_or(u16::MAX);
            let scale = (MARK_COLUMNS / f32::from(columns)).min(1.0);

            element.child(
                ascii_art(font, font_index)
                    .text_size(size * scale)
                    .line_height(line_height * scale),
            )
        },
    )
}

/// The page's opening band: the XODIUM mark and its tagline.
pub(crate) fn header(window: &mut Window, content_width: Pixels) -> Div {
    let mobile = is_mobile(window);
    let (size, advance) = mark_metrics(window, mobile, content_width);
    let line_height = size * 1.15;
    let mark_width = advance * MARK_COLUMNS;
    let mark_height = line_height * MARK_LINES;

    let enter = TAGLINE_ENTER_HOLD + TAGLINE_ENTER_DURATION;
    let hold = TAGLINE_ENTER_HOLD.as_secs_f32() / enter.as_secs_f32();

    let band = div().flex().py(px(8.0)).px(px(BAND_PADDING));
    let band = if mobile {
        band.flex_col().items_start().pb(px(8.0 + BAND_GAP))
    } else {
        band.flex_wrap().items_center().gap(px(BAND_GAP))
    };

    band.child(
        div()
            .w(mark_width)
            .h(mark_height)
            .flex()
            .flex_col()
            .justify_center()
            .items_start()
            .text_size(size)
            .line_height(line_height)
            .text_color(theme::TERTIARY)
            .whitespace_nowrap()
            .flex_shrink_0()
            .child(mark(size, line_height)),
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
