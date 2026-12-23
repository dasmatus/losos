//! Which buttons the window has, on which side, and who draws them. On
//! Linux that is the desktop's own setting (`desktop`); elsewhere it is the
//! system's one way.

#[cfg(target_os = "linux")]
mod compositor;
#[cfg(target_os = "linux")]
pub(crate) mod desktop;

use std::collections::BTreeMap;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{Manager, WebviewWindow};

use crate::agent::Controls;

/// The window's buttons, as `frame.js` reads them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Titlebar {
    pub(crate) left: Vec<String>,
    pub(crate) right: Vec<String>,
    /// The icon theme's pictures by button, as `data:` addresses. A button
    /// without one keeps the app's own drawing.
    pub(crate) icons: BTreeMap<String, String>,
}

impl Titlebar {
    /// The buttons of this computer now.
    pub(crate) fn here() -> Self {
        #[cfg(target_os = "linux")]
        {
            desktop::Desktop::titlebar()
        }
        #[cfg(not(target_os = "linux"))]
        {
            let right = if cfg!(windows) {
                ":minimize,maximize,close"
            } else {
                ""
            };
            Self::laid_out(right)
        }
    }

    /// Read a layout as GTK and GNOME write it: `close:minimize,maximize`,
    /// left of the colon and right of it. What is not a button is left out.
    pub(crate) fn laid_out(layout: &str) -> Self {
        let side = |part: &str| -> Vec<String> {
            part.split(',')
                .map(str::trim)
                .filter(|name| ["minimize", "maximize", "close"].contains(name))
                .map(str::to_string)
                .collect()
        };
        let (left, right) = layout.split_once(':').unwrap_or((layout, ""));
        Self {
            left: side(left),
            right: side(right),
            icons: BTreeMap::new(),
        }
    }

    /// Who draws the buttons, as nginx and the page know it.
    pub(crate) fn controls(&self) -> Controls {
        if cfg!(target_os = "macos") {
            return Controls::System;
        }
        match (self.left.is_empty(), self.right.is_empty()) {
            (true, true) => Controls::None,
            (true, false) => Controls::Page,
            (false, true) => Controls::Left,
            (false, false) => Controls::Both,
        }
    }

    /// Keep `self` and put it into the page.
    #[cfg(target_os = "linux")]
    pub(crate) fn change(self, window: &WebviewWindow) {
        if let Ok(mut now) = window.state::<Mutex<Self>>().lock() {
            *now = self;
        }
        Self::tell(window);
    }

    /// Put the buttons as they are now into the page, which may have
    /// started with older ones.
    pub(crate) fn tell(window: &WebviewWindow) {
        let Some(now) = window.try_state::<Mutex<Self>>() else {
            return;
        };
        let Ok(said) = now.lock().map(|now| now.look()) else {
            return;
        };
        let _ = window.eval(format!("window.__LOSOS_APP__?.window({said})"));
    }

    /// The window buttons' own drawings, tauri-controls'.
    pub(crate) fn drawings() -> serde_json::Value {
        serde_json::from_str(include_str!("controls.json")).unwrap_or_default()
    }

    /// The part of the frame's look that is about the buttons.
    pub(crate) fn look(&self) -> serde_json::Value {
        serde_json::json!({
            "controls": self.controls().name(),
            "left": self.left,
            "right": self.right,
            "icons": self.icons,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layout_is_read_as_the_desktop_writes_it() {
        let read = |layout: &str| {
            let bar = Titlebar::laid_out(layout);
            (bar.left.join(" "), bar.right.join(" "))
        };
        let pair = |left: &str, right: &str| (left.to_string(), right.to_string());
        assert_eq!(read("appmenu:close"), pair("", "close"));
        assert_eq!(
            read(":minimize,maximize,close"),
            pair("", "minimize maximize close")
        );
        assert_eq!(
            read("close,minimize, maximize:"),
            pair("close minimize maximize", "")
        );
        assert_eq!(read("close:maximize"), pair("close", "maximize"));
        assert_eq!(read("menu:"), pair("", ""));
        assert_eq!(read(""), pair("", ""));
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn the_page_is_told_where_the_buttons_are() {
        let named = |layout: &str| Titlebar::laid_out(layout).controls().name();
        assert_eq!(named(":close"), "page");
        assert_eq!(named("close:"), "left");
        assert_eq!(named("close:maximize"), "both");
        assert_eq!(named(":"), "none");
    }
}
