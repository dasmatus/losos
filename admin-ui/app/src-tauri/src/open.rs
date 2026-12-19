//! Opening a box: the certificate check against what was saved, and the
//! navigation once the window is held to it.

use std::path::Path;

use losos::app::{Client, Pin, Probe};
use losos::problem::Problem;
use tauri::WebviewWindow;

use crate::{saved, Failure};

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
        let kept = saved::pin_for(&list, &probe.url);
        let changed = match (kept, probe.certificate.as_deref()) {
            (Some(kept), Some(shown)) => !Pin::same(kept, shown),
            (Some(_), None) => true,
            (None, _) => false,
        };
        if changed {
            return Err(Failure::from(Problem::new(
                "losos::certificate_changed",
                losos::tr!("tui.login.certChanged2", url = &probe.url),
            )));
        }
        saved::remember(boxes, &probe.url, probe.certificate.clone())
            .map_err(|error| Failure::new("losos::saved", error.to_string()))?;
        Ok(probe)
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
        window
            .navigate(parsed)
            .map_err(|error| Failure::new("losos::navigate", error.to_string()))
    }
}
