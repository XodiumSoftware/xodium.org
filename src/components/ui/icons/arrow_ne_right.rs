//! Upward-right arrow, for the subproject cards.

use gpui::ElementId;

use crate::components::ui::icon::Icon;

/// Upward-right arrow, for the subproject cards.
///
/// The id is a parameter: hover needs element state, and a fixed id would be
/// shared by every instance on the page.
pub(crate) fn arrow_ne_right(id: impl Into<ElementId>) -> Icon {
    Icon::new(
        id,
        r#"
    <svg
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                <line x1="7" y1="17" x2="17" y2="7" />
                <polyline points="8 7 17 7 17 16" />
            </svg>
"#,
    )
}
