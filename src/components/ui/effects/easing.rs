//! Motion tokens shared by the hover and entrance effects.

use std::time::Duration;

use gpui_base::motion::Easing;

/// Duration a hover tint takes to reach its target.
pub(crate) const EASE_OUT_MS: u64 = 180;

/// Curve every hover tint and entrance follows.
pub(crate) fn ease_out() -> Easing {
    Easing::EaseOut
}

/// How long a hover tint runs for.
pub(crate) fn ease_out_duration() -> Duration {
    Duration::from_millis(EASE_OUT_MS)
}
