//! What a box's own pages can do inside the app: see that they are in it,
//! and open the native setup page through a link. The person presses the
//! button there, so a page alone runs nothing.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Url, Wry};

use crate::desk::Desk;
use crate::setup::Setup;
use crate::Start;

pub(crate) struct Bridge;

impl Bridge {
    /// The plugin every page of the window is loaded with.
    pub(crate) fn plugin() -> TauriPlugin<Wry> {
        let mut plugin = Builder::new("losos-bridge");
        if Setup::published() {
            // src/lib/desktop-app.ts reads it.
            plugin = plugin.js_init_script(
                "Object.defineProperty(window,'__LOSOS_APP__',{value:true});".to_string(),
            );
        }
        plugin
            .on_navigation(|webview, url| {
                let app = webview.app_handle();
                let place = app.state::<Desk>().place();
                let asked = place.is_some_and(|(place, _)| Bridge::asks(url, &place.url));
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
mod tests {
    use super::*;

    #[test]
    fn only_the_open_boxs_setup_link_is_taken() {
        let asks = |url: &str| Bridge::asks(&url.parse().unwrap(), "https://a.local");
        assert!(asks("https://a.local/losos-app/setup"));
        assert!(!asks("https://a.local/losos-app/other"));
        assert!(!asks("https://b.local/losos-app/setup"));
        assert!(!asks("http://a.local/losos-app/setup"));
    }
}
