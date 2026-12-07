//! Turning the owner's edgeless peer table into the dialer's URL map.
//!
//! The Nix side sets `LOSOS_EDGELESS_TOR=1` / `LOSOS_EDGELESS_I2P=1` only when
//! the owner opts in to those overlays; mDNS is always allowed. Each entry is
//! `name=url` and is parsed by the pure rule in `losos_edge_path::edgeless`,
//! so a name cannot point at a different box and an overlay the owner did not
//! enable cannot be used by accident.

use std::collections::HashMap;

use losos_edge_path::edgeless::{parse_peer, EdgelessOptions};

/// Set by `modules/edgeless.nix` when the owner enables Tor onion peers.
pub const TOR_ENV: &str = "LOSOS_EDGELESS_TOR";
/// Set by `modules/edgeless.nix` when the owner enables I2P peers.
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
        .filter_map(|entry| match parse_peer(entry, options) {
            Some(peer) => Some((peer.name, peer.url)),
            None => {
                tracing::warn!(entry, "mesh: ignoring an invalid or disabled peer address");
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_exactly_one_enables_an_overlay() {
        assert!(enabled(Some("1")));
        assert!(!enabled(None));
        assert!(!enabled(Some("yes")));
        assert!(!enabled(Some("0")));
    }

    #[test]
    fn invalid_entries_are_dropped_and_valid_ones_kept() {
        let entries = vec![
            "kitchenbox.local=https://kitchenbox.local".to_string(),
            "kitchenbox.local=wss://somewhere.else".to_string(),
        ];
        let urls = parse_entries(&entries, EdgelessOptions::default());
        assert_eq!(urls.len(), 1);
        assert_eq!(
            urls.get("kitchenbox.local").map(String::as_str),
            Some("https://kitchenbox.local")
        );
    }
}
