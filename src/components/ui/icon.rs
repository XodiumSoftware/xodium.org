//! Icons that tint on hover.

use gpui::{
    App, ElementId, Hsla, InteractiveElement, IntoElement, Stateful, StyleRefinement, Styled,
    Window, svg,
};

use crate::components::ui::effects::tint_transition::icon_tint;

/// How an icon eases toward its hover colour.
pub(crate) struct HoverColor {
    /// Element id the eased values are keyed to.
    pub(crate) id: ElementId,
    /// Whether the region is currently hovered.
    pub(crate) hovered: bool,
    /// Opacity while at rest.
    pub(crate) rest_opacity: f32,
    /// Colour while at rest.
    pub(crate) rest: Hsla,
    /// Colour while hovered.
    pub(crate) tint: Hsla,
}

/// An icon that can ease to a colour while its region is hovered.
///
/// Wraps an icon payload so callers chain the usual `Styled` setters, such as
/// `.size(..)` and `.text_color(..)`, followed by `.on_hover_color(..)`.
pub(crate) struct Icon {
    /// The underlying icon element.
    element: Stateful<gpui::Svg>,
    /// Eased colour and opacity sampled from the hover state, when set.
    hover: Option<(Hsla, f32)>,
}

impl Icon {
    /// Wraps a raw SVG payload as an icon registered under `id`.
    pub(crate) fn new(id: impl Into<ElementId>, data: &'static str) -> Self {
        Self {
            element: svg().data(data.as_bytes()).id(id),
            hover: None,
        }
    }

    /// Eases the icon toward its hover colour as `hover` changes.
    pub(crate) fn on_hover_color(
        mut self,
        hover: HoverColor,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let (color, opacity) = icon_tint(
            hover.id,
            hover.hovered,
            hover.rest,
            hover.rest_opacity,
            hover.tint,
            window,
            cx,
        );

        self.hover = Some((color, opacity));
        self
    }
}

impl Styled for Icon {
    fn style(&mut self) -> &mut StyleRefinement {
        self.element.style()
    }
}

impl IntoElement for Icon {
    type Element = Stateful<gpui::Svg>;

    fn into_element(self) -> Self::Element {
        match self.hover {
            Some((color, opacity)) => self.element.text_color(color).opacity(opacity),
            None => self.element,
        }
    }
}
