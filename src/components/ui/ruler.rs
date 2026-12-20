//! Graduations along the page margins.

use gpui::{
    App, Bounds, Div, Hsla, ParentElement, Pixels, Styled, TextAlign, TextRun, Window, canvas, div,
    fill, font, point, px, size,
};

use crate::theme;

/// Distance between neighbouring minor ticks, in pixels.
const TICK_STEP: f32 = 8.0;

/// Length of a minor tick, in pixels.
const MINOR_TICK: f32 = 3.0;

/// Length of the tick that closes a five-step group, in pixels.
const MID_TICK: f32 = 6.0;

/// Length of a major tick, in pixels.
const MAJOR_TICK: f32 = 10.0;

/// Number of steps between major ticks.
const MAJOR_EVERY: usize = 10;

/// Number of steps between mid ticks.
const MID_EVERY: usize = 5;

/// Number of steps between labels.
const LABEL_EVERY: usize = 20;

/// Gap between a major tick and its label, in pixels.
const LABEL_GAP: f32 = 4.0;

/// Font size of a label, in pixels.
const LABEL_SIZE: f32 = 8.0;

/// Smallest gutter that fits the labels, in pixels.
const LABEL_INSET: f32 = 44.0;

/// Margin scale drawn along both page rules.
pub(crate) fn ruler(inset: Pixels) -> Div {
    div().absolute().top_0().left_0().size_full().child(
        canvas(
            |bounds, _, _| bounds,
            move |bounds, _, window, cx| paint(bounds, inset, window, cx),
        )
        .size_full(),
    )
}

/// Paints the ticks and labels into the gutters.
fn paint(bounds: Bounds<Pixels>, inset: Pixels, window: &mut Window, cx: &mut App) {
    let left = bounds.origin.x + inset;
    let right = bounds.right() - inset;
    let label_font = font(theme::FONT_MONO);
    let line_height = px(LABEL_SIZE * 1.2);
    let labelled = inset >= px(LABEL_INSET);

    let mut index = 0_usize;
    let mut y = bounds.origin.y;
    while y < bounds.bottom() {
        let (length, color) = if index.is_multiple_of(MAJOR_EVERY) {
            (
                MAJOR_TICK,
                Hsla {
                    a: 0.75,
                    ..theme::RULE.into()
                },
            )
        } else if index.is_multiple_of(MID_EVERY) {
            (
                MID_TICK,
                Hsla {
                    a: 0.95,
                    ..theme::HATCH.into()
                },
            )
        } else {
            (
                MINOR_TICK,
                Hsla {
                    a: 0.7,
                    ..theme::HATCH.into()
                },
            )
        };

        let tick = |x: Pixels| Bounds {
            origin: point(x, y),
            size: size(px(length), px(1.0)),
        };
        window.paint_quad(fill(tick(left - px(length)), color));
        window.paint_quad(fill(tick(right), color));

        if labelled && index > 0 && index.is_multiple_of(LABEL_EVERY) {
            let label = format!("{index:02}");
            let run = TextRun {
                len: label.len(),
                font: label_font.clone(),
                color: Hsla {
                    a: 0.6,
                    ..theme::TERTIARY.into()
                },
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let shaped =
                window
                    .text_system()
                    .shape_line(label.into(), px(LABEL_SIZE), &[run], None);
            let label_y = y - line_height / 2.0;
            let left_x = left - px(MAJOR_TICK + LABEL_GAP) - shaped.width();
            shaped
                .paint(
                    point(left_x, label_y),
                    line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                )
                .ok();
            let right_x = right + px(MAJOR_TICK + LABEL_GAP);
            shaped
                .paint(
                    point(right_x, label_y),
                    line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                )
                .ok();
        }

        index += 1;
        y += px(TICK_STEP);
    }
}
