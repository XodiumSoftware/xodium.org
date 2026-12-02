//! Eased colour driven by whether a pointer is over a region.

use gpui::prelude::FluentBuilder;
use gpui::{
    App, CursorStyle, Div, ElementId, Hsla, Stateful, StatefulInteractiveElement, Styled, Window,
};
use gpui_base::motion::{Transition, transition};

use crate::components::ui::effects::easing;

/// Whether the region an effect belongs to is under the pointer.
struct Hovered {
    /// Set by the region's hover handler.
    flag: bool,
}

/// Wires hover state onto `region` and samples the colour it eases toward.
///
/// The returned colour is the target sampled for this frame; the caller decides
/// which side or sides of `region` to paint it on. Returned alongside is `region`
/// with its cursor and hover handler attached.
pub(crate) fn hover_color(
    id: impl Into<ElementId>,
    region: Stateful<Div>,
    pointer: Option<CursorStyle>,
    rest: Hsla,
    tint: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> (Hsla, Stateful<Div>) {
    let id = id.into();

    let hovered = window.use_keyed_state(
        ElementId::NamedChild(id.clone().into(), "hovered".into()),
        cx,
        |_, _| Hovered { flag: false },
    );

    let is_hovered = hovered.read(cx).flag;
    let color: Hsla = transition(
        ElementId::NamedChild(id.into(), "tint".into()),
        if is_hovered { tint } else { rest },
        Transition::new(easing::ease_out_duration()).easing(easing::ease_out()),
        window,
        cx,
    );

    let region = region
        .when_some(pointer, Styled::cursor)
        .on_hover(move |is_hovered, _, cx| {
            hovered.update(cx, |hovered, cx| {
                hovered.flag = *is_hovered;
                cx.notify();
            });
        });

    (color, region)
}
