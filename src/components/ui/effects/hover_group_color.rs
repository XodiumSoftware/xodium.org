//! Eased tint an icon takes while its enclosing region is hovered.

use gpui::{ElementId, Hsla, Styled, Window, px};
use gpui_base::motion::{Transition, transition};

use crate::components::ui::effects::easing;

/// Samples an icon's colour and opacity as `region`'s hover target eases.
///
/// `Svg` inherits neither property from its parent, so the caller paints both on
/// `icon` itself. `hovered` is the region's shared hover flag.
pub(crate) fn icon_tint(
    id: impl Into<ElementId>,
    hovered: bool,
    rest: Hsla,
    rest_opacity: f32,
    tint: Hsla,
    window: &mut Window,
    cx: &mut gpui::App,
) -> (Hsla, f32) {
    let id = id.into();
    let target = if hovered {
        (tint, 1.0)
    } else {
        (rest, rest_opacity)
    };
    let curve = if hovered {
        easing::ease_out()
    } else {
        easing::ease_in()
    };

    let color: Hsla = transition(
        ElementId::NamedChild(id.clone().into(), "color".into()),
        target.0,
        Transition::new(easing::ease_out_duration()).easing(curve.clone()),
        window,
        cx,
    );
    let opacity: f32 = transition(
        ElementId::NamedChild(id.into(), "opacity".into()),
        target.1,
        Transition::new(easing::ease_out_duration()).easing(curve),
        window,
        cx,
    );

    (color, opacity)
}

/// Sizes `icon` for the header row without touching its colour or opacity.
///
/// Pins both axes: `Svg` paints at its laid-out size, and a zero in either axis
/// makes the renderer drop the icon.
pub(crate) fn sized_icon<S: Styled>(icon: S, width: f32) -> S {
    icon.w(px(width)).h(px(width)).flex_shrink_0()
}
