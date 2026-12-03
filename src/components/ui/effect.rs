//! Layered effects: a pointer-following glow, a staggered entrance and hover colour.

use std::time::Duration;

use gpui::prelude::FluentBuilder;
use gpui::{
    App, Bounds, CursorStyle, Div, ElementId, Hsla, InteractiveElement, MouseMoveEvent,
    ParentElement, Pixels, Point, Stateful, StatefulInteractiveElement, Styled, Window, canvas,
    div, fill, point, px, size,
};
use gpui_base::motion::{
    Easing, Keyframe, Keyframes, Stagger, StaggerOrigin, Timing, Transition, animate_keyframes,
    transition,
};

use crate::app::EASE_DURATION;
use crate::theme;

/// A colour that changes when a region is hovered.
#[derive(Clone, Copy)]
pub(crate) struct HoverTint {
    /// Colour while the region is at rest.
    pub(crate) rest: Hsla,
    /// Colour while the region is hovered.
    pub(crate) tint: Hsla,
}

impl HoverTint {
    /// A tint that leaves the property alone.
    pub(crate) fn none() -> Self {
        Self {
            rest: gpui::transparent_black(),
            tint: gpui::transparent_black(),
        }
    }

    /// Fades between two colours as the region is entered.
    pub(crate) fn new(rest: impl Into<Hsla>, tint: impl Into<Hsla>) -> Self {
        Self {
            rest: rest.into(),
            tint: tint.into(),
        }
    }
}

/// Pointer state of the region an effect belongs to.
#[derive(Clone, Copy)]
struct Hovered {
    /// Set by the region's hover handler.
    flag: bool,
    /// Last pointer position inside the region, in window coordinates.
    pointer: Option<Point<Pixels>>,
}

/// What a hovered region reports back to its builder.
pub(crate) struct HoverRegion {
    /// Colour the region's border is easing toward this frame.
    pub(crate) color: Hsla,
    /// Colour the region's background is easing toward this frame.
    pub(crate) background: Hsla,
    /// Whether the pointer is currently over the region.
    pub(crate) hovered: bool,
    /// Last pointer position inside the region, in window coordinates.
    pub(crate) pointer: Option<Point<Pixels>>,
    /// The region, with its cursor and hover handler attached.
    pub(crate) region: Stateful<Div>,
}

/// An effect applied to a region or a tile.
pub(crate) enum Effect {
    /// Glow that follows the pointer inside a hovered region.
    Spotlight {
        /// Pointer position within the region, in window coordinates.
        pointer: Option<Point<Pixels>>,
        /// Whether the region is currently hovered.
        hovered: bool,
    },
    /// Fades a cell in and lifts it into place once, keyed by `kind` and position.
    TileEnter {
        /// Effect family the animation is keyed under.
        kind: &'static str,
        /// Position of the item within its group.
        index: usize,
        /// Number of items in the group, used for the stagger.
        count: usize,
        /// Cell the entrance is applied to.
        cell: Div,
    },
    /// Eased border and background colour driven by hover state.
    Hover {
        /// Element id the hover state is keyed to.
        id: ElementId,
        /// The region the handlers are attached to.
        region: Stateful<Div>,
        /// Cursor to show while over the region.
        pointer: Option<CursorStyle>,
        /// Eased border colour.
        border: HoverTint,
        /// Eased background colour.
        background: HoverTint,
    },
}

impl Effect {
    /// Starts an effect.
    pub(crate) fn new(effect: Self) -> Self {
        effect
    }

    /// Builds the effect's element.
    ///
    /// The spotlight paints on a canvas; the tile entrance animates with `window`
    /// and `cx`, so both need those, unlike a plain element.
    pub(crate) fn build(self, window: &mut Window, cx: &mut App) -> Div {
        match self {
            Self::Spotlight { pointer, hovered } => Self::spotlight(pointer, hovered),
            Self::TileEnter {
                kind,
                index,
                count,
                cell,
            } => Self::tile_enter(kind, index, count, cell, window, cx),
            Self::Hover { .. } => {
                unreachable!("Hover effects build through build_region");
            }
        }
    }

