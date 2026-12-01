//! Root view: the sheet bands, ported from the Leptos layout.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels,
    Render, ScrollEvent, Styled, Window, div, ease_out_quint, px,
};

use crate::components::layout::{
    footer::footer, header::header, hero::hero, subprojects::subprojects,
};
use crate::theme;

/// Time a wheel scroll takes to settle on its new offset.
const SCROLL_DURATION: Duration = Duration::from_millis(180);

/// Height assumed for one line of a keyboard-driven line scroll.
const SCROLL_LINE_HEIGHT: f32 = 16.0;

/// Widest the page column grows before it stops and centres.
const COLUMN_MAX_WIDTH: f32 = 1024.0;

/// Smallest gap kept between the page column and the viewport edge.
const FRAME_INSET: f32 = 18.0;

/// Root view hosting the page bands.
///
/// The page scrolls itself rather than relying on overflow scrolling: the wheel only
/// moves a target offset, and each frame eases toward it, so notched wheels glide
/// instead of jumping.
pub(crate) struct App {
    /// Offset the page is drawn at, in pixels from the top of the content.
    offset: Pixels,
    /// Offset the wheel is asking for.
    target: Pixels,
    /// Height of the viewport, updated during layout.
    viewport_height: Pixels,
    /// Height of the scrolling content, updated during layout.
    content_height: Rc<Cell<Pixels>>,
}

impl App {
    /// Creates the root view with the page at the top.
    pub(crate) fn new() -> Self {
        Self {
            offset: px(0.0),
            target: px(0.0),
            viewport_height: px(0.0),
            content_height: Rc::new(Cell::new(px(0.0))),
        }
    }

    /// Highest offset the content allows, in pixels from the top.
    fn max_offset(&self) -> Pixels {
        (self.content_height.get() - self.viewport_height).max(px(0.0))
    }
}

fn clamp_offset(offset: Pixels, max_offset: Pixels) -> Pixels {
    offset.clamp(-max_offset, px(0.0))
}

/// Draws a rule above a band, separating it from the one before.
fn banded(band: impl IntoElement) -> Div {
    div()
        .border_t(px(1.0))
        .border_color(theme::RULE)
        .child(band)
}

impl Render for App {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.viewport_height = window.viewport_size().height;
        self.target = clamp_offset(self.target, self.max_offset());

        let available = window.viewport_size().width;
        let inset = ((available - px(COLUMN_MAX_WIDTH)) / 2.0).max(px(FRAME_INSET));

        let from = self.offset;
        let target = self.target;
        let content_height = self.content_height.clone();

        div()
            .on_children_prepainted(move |bounds, _, _cx| {
                if let Some(bounds) = bounds.first() {
                    content_height.set(bounds.size.height);
                }
            })
            .id("page")
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(theme::BASE)
            .text_color(theme::SECONDARY)
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                let delta = event.delta.pixel_delta(px(SCROLL_LINE_HEIGHT)).y;
                let max = this.max_offset();
                this.offset = clamp_offset(this.target, max);
                this.target = clamp_offset(this.target + delta, max);
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .absolute()
                    .top(px(0.0))
                    .left(inset)
                    .right(inset)
                    .border_l(px(1.0))
                    .border_r(px(1.0))
                    .border_color(theme::RULE)
                    .child(header(window, cx))
                    .child(banded(hero(window, cx)))
                    .child(banded(subprojects()))
                    .child(banded(footer()))
                    .with_animation(
                        "page-scroll",
                        Animation::new(SCROLL_DURATION).with_easing(ease_out_quint()),
                        move |this, progress| this.top(from + (target - from) * progress),
                    ),
            )
    }
}
