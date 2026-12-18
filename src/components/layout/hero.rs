//! Hero band: the focal region of the sheet.

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, CursorStyle, Div, InteractiveElement, IntoElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::components::ui::effect::{Effect, HoverTint};
use crate::components::ui::hatch::Hatch;
use crate::components::ui::icon::Icon;
use crate::components::ui::icons::arrow_ne_right::arrow_ne_right;
use crate::components::ui::icons::arrow_right::arrow_right;
use crate::components::ui::icons::branch::branch;
use crate::components::ui::icons::cadiotheka::cadiotheka;
use crate::components::ui::icons::creators::creators;
use crate::components::ui::icons::ghost::ghost;
use crate::components::ui::icons::history::history;
use crate::components::ui::icons::hub::hub;
use crate::components::ui::icons::inspect::inspect;
use crate::components::ui::icons::speed::speed;

use crate::app::is_mobile;

use crate::theme;

/// Size of a tile's glyph.
const TILE_ICON_SIZE: f32 = 14.0;

/// Corner radius of the rounded pair on a feature tile.
const TILE_RADIUS: f32 = 16.0;

/// Size of the arrow beside a half's name.
const TITLE_ARROW_SIZE: f32 = 11.0;

/// Opacity of a half whose project is not yet announced.
const UNANNOUNCED_OPACITY: f32 = 0.6;

/// Which diagonal pair of corners each tile rounds, by index.
///
/// `true` rounds top-left and bottom-right; `false` rounds top-right and bottom-left.
/// The sequence repeats so neighbouring tiles never share a pair.
const TILE_SHAPES: [bool; 7] = [false, true, false, true, false, true, false];

/// Rounds the diagonal pair belonging to `index`.
fn round_tile(tile: Div, index: usize) -> Div {
    if TILE_SHAPES[index % TILE_SHAPES.len()] {
        tile.rounded_tl(px(TILE_RADIUS)).rounded_br(px(TILE_RADIUS))
    } else {
        tile.rounded_tr(px(TILE_RADIUS)).rounded_bl(px(TILE_RADIUS))
    }
}

/// Size of a half's project mark.
const MARK_SIZE: f32 = 40.0;

/// A feature tile inside a project half.
struct Feature {
    /// Tile heading.
    title: &'static str,
    /// Short supporting text.
    body: &'static str,
    /// Glyph drawn before the heading.
    icon: fn() -> Icon,
}

/// A half's heading row.
struct HalfHeader {
    /// Project mark drawn beside the name.
    mark: Option<fn() -> Icon>,
    /// Project name.
    title: &'static str,
    /// Year the project was established.
    established: &'static str,
    /// One line of description.
    description: &'static str,
}

/// Cadiotheka's tiles, in reading order.
const CADIOTHEKA_FEATURES: &[Feature] = &[
    Feature {
        title: "ONE HUB, EVERY TOOL",
        body: "Browse, publish and track CAD models without leaving the browser.",
        icon: hub,
    },
    Feature {
        title: "OPEN SOURCE",
        body: "Read every line, and be part of it by contributing.",
        icon: branch,
    },
    Feature {
        title: "VERSIONED PARTS",
        body: "Every revision kept.",
        icon: history,
    },
    Feature {
        title: "BUILT FOR CREATORS",
        body: "Attribution, downloads and collaborators come with the upload.",
        icon: creators,
    },
    Feature {
        title: "FAST BY DESIGN",
        body: "Compiled to WASM, no install, just a browser.",
        icon: speed,
    },
    Feature {
        title: "INSPECT BEFORE YOU DOWNLOAD",
        body: "Every model opens in a built-in 3D viewer, no CAD software needed.",
        icon: inspect,
    },
    Feature {
        title: "STOP READING. START BUILDING",
        body: "The whole hub is a click away.",
        icon: arrow_right,
    },
];

/// Cadiotheka's heading row.
const CADIOTHEKA_HEADER: HalfHeader = HalfHeader {
    mark: Some(cadiotheka),
    title: "CADIOTHEKA",
    established: "EST 2026",
    description: "The open hub for CAD creators.",
};

/// The unannounced project's heading row.
const COMING_SOON_HEADER: HalfHeader = HalfHeader {
    mark: Some(ghost),
    title: "COMING SOON",
    established: "EST XXXX",
    description: "Secret project in the making.",
};

/// Title of the first reserved tile.
const RESERVED_PLACEHOLDER: (&str, &str) = (
    "Lorem ipsum dolor",
    "Sit amet consectetur adipiscing elit sed do eiusmod tempor.",
);

/// What a half shows where its tiles go.
#[derive(Clone, Copy)]
enum TileKind {
    /// One tile per feature.
    Features,
    /// Empty tiles at a fixed count.
    Reserved(usize),
}

/// Tiles reserved in the Coming Soon half.
const RESERVED_TILE_COUNT: usize = 3;

/// Hero band: two project halves.
pub(crate) fn hero(window: &mut Window, cx: &mut App) -> Div {
    let mobile = is_mobile(window);

    let cadiotheka = half(
        window,
        cx,
        &CADIOTHEKA_HEADER,
        TileKind::Features,
        CADIOTHEKA_FEATURES,
        Some(CADIOTHEKA_VISIT),
        Hatch::new(Hatch::Dotted),
    )
    .when(!mobile, Styled::flex_1);

    let coming_soon = half(
        window,
        cx,
        &COMING_SOON_HEADER,
        TileKind::Reserved(RESERVED_TILE_COUNT),
        &[],
        None,
        Hatch::new(Hatch::Diagonal),
    )
    .when(!mobile, Styled::flex_1);

    let rule = if mobile {
        div().h(px(1.0)).bg(theme::RULE)
    } else {
        div().w(px(1.0)).bg(theme::RULE)
    };

    let band = if mobile {
        div().flex().flex_col()
    } else {
        div().flex()
    };

    band.child(cadiotheka).child(rule).child(coming_soon)
}

