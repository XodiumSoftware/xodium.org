//! Easing curves and eased hover-colour transitions.

use std::rc::Rc;
use std::time::Duration;

use gpui::{App, ElementId, Hsla, Window};

/// How long one leg of a hover tint runs for, entering or leaving.
const EASE_DURATION: Duration = Duration::from_millis(90);

/// Eases a value in with a cubic curve.
pub(crate) fn ease_in_cubic(progress: f32) -> f32 {
    let progress = progress.clamp(0.0, 1.0);
    progress * progress * progress
}

/// Eases a value out with a cubic curve.
pub(crate) fn ease_out_cubic(progress: f32) -> f32 {
    let progress = progress.clamp(0.0, 1.0);
    1.0 - (1.0 - progress).powi(3)
}

/// Reads the time elapsed since one transition leg started.
type Elapsed = Rc<dyn Fn() -> Duration>;

/// Starts a clock for a new transition leg.
fn leg_start(cx: &App) -> Elapsed {
    let executor = cx.background_executor().clone();
    let start = executor.now();
    Rc::new(move || executor.now().saturating_duration_since(start))
}

/// State of one hover colour transition in flight.
#[derive(Clone)]
struct ColorTransition {
    /// Colour the current leg started from.
    from: Hsla,
    /// Colour the current leg is easing toward.
    to: Hsla,
    /// Colour sampled on the previous frame, where a new leg starts.
    value: Hsla,
    /// Whether the current leg eases toward the hover tint.
    entering: bool,
    /// Time elapsed since the current leg started.
    elapsed: Elapsed,
}

impl ColorTransition {
    /// Samples the current leg, reporting whether it is still running.
    fn sample(&self) -> (Hsla, bool) {
        if self.from == self.to {
            return (self.to, false);
        }
        let progress = (self.elapsed)().as_secs_f32() / EASE_DURATION.as_secs_f32();
        if progress >= 1.0 {
            return (self.to, false);
        }
        let eased = if self.entering {
            ease_out_cubic(progress)
        } else {
            ease_in_cubic(progress)
        };
        (lerp_hsla(self.from, self.to, eased), true)
    }
}

/// Linearly interpolates two colours channel by channel.
fn lerp_hsla(from: Hsla, to: Hsla, progress: f32) -> Hsla {
    Hsla {
        h: lerp(from.h, to.h, progress),
        s: lerp(from.s, to.s, progress),
        l: lerp(from.l, to.l, progress),
        a: lerp(from.a, to.a, progress),
    }
}

/// Linearly interpolates one channel.
fn lerp(from: f32, to: f32, progress: f32) -> f32 {
    (to - from).mul_add(progress, from)
}

/// Samples a colour as `hovered` eases, from `rest` toward `tint`.
///
/// A leg that is interrupted starts from the colour last sampled, so reversing
/// mid-flight carries on from where the colour was, not from the colour it left.
pub(crate) fn eased_hover_color(
    id: impl Into<ElementId>,
    hovered: bool,
    rest: Hsla,
    tint: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Hsla {
    let target = if hovered { tint } else { rest };
    let state = window.use_keyed_state(id.into(), cx, |_, cx| ColorTransition {
        from: target,
        to: target,
        value: target,
        entering: hovered,
        elapsed: leg_start(cx),
    });

    let mut transition = state.read(cx).clone();
    if transition.to != target {
        transition.from = transition.value;
        transition.to = target;
        transition.entering = hovered;
        transition.elapsed = leg_start(cx);
    }

    if cx.reduce_motion() {
        transition.from = target;
        transition.to = target;
        transition.value = target;
        state.update(cx, |state, _| *state = transition);
        return target;
    }

    let (value, running) = transition.sample();
    transition.value = value;
    if running {
        window.request_animation_frame();
    }
    state.update(cx, |state, _| *state = transition);
    value
}
