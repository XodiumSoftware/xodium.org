//! Subprojects band below the hero.

use gpui::prelude::FluentBuilder;
use gpui::{App, Div, InteractiveElement, ParentElement, Styled, Window, div, px};

use crate::components::ui::effects::hover_color::{HoverRegion, HoverTint, hover_color};
use crate::components::ui::effects::spotlight::spotlight;
use crate::components::ui::effects::tint_transition::icon_tint;
use crate::components::ui::icon::sized_icon;
use crate::components::ui::icons::arrow_ne_right::arrow_ne_right;
use crate::components::ui::navigation::{link_cursor, navigate};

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

/// Equal-width subproject cards, below the hero.
pub(crate) fn subprojects(window: &mut Window, cx: &mut App) -> Div {
    div()
        .min_h(px(BAND_MIN_HEIGHT))
        .flex()
        .children(SUBPROJECT_ITEMS.iter().enumerate().map(|(index, item)| {
            let card = navigate(
                div()
                    .id(("subproject", index))
                    .when(index > 0, |this| {
                        this.border_l(px(1.0)).border_color(theme::RULE)
                    })
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(px(8.0))
                    .px(px(24.0))
                    .py(px(16.0)),
                item.href,
            );

            let hover: HoverRegion = hover_color(
                format!("subproject-{index}"),
                card,
                link_cursor(true),
                HoverTint::none(),
                HoverTint::new(gpui::transparent_black(), theme::HOVER_FILL),
                window,
                cx,
            );

            let arrow = sized_icon(
                arrow_ne_right(("subproject-arrow", index), ARROW_SIZE, theme::SECONDARY),
                ARROW_SIZE,
            );
            let (color, opacity) = icon_tint(
                format!("subproject-arrow-{index}"),
                hover.hovered,
                theme::SECONDARY.into(),
                ARROW_OPACITY,
                theme::PRIMARY.into(),
                window,
                cx,
            );

            hover
                .region
                .bg(hover.background)
                .overflow_hidden()
                .child(spotlight(hover.pointer, hover.hovered))
                .child(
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
                        .child(arrow.text_color(color).opacity(opacity)),
                )
                .child(
                    div()
                        .min_w_0()
                        .text_size(px(12.0))
                        .text_color(theme::TERTIARY)
                        .whitespace_normal()
                        .child(item.desc),
                )
        }))
}
