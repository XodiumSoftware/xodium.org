//! Hero band: the focal region of the sheet.

use std::time::Duration;

use gpui::prelude::FluentBuilder;
use gpui::{
    App, Div, InteractiveElement, ParentElement, Stateful, StatefulInteractiveElement, Styled,
    Window, canvas, div, px,
};
use gpui_base::motion::{
    Easing, Keyframe, Keyframes, Stagger, StaggerOrigin, Timing, Transition, animate_keyframes,
    transition,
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

/// How long a tile takes to take its place.
const TILE_ENTER_DURATION: Duration = Duration::from_millis(400);

/// Pause before the first tile moves.
const TILE_ENTER_HOLD: Duration = Duration::from_millis(700);

/// Gap between neighbouring tiles' entrances.
const TILE_ENTER_STAGGER: Duration = Duration::from_millis(90);

/// Distance a tile rises as it enters.
const TILE_ENTER_LIFT: f32 = 8.0;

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
    /// A dot per cell of a square grid, painted on a canvas.
    Dotted,
    /// 45-degree lines, drawn by the background shader.
    Diagonal,
}

/// The background layer of a half.
///
/// Diagonal stripes are a shader-tiled background, a single quad per repaint;
/// the dotted fill has no shader counterpart and stays on the canvas.
fn hatch_layer(hatch: Hatch) -> Div {
    let layer = div().absolute().top_0().left_0().size_full();
    match hatch {
        Hatch::Diagonal => layer.bg(gpui::pattern_slash(theme::HATCH, 1.0, hatch::STEP - 1.0)),
        Hatch::Dotted => layer.child(
            canvas(
                move |bounds, _, _| bounds,
                move |bounds, _, window, _| hatch::paint_dotted(bounds, hatch::STEP, window),
            )
            .size_full(),
        ),
    }
}

/// Hero band: two project halves side by side.
pub(crate) fn hero(window: &mut Window, cx: &mut App) -> Div {
    div()
        .flex()
        .child(half(
            window,
            cx,
            &CADIOTHEKA_HEADER,
            TileKind::Features,
            CADIOTHEKA_FEATURES,
            Some(CADIOTHEKA_VISIT),
            Hatch::Dotted,
        ))
        .child(div().w(px(1.0)).bg(theme::RULE))
        .child(half(
            window,
            cx,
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
    window: &mut Window,
    cx: &mut App,
    header: &HalfHeader,
    tiles: TileKind,
    features: &'static [Feature],
    visit_href: Option<&'static str>,
    hatch: Hatch,
) -> Stateful<Div> {
    let links = visit_href.is_some();

    let hover: gpui::Entity<bool> = window.use_keyed_state(
        gpui::ElementId::NamedChild(
            gpui::ElementId::Name("hero-half-hover".into()).into(),
            header.title.into(),
        ),
        cx,
        |_, _| false,
    );
    let target: gpui::Hsla = gpui::transparent_black();
    let hovered = *hover.read(cx);

    let border: gpui::Hsla = transition(
        ("hero-half-border", header.title),
        if hovered {
            theme::PRIMARY.into()
        } else {
            target
        },
        Transition::new(Duration::from_millis(180)).easing(Easing::EaseOut),
        window,
        cx,
    );

    div()
        .id(header.title)
        .group(header.title)
        .relative()
        .border(px(1.0))
        .border_color(border)
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .p(px(24.0))
        .when(visit_href.is_some(), Styled::cursor_pointer)
        .on_hover(move |hovered, _, cx| {
            hover.update(cx, |flag, cx| {
                *flag = *hovered;
                cx.notify();
            });
        })
        .when_some(visit_href, |this, href| {
            this.on_click(|_, _, cx| cx.open_url(href))
        })
        .child(hatch_layer(hatch))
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
                .child(tile_grid(&tiles, features, window, cx)),
        )
}

/// The tile area of one half.
fn header_row(header: &HalfHeader, links: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .children(header.mark.map(|mark| {
            let icon = mark(MARK_SIZE, theme::SECONDARY).flex_shrink_0();
            if links {
                icon.group_hover(header.title, |style| style.text_color(theme::PRIMARY))
            } else {
                icon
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

/// A hero tile, fading and rising into place as the band opens.
fn tile_cell(
    kind: &'static str,
    index: usize,
    count: usize,
    cell: Div,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let frames = Keyframes::try_new([Keyframe::new(0.0, 0.0), Keyframe::new(1.0, 1.0)])
        .expect("static keyframes are valid");
    let value = animate_keyframes(
        (kind, format!("tile-{index}")),
        &frames,
        Timing::new(TILE_ENTER_DURATION)
            .delay(
                (TILE_ENTER_HOLD
                    + Stagger::new(TILE_ENTER_STAGGER, StaggerOrigin::First).delay(index, count))
                .into(),
            )
            .ease(Easing::EaseOut),
        window,
        cx,
    )
    .value;

    cell.relative()
        .top(px(TILE_ENTER_LIFT * (1.0 - value)))
        .opacity(value)
}

/// The tile area of one half.
fn tile_grid(
    tiles: &TileKind,
    features: &'static [Feature],
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let cells: Vec<Div> = match tiles {
        TileKind::Features => features
            .iter()
            .enumerate()
            .map(|(index, feature)| {
                tile_cell(
                    "hero-features",
                    index,
                    features.len(),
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
                    ),
                    window,
                    cx,
                )
            })
            .collect(),
        TileKind::Reserved(count) => (0..*count)
            .map(|index| {
                let (title, body) = RESERVED_PLACEHOLDER;
                tile_cell(
                    "hero-reserved",
                    index,
                    *count,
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
                    ),
                    window,
                    cx,
                )
            })
            .collect(),
    };

    div().flex().flex_col().gap(px(12.0)).children(cells)
}
