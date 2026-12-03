//! Layered effects: a pointer-following glow and a staggered entrance.

use std::time::Duration;

use gpui::{
    App, Bounds, Div, Hsla, ParentElement, Pixels, Point, Styled, Window, canvas, div, fill, point,
    px, size,
};
use gpui_base::motion::{
    Easing, Keyframe, Keyframes, Stagger, StaggerOrigin, Timing, animate_keyframes,
};

use crate::theme;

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

                    for ring in (0..24).rev() {
                        let radius = step * (ring + 1) as f32;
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
}
