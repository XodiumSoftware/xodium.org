//! Eased colour driven by whether a pointer is over a region.

use gpui::prelude::FluentBuilder;
use gpui::{
    App, CursorStyle, Div, ElementId, Hsla, InteractiveElement, MouseMoveEvent, Pixels, Point,
    Stateful, StatefulInteractiveElement, Styled, Window,
};
use gpui_base::motion::{Transition, transition};

use crate::components::ui::effects::easing;

/// Pointer state of the region an effect belongs to.
#[derive(Clone, Copy)]
struct Hovered {
    /// Set by the region's hover handler.
    flag: bool,
    /// Last pointer position inside the region, in window coordinates.
    pointer: Option<Point<Pixels>>,
}

/// What a hovered region reports back to its builder.
pub(crate) struct HoverRegion {
    /// Colour the region's tint is easing toward this frame.
    pub(crate) color: Hsla,
    /// Whether the pointer is currently over the region.
    pub(crate) hovered: bool,
    /// Last pointer position inside the region, in window coordinates.
    pub(crate) pointer: Option<Point<Pixels>>,
    /// The region, with its cursor and hover handler attached.
    pub(crate) region: Stateful<Div>,
}

/// Wires hover state onto `region` and samples the colour it eases toward.
///
/// The returned colour is the target sampled for this frame; the caller decides
/// which side or sides of `region` to paint it on, and may pass `hovered` on so
/// nested content shares the same flag.
pub(crate) fn hover_color(
    id: impl Into<ElementId>,
    region: Stateful<Div>,
    pointer: Option<CursorStyle>,
    rest: Hsla,
    tint: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> HoverRegion {
    let id = id.into();

    let hovered = window.use_keyed_state(
        ElementId::NamedChild(id.clone().into(), "hovered".into()),
        cx,
        |_, _| Hovered {
            flag: false,
            pointer: None,
        },
    );

    let state = *hovered.read(cx);
    let is_hovered = state.flag;
    let curve = if is_hovered {
        easing::ease_out()
    } else {
        easing::ease_in()
    };
    let color: Hsla = transition(
        ElementId::NamedChild(id.into(), "tint".into()),
        if is_hovered { tint } else { rest },
        Transition::new(easing::ease_out_duration()).easing(curve),
        window,
        cx,
    );

    let region = region
        .when_some(pointer, Styled::cursor)
        .on_hover({
            let hovered = hovered.clone();
            move |state, _, cx| {
                hovered.update(cx, |hovered, cx| {
                    hovered.flag = *state;
                    cx.notify();
                });
            }
        })
        .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
            hovered.update(cx, |hovered, cx| {
                hovered.pointer = Some(event.position);
                cx.notify();
            });
        });

    HoverRegion {
        color,
        hovered: is_hovered,
        pointer: state.pointer,
        region,
    }
}
