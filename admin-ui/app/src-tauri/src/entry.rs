//! Checking a box's certificate before the window opens anything of it.

use std::path::Path;

use losos::app::{Client, Pin, Probe};
use losos::problem::Problem;
use tauri::WebviewWindow;

use crate::{saved, Failure};

/// The way into a box.
pub(crate) struct Entry;

impl Entry {
    /// Check `url`'s certificate against the saved or the just `accepted`
    /// one, and remember the box.
    pub(crate) fn check(
        client: &Client,
        boxes: &Path,
        url: &str,
        accepted: Option<&str>,
    ) -> Result<Probe, Failure> {
        let list = saved::load(boxes);
        let probe = client.check(url, accepted.or(saved::pin_for(&list, url)))?;
        if let (Some(saved), Some(cert)) = (
            saved::pin_for(&list, &probe.url),
            probe.certificate.as_deref(),
        ) {
            if !Pin::same(saved, cert) {
                return Err(Failure::from(Problem::new(
                    "losos::certificate_changed",
                    losos::tr!("tui.login.certChanged2", url = &probe.url),
                )));
            }
        }
        saved::remember(boxes, &probe.url, probe.certificate.clone())
            .map_err(|e| Failure::new("losos::saved", e.to_string()))?;
        Ok(probe)
    }

    /// Point the window at a web address.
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
            .map_err(|e| Failure::new("losos::navigate", e.to_string()))
    }
}
