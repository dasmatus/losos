//! The menu bar of macOS (`bar`), with what the open page gives it (`given`).
//! Elsewhere the page has the app's actions (`frame`) and the window no bar.

#[cfg(target_os = "macos")]
mod bar;
#[cfg(any(test, target_os = "macos"))]
mod given;
#[cfg(target_os = "macos")]
mod parts;

use serde_json::Value;
use tauri::{App, WebviewWindow};

/// The app's menus, where there are any.
pub(crate) struct Menus;

impl Menus {
    /// Set them up; the app works without them too.
    pub(crate) fn add(app: &App) {
        #[cfg(target_os = "macos")]
        if let Err(error) = bar::Bar::add(app) {
            eprintln!("the menu bar: {error}");
        }
        let _ = app;
    }

    /// Show the pages and actions the open page named.
    pub(crate) fn give(window: &WebviewWindow, given: &Value) {
        // Menus are the main thread's, where a choice in them is heard too.
        #[cfg(target_os = "macos")]
        {
            let (own, given) = (window.clone(), given::Given::read(given));
            let _ = window.run_on_main_thread(move || bar::Bar::fill(&own, given));
        }
        let _ = (window, given);
    }

    /// Show how `losos sync` is doing, as the page is told it.
    pub(crate) fn sync(window: &WebviewWindow, said: &Value) {
        #[cfg(target_os = "macos")]
        bar::Bar::sync(window, said);
        let _ = (window, said);
    }
}