/// Destination the Cadiotheka half links to.
const CADIOTHEKA_VISIT: &str = "https://cadiotheka.com/";

/// One half of the hero band.
fn half(
    window: &mut Window,
    cx: &mut App,
    header: &HalfHeader,
    tiles: TileKind,
    features: &'static [Feature],
    visit_href: Option<&'static str>,
    hatch: Hatch,
) -> Stateful<Div> {
    let mobile = is_mobile(window);
    let links = visit_href.is_some();

    let region = div()
        .id(header.title)
        .relative()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .p(px(24.0));
    let region = match visit_href {
        Some(href) => region.on_click(move |_, _, cx| cx.open_url(href)),
        None => region,
    };

    let body = div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .when(!links, |this| this.opacity(UNANNOUNCED_OPACITY))
        .child(
            div()
                .text_size(px(12.0))
                .text_color(theme::TERTIARY)
                .child(header.description),
        )
        .child(tile_grid(&tiles, features));

    if mobile {
        return region
            .border(px(1.0))
            .border_color(gpui::transparent_black())
            .overflow_hidden()
            .child(hatch)
            .child(header_row(header, None, window, cx))
            .child(body);
    }

    let pointer = links.then_some(CursorStyle::PointingHand);
    let (border, background) = if links {
        (
            HoverTint::new(gpui::transparent_black(), theme::PRIMARY),
            HoverTint::new(gpui::transparent_black(), theme::HOVER_FILL),
        )
    } else {
        (HoverTint::none(), HoverTint::none())
    };

    let hover = Effect::new(Effect::Hover {
        id: format!("hero-half-{}", header.title).into(),
        region,
        pointer,
        border,
        background,
    })
    .build_region(window, cx);

    hover
        .region
        .border(px(1.0))
        .border_color(hover.color)
        .bg(hover.background)
        .overflow_hidden()
        .child(hatch)
        .child(
            Effect::new(Effect::Spotlight {
                pointer: hover.pointer,
                hovered: hover.hovered,
            })
            .build(),
        )
        .child(header_row(
            header,
            links.then_some(hover.hovered),
            window,
            cx,
        ))
        .child(body)
}

/// The tile area of one half.
fn header_row(
    header: &HalfHeader,
    hovered: Option<bool>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .children(header.mark.map(|mark| {
            let base = mark().size(px(MARK_SIZE)).flex_shrink_0();
            match hovered {
                Some(hovered) => base
                    .on_hover_color(
                        format!("hero-mark-{}", header.title),
                        hovered,
                        theme::SECONDARY.into(),
                        theme::PRIMARY.into(),
                        window,
                        cx,
                    )
                    .into_any_element(),
                None => base.text_color(theme::SECONDARY).into_any_element(),
            }
        }))
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(header.title),
                        )
                        .child({
                            let id = format!("hero-arrow-{}", header.title);
                            let arrow = arrow_ne_right(id.clone())
                                .size(px(TITLE_ARROW_SIZE))
                                .flex_shrink_0();
                            match hovered {
                                Some(hovered) => arrow
                                    .on_hover_color(
                                        id,
                                        hovered,
                                        theme::SECONDARY.into(),
                                        theme::PRIMARY.into(),
                                        window,
                                        cx,
                                    )
                                    .opacity(0.7)
                                    .into_any_element(),
                                None => arrow
                                    .text_color(theme::SECONDARY)
                                    .opacity(0.7)
                                    .into_any_element(),
                            }
                        }),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme::TERTIARY)
                        .child(header.established),
                ),
        )
}

/// A hero tile, fading and rising into place as the band opens.
fn tile_cell(kind: &'static str, index: usize, cell: Div) -> AnyElement {
    Effect::new(Effect::TileEnter { kind, index, cell }).build()
}

/// The tile area of one half.
fn tile_grid(tiles: &TileKind, features: &'static [Feature]) -> Div {
    let cells: Vec<AnyElement> = match tiles {
        TileKind::Features => features
            .iter()
            .enumerate()
            .map(|(index, feature)| {
                tile_cell(
                    "hero-features",
                    index,
                    round_tile(
                        div()
                            .p(px(12.0))
                            .bg(theme::BASE)
                            .border(px(1.0))
                            .border_color(theme::RULE)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .text_size(px(12.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(
                                        (feature.icon)()
                                            .size(px(TILE_ICON_SIZE))
                                            .text_color(theme::SECONDARY)
                                            .flex_shrink_0(),
                                    )
                                    .child(feature.title),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(theme::TERTIARY)
                                    .child(feature.body),
                            ),
                        index,
                    ),
                )
            })
            .collect(),
        TileKind::Reserved(count) => (0..*count)
            .map(|index| {
                let (title, body) = RESERVED_PLACEHOLDER;
                tile_cell(
                    "hero-reserved",
                    index,
                    round_tile(
                        div()
                            .p(px(12.0))
                            .border_dashed()
                            .border(px(1.0))
                            .border_color(theme::RULE)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .text_size(px(12.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(
                                        ghost()
                                            .size(px(TILE_ICON_SIZE))
                                            .text_color(theme::SECONDARY)
                                            .flex_shrink_0(),
                                    )
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(theme::TERTIARY)
                                    .child(body),
                            ),
                        index,
                    ),
                )
            })
            .collect(),
    };

    div().flex().flex_col().gap(px(12.0)).children(cells)
}
