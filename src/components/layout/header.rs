//! The page's opening band.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, Div, Entity, InteractiveElement, ParentElement, Pixels,
    StatefulInteractiveElement, Styled, Task, Window, div, font, px,
};
use web_time::Instant;

use crate::components::ui::ascii_art::{AsciiArt, MARK_COLUMNS, ascii_art, reveal_duration};

use crate::app::is_mobile;

use crate::motion::ease_out_cubic;
use crate::theme;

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

/// How long each font stays on screen.
const FONT_HOLD: Duration = Duration::from_secs(5);

/// How many fonts the mark cycles through.
const FONT_COUNT: usize = 4;

/// Tallest text-block height of the mark, in lines.
const MARK_LINES: f32 = 12.0;

/// Timing state for the mark's font cycle.
struct MarkCycle {
    /// Font currently shown.
    font_index: usize,
    /// Whether the pointer is over the mark.
    hovered: bool,
    /// When the current font started.
    started: Instant,
    /// Time spent paused during the current font.
    paused: Duration,
    /// When the current pause began.
    paused_at: Option<Instant>,
    /// Whether a swap timer is waiting.
    timer_pending: bool,
    /// Counter used to ignore timers from before a hover.
    generation: u64,
    /// The pending swap timer.
    task: Option<Task<()>>,
}

/// Largest mark size that fits the band's content, and its character advance.
#[derive(Clone, Copy)]
struct MarkMetrics {
    /// Whether the metrics were measured for a narrow viewport.
    mobile: bool,
    /// Content width the metrics were measured for.
    content_width: Pixels,
    /// Mark font size.
    size: Pixels,
    /// Character advance at `size`.
    advance: Pixels,
}

impl MarkMetrics {
    /// Measures the mark for a content width.
    fn measure(window: &Window, mobile: bool, content_width: Pixels) -> Self {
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

        Self {
            mobile,
            content_width,
            size,
            advance,
        }
    }
}

/// Mark metrics for the current content width, measured when it changes.
fn mark_metrics(
    window: &mut Window,
    cx: &mut App,
    mobile: bool,
    content_width: Pixels,
) -> (Pixels, Pixels) {
    let state = window.use_keyed_state("header-mark-metrics", cx, |window, _| {
        MarkMetrics::measure(window, mobile, content_width)
    });

    let metrics = *state.read(cx);
    if metrics.mobile == mobile && metrics.content_width == content_width {
        return (metrics.size, metrics.advance);
    }

    let metrics = MarkMetrics::measure(window, mobile, content_width);
    state.update(cx, |state, _| *state = metrics);
    (metrics.size, metrics.advance)
}

/// The font shown at a step in the cycle.
fn font_at(index: usize) -> AsciiArt {
    match index % FONT_COUNT {
        0 => AsciiArt::Rebel,
        1 => AsciiArt::FrakturLower,
        2 => AsciiArt::Larry3d,
        _ => AsciiArt::Fraktur,
    }
}

/// Schedules the next font swap unless the mark is hovered.
fn schedule_swap(window: &mut Window, cx: &mut App, cycle: &Entity<MarkCycle>) {
    let remaining = {
        let cycle = cycle.read(cx);
        if cycle.hovered {
            return;
        }

        let now = Instant::now();
        let elapsed = now
            .saturating_duration_since(cycle.started)
            .saturating_sub(cycle.paused);
        FONT_HOLD.saturating_sub(elapsed)
    };

    let generation = cycle.update(cx, |cycle, _| {
        cycle.generation = cycle.generation.wrapping_add(1);
        cycle.timer_pending = true;
        cycle.generation
    });

    let task = window.spawn(cx, {
        let cycle = cycle.clone();
        async move |cx| {
            cx.background_executor().timer(remaining).await;
            cx.update(|_, cx| {
                cycle.update(cx, |cycle, cx| {
                    if cycle.generation != generation || cycle.hovered {
                        return;
                    }

                    cycle.timer_pending = false;
                    cycle.font_index = (cycle.font_index + 1) % FONT_COUNT;
                    cycle.started = Instant::now();
                    cycle.paused = Duration::ZERO;
                    cycle.paused_at = None;
                    cx.notify();
                });
            })
            .ok();
        }
    });

    cycle.update(cx, |cycle, _| cycle.task = Some(task));
}

