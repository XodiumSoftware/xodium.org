//! Hover tint an icon takes while its enclosing group is entered.

use gpui::{CursorStyle, InteractiveElement, Rgba, Stateful, Styled, Svg, px};

use crate::theme;

/// Tints `icon` while the group named `group` is hovered.
pub(crate) fn hover_group(
    group: &'static str,
    icon: Stateful<Svg>,
    width: f32,
    rest: Rgba,
    rest_opacity: f32,
) -> Stateful<Svg> {
    icon.w(px(width))
        .flex_shrink_0()
        .text_color(rest)
        .opacity(rest_opacity)
        .cursor(CursorStyle::PointingHand)
        .group_hover(group, |style| style.opacity(1.0).text_color(theme::PRIMARY))
}
