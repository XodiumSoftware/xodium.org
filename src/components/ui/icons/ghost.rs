//! Ghost glyph.

use crate::components::ui::icon::Icon;

/// Ghost glyph.
pub(crate) fn ghost() -> Icon {
    Icon::new(
        "ghost",
        r#"
    <svg
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 24 24"
                fill="currentColor"
            >
                <path
                    fill-rule="evenodd"
                    d="M20 21.5 18 20l-2 1.5L14 20l-2 1.5L10 20 8 21.5 6 20l-2 1.5V10a8 8 0 0 1 16 0ZM10.5 10a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0ZM16.5 10a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0Z"
                />
            </svg>
"#,
    )
}
