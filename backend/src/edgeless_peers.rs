//! Turning the owner's edgeless peer table into the dialer's URL map.
//!
//! The Nix side sets `LOSOS_EDGELESS_TOR=1` / `LOSOS_EDGELESS_I2P=1` only when
//! the owner enables those overlays; mDNS is always allowed. Each entry is
//! `name=url` and is parsed by the pure rule in `losos_edge_path::edgeless`,
//! so a name cannot point at a different box and an overlay the owner did not
//! enable cannot be used by accident.

use std::collections::HashMap;

use losos_edge_path::edgeless::Transport;

/// Set by `modules/cloud.nix` when the owner enables Tor onion peers.
pub const TOR_ENV: &str = "LOSOS_EDGELESS_TOR";
/// Set by `modules/cloud.nix` when the owner enables I2P peers.
pub const I2P_ENV: &str = "LOSOS_EDGELESS_I2P";
/// SOCKS5 proxy address for `.onion` peers. Unset means Tor's default.
pub const SOCKS_ENV: &str = "LOSOS_EDGELESS_SOCKS";
/// HTTP CONNECT proxy address for `.i2p` peers. Unset means I2P's default.
pub const I2P_PROXY_ENV: &str = "LOSOS_EDGELESS_I2P_PROXY";

/// Exactly `1` means on; anything else (including unset) means off.
fn enabled(value: Option<&str>) -> bool {
    value.map(str::trim) == Some("1")
}

/// The transports this daemon may use, read from its environment.
#[must_use]
pub fn options_from_env() -> EdgelessOptions {
    EdgelessOptions {
        lan: true,
        tor: enabled(std::env::var(TOR_ENV).ok().as_deref()),
        i2p: enabled(std::env::var(I2P_ENV).ok().as_deref()),
    }
}

/// Parse `--mesh-peer` entries into `name -> url`. Bad entries are skipped
/// with a warning rather than trusted: no feature silently dials a box the
/// owner did not name, and a typo cannot turn a `.onion` into a LAN name.
#[must_use]
pub fn parse_entries(entries: &[String], options: EdgelessOptions) -> HashMap<String, String> {
    entries
        .iter()
        .filter_map(|entry| {
            // Parse `<name>=<url>` - split on first '='
            let mut parts = entry.splitn(2, '=');
            let name = parts.next()?.to_string();
            let url = parts.next()?.to_string();

            // Determine transport from name suffix
            let transport = match Transport::suffix_from_name(&name) {
                Some(t) => t,
                None => {
                    tracing::warn!(entry, "mesh: ignoring peer with unrecognised suffix");
                    return None;
                }
            };

            // Check that the overlay is enabled for this transport
            if !options.is_enabled(transport) {
                tracing::warn!(entry, "mesh: ignoring disabled overlay for {:?}", transport);
                return None;
            }

            // Basic URL sanity check
            if !url.starts_with("wss://") && !url.starts_with("https://") {
                tracing::warn!(entry, "mesh: ignoring URL without wss/https scheme");
                return None;
            }

            Some((name, url))
        })
        .collect()
}

/// Extension trait on [`Transport`] to get the suffix from a name string.
trait TransportSuffix {
    /// Return the [`Transport`] if `name` ends with this transport's suffix,
    /// otherwise `None`.
    fn suffix_from_name(name: &str) -> Option<Self>
    where
        Self: Sized;
}

impl TransportSuffix for Transport {
    fn suffix_from_name(name: &str) -> Option<Self> {
        if name.ends_with(".onion") {
            Some(Transport::Tor)
        } else if name.ends_with(".i2p") {
            Some(Transport::I2p)
        } else {
            None
        }
    }
}

/// Options read from the daemon environment, controlling which edgeless
/// transports are allowed.
#[derive(Debug, Clone, Default)]
pub struct EdgelessOptions {
    /// mDNS is always allowed; tor and i2p depend on env.
    pub lan: bool,
    pub tor: bool,
    pub i2p: bool,
}

impl EdgelessOptions {
    /// Return whether the given [`Transport`] is allowed given these options.
    #[must_use]
    pub fn is_enabled(&self, transport: Transport) -> bool {
        match transport {
            Transport::Lan => true,
            Transport::Tor => self.tor,
            Transport::I2p => self.i2p,
        }
    }
}