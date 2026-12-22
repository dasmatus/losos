//! The way back from a box's web UI to the app's own page.

use std::sync::OnceLock;

use tauri::Manager;

/// The app's own page, the first one the window loads, for Switch box and
/// setting up. Android has no address to give before that.
#[derive(Default)]
pub(crate) struct Start(OnceLock<tauri::Url>);

impl Start {
    pub(crate) fn seen(app: &tauri::AppHandle, page: &tauri::Url) {
        if page.scheme() != "about" {
            app.state::<Start>().0.get_or_init(|| page.clone());
        }
    }

    pub(crate) fn open(app: &tauri::AppHandle) {
        let start = app.state::<Start>();
        if let (Some(window), Some(page)) = (app.get_webview_window("main"), start.0.get()) {
            let _ = window.navigate(page.clone());
        }
    }
}
