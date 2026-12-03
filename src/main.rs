//! Web entry point for the site.

use std::borrow::Cow;
use std::cell::RefCell;

use gpui::{
    App as GpuiApp, AppContext, ApplicationHandle, Bounds, WindowBounds, WindowOptions, px, size,
};
use gpui_platform::WebBackendPreference;

use crate::app::App as RootView;

/// Root view: the sheet bands.
mod app;

/// Site-wide palette and shape tokens.
mod theme;

/// Page sections and reusable primitives.
mod components {
    /// Page bands, in reading order.
    pub(crate) mod layout {
        /// Closing band: wordmark and site links.
        pub(crate) mod footer;
        /// Opening band: the ASCII mark and tagline.
        pub(crate) mod header;
        /// Focal band: the main projects.
        pub(crate) mod hero;
        /// Subproject cards band.
        pub(crate) mod subprojects;
    }

    /// UI primitives.
    pub(crate) mod ui {
        /// ASCII mark.
        pub(crate) mod ascii_art;
        /// Hatch fills painted behind a hero half.
        pub(crate) mod hatch;
        /// Fixed square sizing for an icon.
        pub(crate) mod icon;
        /// Clickable regions that open a URL.
        pub(crate) mod navigation;

        /// Motion effects shared by the bands.
        pub(crate) mod effects {
            /// Duration and curve tokens the effects share.
            pub(crate) mod easing;
            /// Eased hover tint on a region.
            pub(crate) mod hover_color;
            /// Cursor-following glow inside a hovered region.
            pub(crate) mod spotlight;
            /// Staggered entrance for a group of tiles.
            pub(crate) mod tile_enter;
            /// Eased tint an icon takes from its region's hover state.
            pub(crate) mod tint_transition;
        }

        /// Inline SVG icons.
        pub(crate) mod icons {
            /// Upward-right arrow.
            pub(crate) mod arrow_ne_right;
            /// Rightward arrow.
            pub(crate) mod arrow_right;
            /// Branch glyph.
            pub(crate) mod branch;
            /// Buy Me a Coffee cup.
            pub(crate) mod buy_me_a_coffee;
            /// Cadiotheka mark.
            pub(crate) mod cadiotheka;
            /// Users glyph.
            pub(crate) mod creators;
            /// Ghost glyph.
            pub(crate) mod ghost;
            /// GitHub Octocat.
            pub(crate) mod github;
            /// History glyph.
            pub(crate) mod history;
            /// Grid glyph.
            pub(crate) mod hub;
            /// Package glyph.
            pub(crate) mod inspect;
            /// Bolt glyph.
            pub(crate) mod speed;
        }
    }
}

thread_local! {
    static APPLICATION: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
}

fn main() {
    console_error_panic_hook::set_once();
    gpui_platform::web_init();
    gpui_web::init_logging();

    let handle = gpui_platform::application_with_web_backend(WebBackendPreference::Auto)
        .run_embedded(|cx: &mut GpuiApp| {
            cx.text_system()
                .add_fonts(vec![
                    Cow::Borrowed(include_bytes!(
                        "../assets/fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf"
                    )),
                    Cow::Borrowed(include_bytes!(
                        "../assets/fonts/ibm-plex-sans/IBMPlexSans-SemiBold.ttf"
                    )),
                    Cow::Borrowed(include_bytes!(
                        "../assets/fonts/ibm-plex-sans/IBMPlexSans-Italic.ttf"
                    )),
                    Cow::Borrowed(include_bytes!(
                        "../assets/fonts/ibm-plex-sans/IBMPlexSans-SemiBoldItalic.ttf"
                    )),
                    Cow::Borrowed(include_bytes!("../assets/fonts/lilex/Lilex-Regular.ttf")),
                    Cow::Borrowed(include_bytes!("../assets/fonts/lilex/Lilex-Bold.ttf")),
                ])
                .expect("failed to load fonts");

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(1200.0), px(800.0)),
                        cx,
                    ))),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| RootView::new()),
            )
            .expect("failed to open window");

            cx.activate(true);
        });

    APPLICATION.with(|cell| *cell.borrow_mut() = Some(handle));
}
