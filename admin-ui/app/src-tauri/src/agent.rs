//! The user agent of the app's window: the web view's own, with the app
//! named at its end. nginx on the box reads that name
//! (`modules/app-window.nix`) and has the web UI make space for the
//! window's buttons.

/// Who draws the window's buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Controls {
    /// The page, in its top right corner, with what `frame.js` puts there.
    Page,
    /// The page, in its top left corner.
    Left,
    /// The page, some in either corner.
    Both,
    /// macOS, over the page's top left corner.
    System,
    /// Nobody: a phone, or a desktop whose compositor keeps them.
    None,
}

impl Controls {
    /// As nginx and `frame.js` know it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Controls::Page => "page",
            Controls::Left => "left",
            Controls::Both => "both",
            Controls::System => "system",
            Controls::None => "none",
        }
    }
}

/// The user agent of the window.
pub(crate) struct Agent;

impl Agent {
    /// For this computer, or `None` on a phone, which keeps the web view's.
    pub(crate) fn here(controls: Controls) -> Option<String> {
        let engine = tauri::webview_version().unwrap_or_default();
        Agent::on(std::env::consts::OS, &engine, controls)
    }

    /// Setting one replaces the web view's own, so each is written out as
    /// that web view has it.
    fn on(system: &str, engine: &str, controls: Controls) -> Option<String> {
        let own = match system {
            "linux" => "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 \
                        (KHTML, like Gecko) Version/18.0 Safari/605.1.15"
                .to_string(),
            "macos" => "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) \
                        AppleWebKit/605.1.15 (KHTML, like Gecko)"
                .to_string(),
            "windows" => {
                let major = engine.split('.').next().unwrap_or_default();
                format!(
                    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
                     (KHTML, like Gecko) Chrome/{major}.0.0.0 Safari/537.36 Edg/{major}.0.0.0"
                )
            }
            _ => return None,
        };
        let version = env!("CARGO_PKG_VERSION");
        Some(format!("{own} LosOSApp/{version} ({})", controls.name()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_is_named_after_the_web_views_own() {
        let on = |system, engine, controls| Agent::on(system, engine, controls).unwrap();
        let linux = on("linux", "2.46.0", Controls::Page);
        assert!(linux.starts_with("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/"));
        assert!(linux.ends_with(" LosOSApp/0.1.0 (page)"));
        assert!(on("macos", "", Controls::System).ends_with(" LosOSApp/0.1.0 (system)"));
        let windows = on("windows", "143.0.3650.75", Controls::Page);
        assert!(windows.contains("Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0"));
        assert_eq!(Agent::on("android", "", Controls::None), None);
    }
}
