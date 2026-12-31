//! The slides' own window while a box's page presents. A page can open one
//! empty window (`about:blank`, src/cloud/office/present/ draws into it),
//! and only with a second screen here: it fills the one people watch, and
//! the main window keeps the presenter view. No web view may choose a
//! screen by itself, and under Wayland no page may either.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use tauri::webview::{NewWindowFeatures, NewWindowResponse};
use tauri::{AppHandle, Manager, Monitor, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri::{PhysicalPosition, PhysicalSize, Wry};

/// Makes and closes the slides' windows.
#[derive(Default)]
pub(crate) struct Slides {
    opened: AtomicUsize,
    /// The main window was sent to the other screen, out of their way.
    aside: AtomicBool,
}

impl Slides {
    /// The answer to the page's `window.open`.
    pub(crate) fn asked(
        app: &AppHandle,
        url: &Url,
        features: NewWindowFeatures,
    ) -> NewWindowResponse<Wry> {
        let window = app
            .get_webview_window("main")
            .filter(|_| url.as_str() == "about:blank")
            .and_then(|main| Self::open(&main, features));
        window.map_or(NewWindowResponse::Deny, |window| {
            NewWindowResponse::Create { window }
        })
    }

    /// A window over the whole of the audience's screen, when there is one
    /// beside the page's own.
    fn open(main: &WebviewWindow, features: NewWindowFeatures) -> Option<WebviewWindow> {
        let app = main.app_handle();
        let here = main.current_monitor().ok().flatten();
        let screens = main.available_monitors().ok()?;
        let at = Screen::audience(&screens, here.as_ref())?;
        // One at a time: a page that went without a word left its own behind.
        Self::over(app);
        let slides = app.state::<Self>();
        let opened = slides.opened.fetch_add(1, Ordering::Relaxed);
        let blank = WebviewUrl::External("about:blank".parse().ok()?);
        let window = WebviewWindowBuilder::new(app, format!("slides-{opened}"), blank)
            .window_features(features)
            .on_navigation(|to| to.as_str() == "about:blank")
            .title("LosOS")
            .decorations(false)
            .build()
            .ok()?;
        let under = here
            .as_ref()
            .is_some_and(|here| Screen::of(here) == Screen::of(&screens[at]));
        if let Some(free) = (0..screens.len()).find(|other| under && *other != at) {
            slides.aside.store(true, Ordering::Relaxed);
            Self::fill(main, &screens[free], free);
        }
        Self::fill(&window, &screens[at], at);
        Some(window)
    }

    /// Full screen on `screen`. Under Wayland only GTK can name it, by its
    /// place in the desktop's list.
    #[cfg(target_os = "linux")]
    fn fill(window: &WebviewWindow, _screen: &Monitor, at: usize) {
        use gtk::prelude::{GtkWindowExt, WidgetExt};
        let own = window.gtk_window().ok();
        let place = i32::try_from(at).ok();
        if let (Some(own), Some(place)) = (own, place) {
            if let Some(display) = WidgetExt::screen(&own) {
                own.fullscreen_on_monitor(&display, place);
            }
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn fill(window: &WebviewWindow, screen: &Monitor, _at: usize) {
        let _ = window.set_position(*screen.position());
        let _ = window.set_fullscreen(true);
    }

    /// The page stopped presenting, or left.
    pub(crate) fn over(app: &AppHandle) {
        for (label, window) in app.webview_windows() {
            if label.starts_with("slides-") {
                let _ = window.destroy();
            }
        }
        let aside = app.state::<Self>().aside.swap(false, Ordering::Relaxed);
        if let Some(main) = app.get_webview_window("main").filter(|_| aside) {
            let _ = main.set_fullscreen(false);
        }
    }
}

/// One screen, as far as the choice goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Screen {
    place: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    built_in: bool,
}

impl Screen {
    /// Which of `screens` people watch: never a laptop's own panel, then the
    /// one with the most pixels, then the one the page is not on.
    fn audience(screens: &[Monitor], here: Option<&Monitor>) -> Option<usize> {
        let seen: Vec<Self> = screens.iter().map(Self::of).collect();
        Self::chosen(&seen, here.map(Self::of))
    }

    fn of(monitor: &Monitor) -> Self {
        let name = monitor.name().map_or("", String::as_str);
        Self {
            place: *monitor.position(),
            size: *monitor.size(),
            built_in: ["eDP", "LVDS", "DSI", "Built-in"]
                .iter()
                .any(|panel| name.starts_with(panel)),
        }
    }

    fn chosen(screens: &[Self], here: Option<Self>) -> Option<usize> {
        let better = |screen: &Self| {
            let pixels = u64::from(screen.size.width) * u64::from(screen.size.height);
            (!screen.built_in, pixels, Some(*screen) != here)
        };
        (screens.len() > 1)
            .then(|| {
                (0..screens.len())
                    .rev()
                    .max_by_key(|at| better(&screens[*at]))
            })
            .flatten()
    }
}

#[cfg(test)]
mod tests;
