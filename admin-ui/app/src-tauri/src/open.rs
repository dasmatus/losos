//! Opening a box: the certificate check against what was saved, and the
//! navigation once the window is held to it.

use std::path::Path;

use losos::app::{Client, Pin, Probe};
use losos::problem::Problem;
use tauri::{Manager, WebviewWindow};

use crate::desk::{Desk, Place};
use crate::guard::Guard;
use crate::window::Window;
use crate::{saved, Failure, Shared};

pub(crate) struct Open;

impl Open {
    /// Probe `url`, refuse a certificate other than the saved one (a
    /// publicly signed one included), and remember what passed.
    /// # Errors
    /// When the box cannot be reached, or its certificate changed or was
    /// not confirmed.
    pub(crate) fn check(
        client: &Client,
        boxes: &Path,
        url: &str,
        accepted: Option<&str>,
    ) -> Result<Probe, Failure> {
        let list = saved::load(boxes);
        let saved_pin = saved::pin_for(&list, url);
        let probe = client.check(url, accepted.or(saved_pin))?;
        let kept = saved::pin_for(&list, probe.url());
        let changed = match (kept, probe.certificate().as_deref()) {
            (Some(kept), Some(shown)) => !Pin::same(kept, shown),
            (Some(_), None) => true,
            (None, _) => false,
        };
        if changed {
            return Err(Failure::from(Problem::new(
                "losos::certificate_changed",
                losos::tr!("tui.login.certChanged2", url = probe.url()),
            )));
        }
        saved::remember(boxes, probe.url(), probe.certificate().clone())
            .map_err(|error| Failure::new("losos::saved", error.to_string()))?;
        Ok(probe)
    }

    /// Check the box at `url`, hold the window to its certificate and show
    /// its own web UI; with no session that is `LosOS` Login.
    /// # Errors
    /// Those of [`Open::check`], or when the window cannot be held.
    pub(crate) fn enter(
        window: &WebviewWindow,
        url: &str,
        accepted: Option<&str>,
    ) -> Result<(), Failure> {
        let shared = window.state::<Shared>();
        let probe = Open::check(&shared.client, &shared.boxes, url, accepted)?;
        // Every connection the page makes is checked again, by the gate.
        window.state::<Guard>().hold(window, &probe)?;
        window.state::<Desk>().begin(Some(Place::new(
            probe.url().clone(),
            probe.certificate().clone(),
        )));
        Open::navigate(window, probe.url())
    }

    /// A debug build opens the box named in its environment, for a test that
    /// cannot press buttons.
    pub(crate) fn named(window: &WebviewWindow) {
        let named = std::env::var("LOSOS_APP_BOX").ok();
        let Some(url) = named.filter(|_| cfg!(debug_assertions)) else {
            return;
        };
        let window = window.clone();
        std::thread::spawn(move || {
            // Its own page first, as when a person picks a box there.
            std::thread::sleep(std::time::Duration::from_secs(3));
            let shown = window.state::<Shared>().client.probe(&url).ok();
            let accepted = shown.and_then(Probe::into_certificate);
            if let Err(refused) = Open::enter(&window, &url, accepted.as_deref()) {
                eprintln!("losos: {refused:?}");
            }
        });
    }

    /// Navigate the window to the box's web address.
    /// # Errors
    /// When it is not an http or https address, or the web view refuses.
    pub(crate) fn navigate(window: &WebviewWindow, url: &str) -> Result<(), Failure> {
        let parsed: tauri::Url = url
            .parse()
            .map_err(|_| Failure::new("losos::bad_url", "The box's address is not a URL"))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(Failure::new(
                "losos::bad_url",
                "Only a web address can be opened",
            ));
        }
        Window::title(window, "LosOS")?;
        Window::grow(window);
        window
            .navigate(parsed)
            .map_err(|error| Failure::new("losos::navigate", error.to_string()))
    }
}