/// The mark panel with its hover pause behavior.
fn mark(
    cycle: &Entity<MarkCycle>,
    font: AsciiArt,
    elapsed: Duration,
    size: Pixels,
    line_height: Pixels,
    mark_width: Pixels,
    mark_height: Pixels,
) -> Div {
    let columns = u16::try_from(font.columns()).unwrap_or(u16::MAX);
    let scale = (MARK_COLUMNS / f32::from(columns)).min(1.0);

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
        .child(
            ascii_art(font, elapsed)
                .id("header-mark")
                .on_hover({
                    let cycle = cycle.clone();
                    move |hovered, _, cx| {
                        if cx.reduce_motion() {
                            return;
                        }

                        let now = Instant::now();
                        cycle.update(cx, |cycle, cx| {
                            if cycle.hovered == *hovered {
                                return;
                            }

                            cycle.hovered = *hovered;
                            if *hovered {
                                cycle.paused_at = Some(now);
                                cycle.timer_pending = false;
                                cycle.generation = cycle.generation.wrapping_add(1);
                                cycle.task = None;
                            } else if let Some(paused_at) = cycle.paused_at.take() {
                                cycle.paused += now.saturating_duration_since(paused_at);
                            }

                            cx.notify();
                        });
                    }
                })
                .text_size(size * scale)
                .line_height(line_height * scale),
        )
}

/// The page's opening band: the XODIUM mark and its tagline.
pub(crate) fn header(window: &mut Window, cx: &mut App, content_width: Pixels) -> Div {
    let mobile = is_mobile(window);
    let (size, advance) = mark_metrics(window, cx, mobile, content_width);
    let line_height = size * 1.15;
    let mark_width = advance * MARK_COLUMNS;
    let mark_height = line_height * MARK_LINES;

    let cycle = window.use_keyed_state("header-mark-cycle", cx, |_, _| MarkCycle {
        font_index: 0,
        hovered: false,
        started: Instant::now(),
        paused: Duration::ZERO,
        paused_at: None,
        timer_pending: false,
        generation: 0,
        task: None,
    });

    let reduced_motion = cx.reduce_motion();
    let (font_index, hovered, elapsed, timer_pending) = if reduced_motion {
        (0, false, reveal_duration(), false)
    } else {
        let cycle = cycle.read(cx);
        let now = Instant::now();
        let elapsed = match cycle.paused_at {
            Some(paused_at) => paused_at
                .saturating_duration_since(cycle.started)
                .saturating_sub(cycle.paused),
            None => now
                .saturating_duration_since(cycle.started)
                .saturating_sub(cycle.paused),
        };
        (
            cycle.font_index,
            cycle.hovered,
            elapsed,
            cycle.timer_pending,
        )
    };

    if !reduced_motion {
        if !hovered && !timer_pending {
            schedule_swap(window, cx, &cycle);
        }
        if !hovered && elapsed < reveal_duration() {
            window.request_animation_frame();
        }
    }

    let font = font_at(font_index);

    let enter = TAGLINE_ENTER_HOLD + TAGLINE_ENTER_DURATION;
    let hold = TAGLINE_ENTER_HOLD.as_secs_f32() / enter.as_secs_f32();

    let band = div().flex().py(px(8.0)).px(px(BAND_PADDING));
    let band = if mobile {
        band.flex_col().items_start().pb(px(8.0 + BAND_GAP))
    } else {
        band.flex_wrap().items_center().gap(px(BAND_GAP))
    };

    band.child(mark(
        &cycle,
        font,
        elapsed,
        size,
        line_height,
        mark_width,
        mark_height,
    ))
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
