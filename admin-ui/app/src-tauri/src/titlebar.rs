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
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::agent::Controls;

/// The window's buttons, as `frame.js` reads them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Titlebar {
    left: Vec<String>,
    right: Vec<String>,
    /// The icon theme's pictures by button, as `data:` addresses. A button
    /// without one keeps the app's own drawing.
    icons: BTreeMap<String, String>,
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

    /// The same from any thread: GTK answers on its own alone.
    pub(crate) fn ask(app: &AppHandle) -> Self {
        let (say, said) = std::sync::mpsc::channel();
        let asked = app.run_on_main_thread(move || {
            let _ = say.send(Self::here());
        });
        asked
            .ok()
            .and_then(|()| said.recv().ok())
            .unwrap_or_default()
    }

    /// Keep `self` for the window made next, and follow the desktop from the
    /// first one on.
    pub(crate) fn keep(self, app: &AppHandle) {
        if let Some(held) = app.try_state::<Mutex<Self>>() {
            if let Ok(mut now) = held.lock() {
                *now = self;
            }
            return;
        }
        app.manage(Mutex::new(self));
        #[cfg(target_os = "linux")]
        {
            let own = app.clone();
            let _ = app.run_on_main_thread(move || desktop::Desktop::follow(&own));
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
    pub(crate) fn change(self, app: &AppHandle) {
        self.keep(app);
        if let Some(window) = app.get_webview_window("main") {
            Self::tell(&window);
        }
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
mod tests;
