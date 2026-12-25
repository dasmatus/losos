//! Tor and I2P addresses for the boxes this edge routes
//! (`losos.edgeGateway.hidden.*`, `modules/edge-hidden.nix`).
//!
//! The registrar keeps no Tor or I2P state. On every reconcile it writes the
//! list of live boxes to `<dir>/services.json`; `losos-hidden-sync`
//! (`modules/hidden-lib.nix`) turns that into an onion service and an I2P
//! server tunnel per box, reloads the daemons and writes the addresses they
//! made to `addresses.json`. The registrar reads that back to route each
//! address to its box ([`crate::config::hidden_routes`], served to Traefik
//! with the other routes) and to hand a
//! box its own addresses on its heartbeat.
//!
//! Every service points at the same two loopback ports, Traefik's
//! `losos-hidden` and `losos-hidden-tls` entry points: the Host header the
//! visitor's browser sends picks the box, and only routers for these
//! addresses listen there. So nobody on the internet can ask the public
//! entry points for an onion name, which would tell them which edge serves
//! it, and nobody on Tor can reach a box by another box's name.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The file the registrar writes in `--hidden-dir`.
pub const SERVICES_FILE: &str = "services.json";
/// Traefik's entry points for what Tor and I2P deliver (`modules/edge.nix`).
pub const PLAIN_ENTRY_POINT: &str = "losos-hidden";
pub const TLS_ENTRY_POINT: &str = "losos-hidden-tls";

/// `serve --hidden-dir DIR [--hidden-addresses FILE] [--hidden-http-port N]
/// [--hidden-https-port N]`.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(dir, addresses_file), build)]
pub struct HiddenOpts {
    dir: String,
    addresses_file: String,
    /// Where Tor and I2P deliver port 80 of an address: Traefik's
    /// `losos-hidden` entry point.
    http_port: u16,
    /// And port 443: `losos-hidden-tls`.
    https_port: u16,
}

/// A box's addresses. Either may be missing: that network is off, or its
/// daemon has not made the address yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Addresses {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    i2p: Option<String>,
}

impl Addresses {
    /// Both names, the ones there are, for a Host rule.
    #[must_use]
    pub fn hosts(&self) -> Vec<String> {
        self.tor.iter().chain(self.i2p.iter()).cloned().collect()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tor.is_none() && self.i2p.is_none()
    }

    /// Only the names that look like what they claim to be.
    #[must_use]
    pub fn checked(self) -> Self {
        Addresses {
            tor: self.tor.filter(|n| valid_onion(n)),
            i2p: self.i2p.filter(|n| valid_b32(n)),
        }
    }
}

/// A v3 onion name: 56 base32 characters and `.onion`.
#[must_use]
pub fn valid_onion(name: &str) -> bool {
    name.strip_suffix(".onion")
        .is_some_and(|label| label.len() == 56 && label.bytes().all(base32_char))
}

/// An I2P destination's hash name: 52 base32 characters and `.b32.i2p`.
#[must_use]
pub fn valid_b32(name: &str) -> bool {
    name.strip_suffix(".b32.i2p")
        .is_some_and(|label| label.len() == 52 && label.bytes().all(base32_char))
}

fn base32_char(b: u8) -> bool {
    b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b)
}

#[derive(Serialize)]
struct Service<'a> {
    id: &'a str,
    http: u16,
    https: u16,
}

/// The list `losos-hidden-sync` reads: one service per box, sorted, each to
/// the two entry points.
#[must_use]
pub fn services_json(ids: &[&str], opts: &HiddenOpts) -> String {
    let mut ids: Vec<&str> = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let list: Vec<Service<'_>> = ids
        .into_iter()
        .map(|id| Service {
            id,
            http: opts.http_port,
            https: opts.https_port,
        })
        .collect();
    let mut text = serde_json::to_string_pretty(&list).unwrap_or_else(|_| "[]".to_string());
    text.push('\n');
    text
}

/// `addresses.json` as `losos-hidden-sync` writes it, with every name that
/// does not look right dropped and boxes with none left out. Anything
/// unreadable is no addresses: the file is rewritten every half minute.
#[must_use]
pub fn parse_addresses(text: &str) -> BTreeMap<String, Addresses> {
    serde_json::from_str::<BTreeMap<String, Addresses>>(text)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, a)| (id, a.checked()))
        .filter(|(_, a)| !a.is_empty())
        .collect()
}

/// [`parse_addresses`] of the file, or none when it is not there yet.
pub async fn read_addresses(file: &Path) -> BTreeMap<String, Addresses> {
    match tokio::fs::read_to_string(file).await {
        Ok(text) => parse_addresses(&text),
        Err(_) => BTreeMap::new(),
    }
}

#[cfg(test)]
mod tests;
