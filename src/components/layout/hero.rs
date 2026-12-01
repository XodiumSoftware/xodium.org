//! Hero band: the focal region of the sheet.

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Bounds, Div, InteractiveElement, IntoElement, ParentElement, Pixels, Stateful,
    StatefulInteractiveElement, Styled, Window, canvas, div, px,
};

use crate::components::ui::hatch;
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

use crate::theme;

/// Size of a tile's glyph.
const TILE_ICON_SIZE: f32 = 14.0;

/// Corner radius of the rounded pair on a feature tile.
const TILE_RADIUS: f32 = 16.0;

/// Size of the arrow beside a half's name.
const TITLE_ARROW_SIZE: f32 = 11.0;

/// Opacity of a half whose project is not yet announced.
const UNANNOUNCED_OPACITY: f32 = 0.6;

/// Opacity of the faint copy of an unannounced mark.
const HALO_OPACITY: f32 = 0.2;

/// How far the faint copy of an unannounced mark spreads past it.
const HALO_SPREAD: f32 = 3.0;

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
    icon: fn(f32) -> gpui::Svg,
}

/// A half's heading row.
struct HalfHeader {
    /// Project mark drawn beside the name.
    mark: Option<fn(f32, gpui::Rgba) -> Stateful<gpui::Svg>>,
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

/// Hatch pattern painted behind a half.
#[derive(Clone, Copy)]
enum Hatch {
    /// A dot per cell of a square grid.
    Dotted,
    /// 45-degree lines.
    Diagonal,
}

/// Paints `hatch` across the given bounds.
fn paint_hatch(hatch: Hatch, bounds: Bounds<Pixels>, window: &mut Window) {
    match hatch {
        Hatch::Dotted => hatch::paint_dotted(bounds, hatch::STEP, window),
        Hatch::Diagonal => hatch::paint_diagonal(bounds, hatch::STEP, window),
    }
}

/// Hero band: two project halves side by side.
pub(crate) fn hero() -> Div {
    div()
        .flex()
        .child(half(
            &CADIOTHEKA_HEADER,
            TileKind::Features,
            CADIOTHEKA_FEATURES,
            Some(CADIOTHEKA_VISIT),
            Hatch::Dotted,
        ))
        .child(div().w(px(1.0)).bg(theme::RULE))
        .child(half(
            &COMING_SOON_HEADER,
            TileKind::Reserved(RESERVED_TILE_COUNT),
            &[],
            None,
            Hatch::Diagonal,
        ))
}

/// Destination the Cadiotheka half links to.
const CADIOTHEKA_VISIT: &str = "https://cadiotheka.com/";

/// One half of the hero band.
fn half(
    header: &HalfHeader,
    tiles: TileKind,
    features: &'static [Feature],
    visit_href: Option<&'static str>,
    hatch: Hatch,
) -> Stateful<Div> {
    let links = visit_href.is_some();

    div()
        .id(header.title)
        .group(header.title)
        .relative()
        .border(px(1.0))
        .border_color(gpui::transparent_black())
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .p(px(24.0))
        .when(visit_href.is_some(), |this| {
            this.cursor_pointer()
                .hover(|style| style.border_color(theme::PRIMARY))
        })
        .when_some(visit_href, |this, href| {
            this.on_click(|_, _, cx| cx.open_url(href))
        })
        .child(
            div().absolute().top_0().left_0().size_full().child(
                canvas(
                    move |bounds, _, _| bounds,
                    move |bounds, _, window, _| paint_hatch(hatch, bounds, window),
                )
                .size_full(),
            ),
        )
        .child(header_row(header, links))
        .child(
            div()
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
                .child(tile_grid(&tiles, features)),
        )
}

/// A half's project mark.
///
/// An unannounced half's mark sits over a fainter, slightly larger copy of itself,
/// which softens its edge in place of a blur the renderer cannot apply.
fn mark_cell(
    mark: fn(f32, gpui::Rgba) -> Stateful<gpui::Svg>,
    title: &'static str,
    links: bool,
) -> AnyElement {
    let icon = mark(MARK_SIZE, theme::SECONDARY).flex_shrink_0();

    if links {
        return icon
            .group_hover(title, |style| style.text_color(theme::PRIMARY))
            .into_any_element();
    }

    let halo = mark(MARK_SIZE + HALO_SPREAD, theme::SECONDARY).opacity(HALO_OPACITY);
    div()
        .flex()
        .flex_shrink_0()
        .relative()
        .child(
            div()
                .absolute()
                .top(px(-HALO_SPREAD / 2.0))
                .left(px(-HALO_SPREAD / 2.0))
                .child(halo),
        )
        .child(icon)
        .into_any_element()
}

/// The heading row of a half.
fn header_row(header: &HalfHeader, links: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .children(header.mark.map(|mark| mark_cell(mark, header.title, links)))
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
                            let arrow = arrow_ne_right(TITLE_ARROW_SIZE, theme::SECONDARY)
                                .flex_shrink_0()
                                .opacity(0.7);
                            if links {
                                arrow.group_hover(header.title, |style| {
                                    style.opacity(1.0).text_color(theme::PRIMARY)
                                })
                            } else {
                                arrow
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

/// The tile area of one half.
fn tile_grid(tiles: &TileKind, features: &'static [Feature]) -> Div {
    let cells: Vec<Div> = match tiles {
        TileKind::Features => features
            .iter()
            .enumerate()
            .map(|(index, feature)| {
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
                                .child((feature.icon)(TILE_ICON_SIZE))
                                .child(feature.title),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(theme::TERTIARY)
                                .child(feature.body),
                        ),
                    index,
                )
            })
            .collect(),
        TileKind::Reserved(count) => (0..*count)
            .map(|index| {
                let (title, body) = RESERVED_PLACEHOLDER;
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
                                .child(ghost(TILE_ICON_SIZE, theme::SECONDARY))
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(theme::TERTIARY)
                                .child(body),
                        ),
                    index,
                )
            })
            .collect(),
    };

    div().flex().flex_col().gap(px(12.0)).children(cells)
}
