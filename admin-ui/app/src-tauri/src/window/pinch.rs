//! Two fingers on a touchpad. `WebKitGTK` enlarges the whole page for them
//! and never tells the page; here the page is told (`pinch.js`) and keeps
//! its size, as it does in the app on every other system.

use std::cell::Cell;

use gtk::gdk::EventTouchpadPinch;
use gtk::glib::Propagation;
use gtk::prelude::WidgetExt;
use tauri::WebviewWindow;
use webkit2gtk::WebViewExt;

/// How far apart the fingers are, against where they began.
pub(crate) struct Pinch {
    scale: Cell<f64>,
}

impl Pinch {
    /// Take the touchpad's pinches from the window's web view.
    pub(crate) fn take(window: &WebviewWindow) {
        let own = window.clone();
        let _ = window.with_webview(move |webview| {
            let pinch = Pinch {
                scale: Cell::new(1.0),
            };
            // Ahead of WebKit's own gesture, which a stopped event never reaches.
            webview.inner().connect_event(move |view, event| {
                let Some(event) = event.downcast_ref::<EventTouchpadPinch>() else {
                    return Propagation::Proceed;
                };
                // What gdk calls `is_phase` is false for the first event alone.
                if let Some(grown) = pinch.grown(event.is_phase(), event.scale()) {
                    let (x, y) = event.position();
                    let zoom = view.zoom_level().max(0.1);
                    let _ = own.eval(Pinch::told(x / zoom, y / zoom, grown));
                }
                Propagation::Stop
            });
        });
    }

    /// How much further apart the fingers are since the last event. Exactly
    /// 1 is passed over: under Wayland the last event, sent as the fingers
    /// leave, always says that. The next event makes up for a real one.
    fn grown(&self, begun: bool, scale: f64) -> Option<f64> {
        if !begun {
            self.scale.set(1.0);
            return None;
        }
        let same = |a: f64, b: f64| (a - b).abs() < f64::EPSILON;
        if !scale.is_finite() || scale <= 0.0 || same(scale, 1.0) {
            return None;
        }
        Some(scale / self.scale.replace(scale)).filter(|grown| !same(*grown, 1.0))
    }

    fn told(x: f64, y: f64, grown: f64) -> String {
        let script = include_str!("pinch.js").trim_end().trim_end_matches(';');
        format!("({script}\n)({x}, {y}, {grown})")
    }
}

#[cfg(test)]
mod tests;
