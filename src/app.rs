//! Root view: the sheet bands, ported from the Leptos layout.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, InteractiveElement, IntoElement, ParentElement, Pixels,
    Render, ScrollEvent, Styled, Window, div, ease_out_quint, px, rgb,
};

use crate::components::layout::{
    footer::footer, header::header, hero::hero, subprojects::subprojects,
};

/// Background the page is painted with.
const SHEET_COLOR: u32 = 0x30_30_30;

/// Time a wheel scroll takes to settle on its new offset.
const SCROLL_DURATION: Duration = Duration::from_millis(180);

/// Height assumed for one line of a keyboard-driven line scroll.
const SCROLL_LINE_HEIGHT: f32 = 16.0;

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

impl Render for App {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.viewport_height = window.viewport_size().height;
        self.target = clamp_offset(self.target, self.max_offset());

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
            .bg(rgb(SHEET_COLOR))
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
                    .left(px(0.0))
                    .right(px(0.0))
                    .child(header())
                    .child(hero())
                    .child(subprojects())
                    .child(footer())
                    .with_animation(
                        "page-scroll",
                        Animation::new(SCROLL_DURATION).with_easing(ease_out_quint()),
                        move |this, progress| this.top(from + (target - from) * progress),
                    ),
            )
    }
}
