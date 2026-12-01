//! Root view: the sheet bands, ported from the Leptos layout.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, rgb};

use crate::components::layout::{
    footer::footer, header::header, hero::hero, subprojects::subprojects,
};

/// Background the page is painted with.
const SHEET_COLOR: u32 = 0x30_30_30;

/// Root view hosting the page bands.
pub(crate) struct App;

impl Render for App {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(SHEET_COLOR))
            .child(header())
            .child(hero())
            .child(subprojects())
            .child(footer())
    }
}
