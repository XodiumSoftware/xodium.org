//! Web entry point for the site.

mod app;
mod components;

use std::cell::RefCell;

use gpui::{
    App as GpuiApp, AppContext, ApplicationHandle, Bounds, WindowBounds, WindowOptions, px, size,
};
use gpui_platform::WebBackendPreference;

use crate::app::App as RootView;

thread_local! {
    static APPLICATION: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
}

fn main() {
    gpui_platform::web_init();

    let handle = gpui_platform::application_with_web_backend(WebBackendPreference::Auto)
        .run_embedded(|cx: &mut GpuiApp| {
            let bounds = Bounds::centered(None, size(px(1200.0), px(800.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| RootView),
            )
            .expect("failed to open window");
            cx.activate(true);
        });

    APPLICATION.with(|cell| *cell.borrow_mut() = Some(handle));
}
