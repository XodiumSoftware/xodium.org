//! Site footer: the closing band of the sheet.

use gpui::{
    App, CursorStyle, Div, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::components::ui::effect::{HoverEffect, HoverRegion, HoverTint};
use crate::components::ui::icon::Icon;
use crate::components::ui::icons::{buy_me_a_coffee, github};
use crate::motion::eased_hover_color;

use crate::app::is_mobile;

use crate::theme;

/// A single text link in the footer.
struct FooterLink {
    /// Destination URL.
    href: &'static str,
    /// Uppercase label displayed in the footer.
    label: &'static str,
}

/// A footer entry rendered as an icon instead of a text label.
struct FooterIconLink {
    /// Destination URL.
    href: &'static str,
    /// SVG payload for the link's icon.
    payload: &'static str,
    /// Width to render at, chosen so every icon has the same height.
    ///
    /// `Svg` renders at a width and keeps the payload's aspect ratio, so icons with
    /// different proportions need different widths to line up.
    width: f32,
}

/// Footer links, in reading order.
const FOOTER_LINKS: &[FooterLink] = &[
    FooterLink {
        href: "https://github.com/XodiumSoftware",
        label: "ABOUT",
    },
    FooterLink {
        href: "https://www.gnu.org/licenses/agpl-3.0.html",
        label: "LICENSING",
    },
    FooterLink {
        href: "mailto:info@xodium.org",
        label: "CONTACT",
    },
    FooterLink {
        href: "https://github.com/orgs/XodiumSoftware/people",
        label: "TEAM",
    },
];

/// Icon-only links closing the footer.
const FOOTER_ICON_LINKS: &[FooterIconLink] = &[
    FooterIconLink {
        href: "https://github.com/XodiumSoftware/xodium.org",
        payload: github::PAYLOAD,
        width: 12.9,
    },
    FooterIconLink {
        href: "https://buymeacoffee.com/illyrius",
        payload: buy_me_a_coffee::PAYLOAD,
        width: 9.2,
    },
];

/// Font size of a footer label.
const LABEL_SIZE: f32 = 10.4;

/// Vertical padding of the footer band.
const BAND_PADDING: f32 = 24.0;

/// Gap between footer entries.
const BAND_GAP: f32 = 8.0;

/// Gap between a separator dot and its entry.
const LINK_GAP: f32 = 8.0;

/// Footer scale applied on narrow viewports.
const MOBILE_SCALE: f32 = 0.8;

/// Blueprint footer: the site's closing line of links.
///
/// It grows to fill whatever height the bands above leave, so the sheet's side rules
/// always run to the bottom of the viewport on a short page.
pub(crate) fn footer(window: &mut Window, cx: &mut App) -> Div {
    let mobile = is_mobile(window);
    let scale = if mobile { MOBILE_SCALE } else { 1.0 };

    div()
        .flex()
        .flex_1()
        .flex_wrap()
        .items_center()
        .content_center()
        .justify_center()
        .gap(px(BAND_GAP * scale))
        .py(px(BAND_PADDING * scale))
        .text_size(px(LABEL_SIZE * scale))
        .text_color(theme::TERTIARY)
        .child("XODIUM™")
        .children(FOOTER_LINKS.iter().map(|link| {
            let row = div()
                .id(link.label)
                .flex()
                .items_center()
                .gap(px(LINK_GAP * scale))
                .on_click(move |_, _, cx| cx.open_url(link.href));

            if mobile {
                return row
                    .child(div().opacity(0.5).child("·"))
                    .child(
                        div()
                            .underline()
                            .text_color(theme::TERTIARY)
                            .child(link.label),
                    )
                    .into_any_element();
            }

            let hover = HoverEffect {
                id: format!("footer-link-{}", link.label).into(),
                region: row,
                pointer: Some(CursorStyle::PointingHand),
                border: HoverTint::none(),
                background: HoverTint::none(),
            }
            .build_region(window, cx);

            let color = eased_hover_color(
                format!("footer-link-tint-{}", link.label),
                hover.hovered,
                theme::TERTIARY.into(),
                theme::PRIMARY.into(),
                window,
                cx,
            );

            hover
                .region
                .child(div().opacity(0.5).child("·"))
                .child(div().underline().text_color(color).child(link.label))
                .into_any_element()
        }))
        .children(FOOTER_ICON_LINKS.iter().enumerate().map(|(index, link)| {
            let row = div()
                .id(("footer-icon", index))
                .flex()
                .items_center()
                .gap(px(LINK_GAP * scale))
                .on_click(move |_, _, cx| cx.open_url(link.href));

            if mobile {
                return row
                    .child(div().opacity(0.5).child("·"))
                    .child(
                        Icon::new(format!("footer-icon-{index}"), link.payload)
                            .size(px(link.width * scale))
                            .text_color(theme::TERTIARY)
                            .flex_shrink_0(),
                    )
                    .into_any_element();
            }

            let hover: HoverRegion = HoverEffect {
                id: format!("footer-icon-{index}").into(),
                region: row,
                pointer: Some(CursorStyle::PointingHand),
                border: HoverTint::none(),
                background: HoverTint::none(),
            }
            .build_region(window, cx);

            let icon = Icon::new(format!("footer-icon-{index}"), link.payload)
                .size(px(link.width * scale))
                .on_hover_color(
                    format!("footer-icon-tint-{index}"),
                    hover.hovered,
                    theme::TERTIARY.into(),
                    theme::PRIMARY.into(),
                    window,
                    cx,
                )
                .flex_shrink_0();

            hover
                .region
                .child(div().opacity(0.5).child("·"))
                .child(icon)
                .into_any_element()
        }))
}
