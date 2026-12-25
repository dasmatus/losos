//! Looking at a box before it is trusted.

use super::super::vault::HostRecord;
use super::{parse, pin, Client, Probe};
use crate::envelope::unreachable;
use crate::http::{Http, HttpError, Trust};
use crate::problem::{Problem, Result};
use crate::tr;
use pin::Pin;

impl Client {
    /// Reach the box anonymously and learn its certificate. Sends no token.
    /// # Errors
    /// When the address is not a URL or the box cannot be reached.
    pub fn probe(&self, raw: &str) -> Result<Probe> {
        let url = parse(raw)?;
        let http = Http::new(Trust::FirstUse);
        http.get(&format!("{url}/api/health"), "application/json")
            .map_err(|e| match e {
                HttpError::Unreachable(detail) | HttpError::NoConnection(detail) => Problem::new(
                    "losos::unreachable",
                    tr!("tui.login.unreachable", url = &url, detail = detail),
                ),
                other @ HttpError::CertificateChanged => unreachable(&url, other),
            })?;
        let certificate = http.taken_certificate();
        let certificate_der = if certificate.is_some() {
            http.taken_certificate_der()
        } else {
            None
        };
        let pinned = self
            .vault()
            .get_host(&url)?
            .and_then(HostRecord::into_tls_pin);
        let changed =
            matches!((&pinned, &certificate), (Some(old), Some(new)) if !Pin::same(old, new));
        Ok(Probe {
            url,
            certificate,
            pinned,
            changed,
            certificate_der,
        })
    }

    /// The guard the app runs before it opens a box's web UI; a confirmed
    /// certificate is the caller's to remember.
    /// # Errors
    /// When the box cannot be reached or its certificate changed.
    pub fn check(&self, raw: &str, accepted: Option<&str>) -> Result<Probe> {
        let probe = self.probe(raw)?;
        let url = probe.url.clone();
        if probe.changed {
            return Err(Problem::new(
                "losos::certificate_changed",
                tr!("tui.login.certChanged2", url = &url),
            )
            .help(tr!("tui.login.changed4", url = &url))
            .exit(2));
        }
        if let Some(pin) = probe.certificate.as_deref() {
            let pinned = probe
                .pinned
                .as_deref()
                .is_some_and(|old| Pin::same(old, pin));
            let confirmed = accepted.is_some_and(|said| Pin::same(said, pin));
            if !pinned && !confirmed {
                return Err(Problem::new(
                    "losos::certificate_unconfirmed",
                    tr!("tui.app.confirmCertificate", url = &url),
                )
                .exit(2));
            }
        }
        Ok(probe)
    }
}
