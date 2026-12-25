//! What a box's own pages can do inside the app: hold the window's frame
//! (`frame`), and open the native setup page through a link. The person
//! presses the button there, so a page alone sets up nothing.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Url, Wry};

use crate::desk::Desk;
use crate::frame::Frame;
use crate::Start;

pub(crate) struct Bridge;

impl Bridge {
    /// The plugin every page of the window is loaded with.
    pub(crate) fn plugin() -> TauriPlugin<Wry> {
        Builder::new("losos-bridge")
            .invoke_handler(Frame::invoked)
            .on_navigation(|webview, url| {
                let app = webview.app_handle();
                let place = app.state::<Desk>().place();
                let asked = place.is_some_and(|(place, _)| Bridge::asks(url, place.url()));
                if asked {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move { Start::open(&app) });
                }
                !asked
            })
            .build()
    }

    /// Whether `url` is the setup link of the box at `place`.
    fn asks(url: &Url, place: &str) -> bool {
        url.path() == "/losos-app/setup"
            && place
                .parse::<Url>()
                .is_ok_and(|place| place.origin() == url.origin())
    }
}

#[cfg(test)]
mod tests;
