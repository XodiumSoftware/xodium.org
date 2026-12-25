//! Web entry point for the site.

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App as GpuiApp, AppContext, Application, ApplicationHandle, Bounds, WindowBounds,
    WindowOptions, px, size,
};
use gpui_platform_web::{WebBackendPreference, WebPlatform};
use web_sys::wasm_bindgen::JsCast;

use crate::app::App as RootView;

/// Root view: the sheet bands.
mod app;

/// Motion: easing curves and eased hover-colour transitions.
mod motion;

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
        /// Layered pointer-following glow and staggered entrance effects.
        pub(crate) mod effect;
        /// Hatch fills painted behind a hero half.
        pub(crate) mod hatch;
        /// Icons that tint on hover.
        pub(crate) mod icon;
        /// Graduations along the page margins.
        pub(crate) mod ruler;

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
    /// Keeps the running app alive; dropping the handle releases it.
    static APPLICATION: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
}

/// Applies inline declarations to an element, warning on the first failure.
fn set_declarations<'a>(
    element: &web_sys::HtmlElement,
    declarations: impl IntoIterator<Item = (&'a str, &'a str)>,
) {
    let style = element.style();
    let applied = declarations
        .into_iter()
        .try_for_each(|(property, value)| style.set_property(property, value));

    if let Err(error) = applied {
        let reason = error.as_string().unwrap_or_default();
        log::warn!("failed to style the host page: {reason}");
    }
}

/// Sizes the host document and gives it the sheet colour behind the canvas.
fn style_document() {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };

    if let Some(html) = document
        .document_element()
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        set_declarations(&html, [("height", "100%")]);
    }

    if let Some(body) = document.body() {
        let background = theme::css_hex(theme::BASE);
        set_declarations(
            &body,
            [
                ("margin", "0"),
                ("height", "100%"),
                ("background", background.as_str()),
            ],
        );
    }
}

fn main() {
    console_error_panic_hook::set_once();
    gpui_platform_web::init_logging();
    style_document();

    let handle = Application::with_platform(Rc::new(WebPlatform::new_with_backend(
        true,
        WebBackendPreference::Auto,
    )))
    .run_embedded(|cx: &mut GpuiApp| {
        cx.text_system()
            .add_fonts(vec![
                Cow::Borrowed(include_bytes!(
                    "../assets/fonts/lilex/Lilex-Regular-subset.ttf"
                )),
                Cow::Borrowed(include_bytes!(
                    "../assets/fonts/lilex/Lilex-Bold-subset.ttf"
                )),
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
        .detach();

        cx.activate(true);
    });

    APPLICATION.with(|cell| *cell.borrow_mut() = Some(handle));
}
