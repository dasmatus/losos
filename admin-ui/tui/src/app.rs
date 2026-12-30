//! The API the LosOS app drives: find boxes, check a box's certificate
//! before its web view opens, list what the keychain holds.
//!
//! - [`Client::probe`]: reach a box anonymously, learn its certificate.
//! - [`Client::check`]: probe plus the certificate guard; a confirmed
//!   certificate is the caller's to remember.
//! - [`Client::discover`]: boxes announcing `_losos._tcp`, not saved yet.
//! - [`Client::hosts`]: every host the keychain holds.
//! Sign-in is `losos auth login`, run by [`Program`].

use super::vault::HostRecord;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;

use crate::discover::{self, Found};
use crate::keychain::Keychain;
use crate::problem::{Problem, Result};
use crate::tr;
use crate::vault::{normalize_url, HostKind, Vault};

mod check;
mod edges;
mod pin;
mod program;
mod running;
mod session;
mod syncing;
#[cfg(test)]
mod tests;
pub use edges::EdgeBoxes;
pub use pin::Pin;
pub use program::Program;
pub use running::{Running, Stop};
pub use syncing::{Kept, Phone, Syncing, Window};

/// One host the keychain holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(url, signed_in, pinned), copy(kind), new)]
#[serde(rename_all = "camelCase")]
pub struct Host {
    url: String,
    kind: HostKind,
    /// A box with a `LosOS` Login session in the keychain, from this app or
    /// the terminal client.
    signed_in: bool,
    /// The pinned certificate's SHA-256, hex, for a self-signed box.
    pinned: Option<String>,
}

/// What a box showed before any sign-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(url, certificate, pinned), set(pinned, changed), take(certificate))]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    /// The address as the keychain spells it.
    url: String,
    /// The certificate's SHA-256, hex, when no public authority vouches
    /// for it. The person confirms this one before signing in.
    certificate: Option<String>,
    /// The certificate pinned at an earlier sign-in, if any.
    pinned: Option<String>,
    /// The box shows another certificate than the pinned one.
    changed: bool,
    #[serde(skip)]
    certificate_der: Option<Vec<u8>>,
}

/// The app's handle on the keychain and the boxes in it.
pub struct Client {
    keychain: Arc<dyn Keychain + Send + Sync>,
}

impl Client {
    pub fn new(keychain: Arc<dyn Keychain + Send + Sync>) -> Client {
        Client { keychain }
    }

    fn vault(&self) -> Vault {
        Vault::new(self.keychain.clone())
    }

    /// Boxes announcing `_losos._tcp` on this network that the keychain
    /// does not hold yet, found by mDNS for `window_ms` (half a second to
    /// five). Nothing about a box is trusted for being found: the app
    /// still probes it and shows its certificate, as for a typed address.
    /// # Errors
    /// When the mDNS socket cannot be opened.
    pub fn discover(&self, window_ms: u64) -> Result<Vec<Found>> {
        let window = Duration::from_millis(window_ms.clamp(500, 5_000));
        self.unsaved(discover::Browse::browse(window))
    }

    /// [`Client::discover`] asking `target` instead of the mDNS group, for
    /// tests and for a network whose responder sits on one address.
    /// # Errors
    /// When the socket cannot be opened.
    pub fn discover_at(&self, target: SocketAddr, window_ms: u64) -> Result<Vec<Found>> {
        let window = Duration::from_millis(window_ms.clamp(50, 5_000));
        let found = discover::Browse::browse_at(target, window).unwrap_or_default();
        self.unsaved(found)
    }

    fn unsaved(&self, found: Vec<Found>) -> Result<Vec<Found>> {
        let saved: Vec<String> = self
            .vault()
            .list_hosts()?
            .into_iter()
            .map(HostRecord::into_url)
            .collect();
        Ok(found
            .into_iter()
            .filter(|f| normalize_url(f.url()).is_ok_and(|u| !saved.contains(&u)))
            .collect())
    }

    /// Every host the keychain holds, boxes and edges alike.
    /// # Errors
    /// When the keychain cannot be read.
    pub fn hosts(&self) -> Result<Vec<Host>> {
        Ok(self
            .vault()
            .list_hosts()?
            .into_iter()
            .map(|h| Host {
                signed_in: h.login_session(),
                url: h.url().clone(),
                kind: h.kind(),
                pinned: h.into_tls_pin(),
            })
            .collect())
    }
}

fn parse(raw: &str) -> Result<String> {
    normalize_url(raw).map_err(|e| Problem::new("losos::url", tr!("tui.app.badUrl", detail = e)))
}
