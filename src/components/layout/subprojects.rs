//! Subprojects band below the hero.

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, CursorStyle, Div, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::components::ui::effect::{Effect, HoverRegion, HoverTint};
use crate::components::ui::icons::arrow_ne_right::arrow_ne_right;

use crate::app::is_mobile;

use crate::theme;

/// A single card in the subprojects band.
#[derive(Clone)]
pub(crate) struct SubprojectItem {
    /// Card heading.
    pub title: &'static str,
    /// Short description shown beneath the heading.
    pub desc: &'static str,
    /// Destination URL.
    pub href: &'static str,
}

/// Cards rendered by the band, in reading order.
const SUBPROJECT_ITEMS: &[SubprojectItem] = &[
    SubprojectItem {
        title: "MINE-IN-ABYSS",
        desc: "The recreation of 'Made In Abyss' into Minecraft.",
        href: "https://github.com/XodiumSoftware/mine-in-abyss",
    },
    SubprojectItem {
        title: "MSI-COOLERBOOST",
        desc: "Noctalia bar widget for MSI laptop fan boost.",
        href: "https://github.com/XodiumSoftware/msi-coolerboost",
    },
    SubprojectItem {
        title: "PUMPKINPLUS",
        desc: "Minecraft Pumpkin plugin that enhances the base gameplay.",
        href: "https://github.com/XodiumSoftware/pumpkinplus",
    },
];

/// Least height the band takes, before its content grows it.
const BAND_MIN_HEIGHT: f32 = 96.0;

/// Size of the arrow beside a card's title.
const ARROW_SIZE: f32 = 11.0;

/// Opacity of the arrow while its card is not hovered.
const ARROW_OPACITY: f32 = 0.7;

/// Subproject cards below the hero.
pub(crate) fn subprojects(window: &mut Window, cx: &mut App) -> Div {
    let mobile = is_mobile(window);

    let band = div().min_h(px(BAND_MIN_HEIGHT)).flex();
    let band = if mobile { band.flex_col() } else { band };

    band.children(SUBPROJECT_ITEMS.iter().enumerate().map(|(index, item)| {
        let card = div()
            .id(("subproject", index))
            .when(index > 0, |this| {
                if mobile {
                    this.border_t(px(1.0)).border_color(theme::RULE)
                } else {
                    this.border_l(px(1.0)).border_color(theme::RULE)
                }
            })
            .when(!mobile, Styled::flex_1)
            .min_w_0()
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(8.0))
            .px(px(24.0))
            .py(px(16.0))
            .on_click(move |_, _, cx| cx.open_url(item.href));

        let title_row = |arrow: AnyElement| {
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(item.title),
                )
                .child(arrow)
        };

        let desc = div()
            .min_w_0()
            .text_size(px(12.0))
            .text_color(theme::TERTIARY)
            .whitespace_normal()
            .child(item.desc);

        let id = format!("subproject-arrow-{index}");

        if mobile {
            let arrow = arrow_ne_right(id)
                .size(px(ARROW_SIZE))
                .text_color(theme::SECONDARY)
                .opacity(ARROW_OPACITY)
                .flex_shrink_0()
                .into_any_element();

            return card.child(title_row(arrow)).child(desc).into_any_element();
        }

        let hover: HoverRegion = Effect::new(Effect::Hover {
            id: format!("subproject-{index}").into(),
            region: card,
            pointer: Some(CursorStyle::PointingHand),
            border: HoverTint::none(),
            background: HoverTint::new(gpui::transparent_black(), theme::HOVER_FILL),
        })
        .build_region(window, cx);

        let arrow = arrow_ne_right(id.clone())
            .size(px(ARROW_SIZE))
            .on_hover_color(
                id,
                hover.hovered,
                theme::SECONDARY.into(),
                theme::PRIMARY.into(),
                window,
                cx,
            )
            .opacity(ARROW_OPACITY)
            .flex_shrink_0()
            .into_any_element();

        hover
            .region
            .bg(hover.background)
            .overflow_hidden()
            .child(
                Effect::new(Effect::Spotlight {
                    pointer: hover.pointer,
                    hovered: hover.hovered,
                })
                .build(),
            )
            .child(title_row(arrow))
            .child(desc)
            .into_any_element()
    }))
}
