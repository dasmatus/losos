//! How large the page is drawn: the system's text size times the person's
//! own zoom. The scale of the screen is the web view's work, and on Linux,
//! Windows and Android so is the text size.

mod system;

use std::sync::Mutex;

use tauri::{Manager, WebviewWindow, WindowEvent};

/// The factors in force.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Scale {
    system: f64,
    own: f64,
}

/// A step of the person's own zoom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Zoom {
    In,
    Out,
    Reset,
}

impl Default for Scale {
    fn default() -> Self {
        Scale {
            system: 1.0,
            own: 1.0,
        }
    }
}

impl Scale {
    /// Follow the system from the window's start on.
    pub(crate) fn start(window: &WebviewWindow) {
        window.manage(Mutex::new(Scale::default()));
        Scale::follow(window, Scale::system());
        let factor = Scale::of(window).factor();
        #[cfg(desktop)]
        if let (true, Ok(size)) = (factor > 1.0, window.inner_size()) {
            let grown = |side: u32| f64::from(side) * factor;
            let _ = window.set_size(tauri::PhysicalSize::new(
                grown(size.width),
                grown(size.height),
            ));
        }
        #[cfg(mobile)]
        let _ = factor;
        // Settings are changed in another window, so coming back is the time.
        let own = window.clone();
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Focused(true)) {
                Scale::follow(&own, Scale::system());
                #[cfg(target_os = "macos")]
                super::glass::Glass::tell(&own);
            }
        });
        #[cfg(target_os = "linux")]
        if let Some(settings) = gtk::Settings::default() {
            use gtk::prelude::GtkSettingsExt;
            let own = window.clone();
            settings.connect_gtk_xft_dpi_notify(move |_| Scale::follow(&own, Scale::system()));
        }
    }

    fn of(window: &WebviewWindow) -> Scale {
        let held = window.try_state::<Mutex<Scale>>();
        held.and_then(|held| held.lock().ok().map(|now| *now))
            .unwrap_or_default()
    }

    pub(crate) fn factor(self) -> f64 {
        (self.system * self.own).clamp(0.5, 4.0)
    }

    /// The factor to ask of the web view: `WebKitGTK` and `WebView2` have
    /// the system's in already.
    fn zoomed(self) -> f64 {
        if cfg!(any(target_os = "linux", windows)) {
            self.own
        } else {
            self.factor()
        }
    }

    /// The factor the window's page is drawn at.
    pub(crate) fn now(window: &WebviewWindow) -> f64 {
        Scale::of(window).factor()
    }

    fn change(window: &WebviewWindow, to: impl FnOnce(Scale) -> Scale) {
        let Some(held) = window.try_state::<Mutex<Scale>>() else {
            return;
        };
        let Ok(mut now) = held.lock() else {
            return;
        };
        let next = to(*now);
        if next == *now {
            return;
        }
        *now = next;
        drop(now);
        let _ = window.set_zoom(next.zoomed());
        Scale::tell(window);
    }

    /// Take `size`, the system's text size against its usual one. An iPhone
    /// has only its page to say it, so nothing said changes nothing.
    pub(crate) fn follow(window: &WebviewWindow, size: Option<f64>) {
        let Some(size) = size.filter(|size| size.is_finite()) else {
            return;
        };
        let system = size.clamp(0.75, 3.0);
        Scale::change(window, |now| Scale { system, ..now });
    }

    /// The person's own zoom, in a browser's steps.
    pub(crate) fn zoom(window: &WebviewWindow, zoom: Zoom) {
        Scale::change(window, |now| now.stepped(zoom));
    }

    fn stepped(self, zoom: Zoom) -> Scale {
        let steps = [
            0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0,
        ];
        let own = match zoom {
            Zoom::In => steps.into_iter().find(|step| *step > self.own + 0.01),
            Zoom::Out => steps.into_iter().rfind(|step| *step < self.own - 0.01),
            Zoom::Reset => Some(1.0),
        };
        Scale {
            own: own.unwrap_or(self.own),
            ..self
        }
    }

    /// Tell the page, whose space for macOS's own buttons keeps its size.
    pub(crate) fn tell(window: &WebviewWindow) {
        let factor = Scale::now(window);
        let _ = window.eval(format!("window.__LOSOS_APP__?.zoomed({factor})"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zoom_goes_up_and_down_and_back_on_top_of_the_systems() {
        let start = Scale {
            system: 1.5,
            own: 1.0,
        };
        let nearer = start.stepped(Zoom::In);
        assert!((nearer.factor() - 1.65).abs() < 1e-9);
        assert_eq!(nearer.stepped(Zoom::Out), start);
        assert_eq!(
            nearer.stepped(Zoom::In).stepped(Zoom::Reset).own.to_bits(),
            1.0_f64.to_bits()
        );
        let far = (0..30).fold(start, |now, _| now.stepped(Zoom::Out));
        assert_eq!(far.own.to_bits(), 0.5_f64.to_bits());
    }
}
