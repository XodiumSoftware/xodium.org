//! Hero band: the focal region of the sheet.

use gpui::prelude::FluentBuilder;
use gpui::{
    Div, InteractiveElement, ParentElement, Stateful, StatefulInteractiveElement, Styled, div, px,
};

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
    mark: Option<fn(f32) -> gpui::Svg>,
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

/// Hero band: two project halves side by side.
pub(crate) fn hero() -> Div {
    div().flex().children([
        half(
            &CADIOTHEKA_HEADER,
            TileKind::Features,
            CADIOTHEKA_FEATURES,
            Some(CADIOTHEKA_VISIT),
        ),
        half(
            &COMING_SOON_HEADER,
            TileKind::Reserved(RESERVED_TILE_COUNT),
            &[],
            None,
        ),
    ])
}

/// Destination the Cadiotheka half links to.
const CADIOTHEKA_VISIT: &str = "https://cadiotheka.com/";

/// One half of the hero band.
fn half(
    header: &HalfHeader,
    tiles: TileKind,
    features: &'static [Feature],
    visit_href: Option<&'static str>,
) -> Stateful<Div> {
    div()
        .id(header.title)
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .p(px(24.0))
        .when(visit_href.is_some(), |this| {
            this.cursor_pointer()
                .hover(|style| style.bg(theme::NEUTRAL))
        })
        .when_some(visit_href, |this, href| {
            this.on_click(|_, _, cx| cx.open_url(href))
        })
        .child(header_row(header))
        .child(
            div()
                .text_size(px(12.0))
                .text_color(theme::TERTIARY)
                .child(header.description),
        )
        .child(tile_grid(&tiles, features))
}

/// The heading row of a half.
fn header_row(header: &HalfHeader) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .children(header.mark.map(|mark| mark(MARK_SIZE)))
        .child(
            div()
                .flex()
                .flex_col()
                .child(div().text_size(px(14.0)).child(header.title))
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
            .map(|feature| {
                div()
                    .p(px(12.0))
                    .border(px(1.0))
                    .border_color(theme::SECONDARY)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child((feature.icon)(TILE_ICON_SIZE))
                            .child(feature.title),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme::TERTIARY)
                            .child(feature.body),
                    )
            })
            .collect(),
        TileKind::Reserved(count) => (0..*count)
            .map(|_| {
                let (title, body) = RESERVED_PLACEHOLDER;
                div()
                    .p(px(12.0))
                    .border(px(1.0))
                    .border_color(theme::SECONDARY)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(ghost(TILE_ICON_SIZE))
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme::TERTIARY)
                            .child(body),
                    )
            })
            .collect(),
    };

    div().flex().flex_col().gap(px(12.0)).children(cells)
}