    /// Wires hover state onto `region` and samples the colours it eases toward.
    ///
    /// The returned colours are sampled for this frame; the caller decides what to
    /// paint them on, so a surface can tint its border, its fill, both, or neither.
    /// `hovered` is passed on so nested content can share the same flag.
    pub(crate) fn build_region(self, window: &mut Window, cx: &mut App) -> HoverRegion {
        match self {
            Self::Hover {
                id,
                region,
                pointer,
                border,
                background,
            } => Self::hover(id, region, pointer, border, background, window, cx),
            _ => unreachable!("build_region is only defined for Hover effects"),
        }
    }

    /// The glow layer, stacked under a region's content.
    ///
    /// `pointer` is relative to the region the browser reported, which is the same
    /// space the layer paints in. Nothing is painted when the region is not hovered.
    fn spotlight(pointer: Option<Point<Pixels>>, hovered: bool) -> Div {
        div().absolute().top_0().left_0().size_full().child(
            canvas(
                |bounds, _, _| bounds,
                move |_, _, window: &mut Window, cx| {
                    if !hovered || cx.reduce_motion() {
                        return;
                    }
                    let Some(pointer) = pointer else {
                        return;
                    };

                    let step = 160.0 / 24.0;
                    let ring_alpha = 0.14 / 24.0;

                    for ring in (1..=24u8).rev() {
                        let radius = step * f32::from(ring);
                        let color = Hsla {
                            a: ring_alpha,
                            ..theme::SECONDARY.into()
                        };
                        let ring_bounds = Bounds {
                            origin: point(pointer.x - px(radius), pointer.y - px(radius)),
                            size: size(px(radius * 2.0), px(radius * 2.0)),
                        };
                        window.paint_quad(fill(ring_bounds, color).corner_radii(px(radius)));
                    }
                },
            )
            .size_full(),
        )
    }

    /// Fades `cell` in and lifts it into place, keyed by `kind` and its position.
    fn tile_enter(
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
            Timing::new(Duration::from_millis(400))
                .delay(
                    (Duration::from_millis(700)
                        + Stagger::new(Duration::from_millis(90), StaggerOrigin::First)
                            .delay(index, count))
                    .into(),
                )
                .ease(Easing::EaseOut),
            window,
            cx,
        )
        .value;

        let lift = px(8.0);
        cell.relative().top(lift * (1.0 - value)).opacity(value)
    }

    /// Wires hover state onto `region` and samples the colours it eases toward.
    fn hover(
        id: ElementId,
        region: Stateful<Div>,
        pointer: Option<CursorStyle>,
        border: HoverTint,
        background: HoverTint,
        window: &mut Window,
        cx: &mut App,
    ) -> HoverRegion {
        let hovered = window.use_keyed_state(
            ElementId::NamedChild(id.clone().into(), "hovered".into()),
            cx,
            |_, _| Hovered {
                flag: false,
                pointer: None,
            },
        );

        let state = *hovered.read(cx);
        let is_hovered = state.flag;
        let curve = if is_hovered {
            Easing::EaseOut
        } else {
            Easing::EaseIn
        };

        let color: Hsla = transition(
            ElementId::NamedChild(id.clone().into(), "tint".into()),
            if is_hovered { border.tint } else { border.rest },
            Transition::new(EASE_DURATION).easing(curve.clone()),
            window,
            cx,
        );
        let background: Hsla = transition(
            ElementId::NamedChild(id.into(), "background".into()),
            if is_hovered {
                background.tint
            } else {
                background.rest
            },
            Transition::new(EASE_DURATION).easing(curve),
            window,
            cx,
        );

        let region = region
            .when_some(pointer, Styled::cursor)
            .on_hover({
                let hovered = hovered.clone();
                move |state, _, cx| {
                    hovered.update(cx, |hovered, cx| {
                        hovered.flag = *state;
                        cx.notify();
                    });
                }
            })
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                hovered.update(cx, |hovered, cx| {
                    hovered.pointer = Some(event.position);
                    cx.notify();
                });
            });

        HoverRegion {
            color,
            background,
            hovered: is_hovered,
            pointer: state.pointer,
            region,
        }
    }
}
