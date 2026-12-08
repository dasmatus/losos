//! Edgeless peer addresses: reaching another box without an edge.
//!
//! An edgeless box has no registrar and no tunnel. Every feature that needs
//! another box still uses the same `/mesh/v1/link` WebSocket and the same
//! signed, pinned box key as the edge-backed path; only the *address* changes.
//! A name resolves to one of three transports, all of which avoid a
//! per-feature proxy:
//!
//! * `<name>.local` over mDNS, on the box's own network only;
//! * a Tor onion service, `<name>.onion`, reached over the local Tor SOCKS
//!   proxy (six relays already carry the traffic, so an edge in front of it
//!   adds little);
//! * an I2P destination, `<name>.i2p`, reached over I2P's local HTTP proxy.
//!
//! This module is pure: it validates what the owner may put in the peer table
//! and says which transports an edgeless box may use. The I/O — the SOCKS
//! dial, the mDNS browse and the onion service — lives in the backend and the
//! Nix modules. Keeping the rule here makes the same decision on the box and
//! in the admin UI.
//!
//! Nothing here claims the Tor or I2P overlay is configured: [`Transport`]
//! only names the address's kind. Publishing an onion service or an I2P
//! destination needs a local daemon, and that daemon is off unless the owner
//! opts in (`losos.edgelessOverlays.tor` / `.i2p`).

use serde::{Deserialize, Serialize};

/// The three transports an edgeless peer can use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Transport {
    /// mDNS: only reachable from a box on the same network.
    Lan,
    /// A Tor onion service, dialled through Tor's SOCKS proxy.
    Tor,
    /// An I2P destination, dialled through I2P's HTTP proxy.
    I2p,
}

impl Transport {
    /// The suffix a peer name carries for this transport, or `None` for
    /// mDNS. DNS labels are lower case, as they go into URLs and sockets.
    #[must_use]
    pub const fn suffix(self) -> Option<&'static str> {
        match self {
            Transport::Lan => None,
            Transport::Tor => Some(".onion"),
            Transport::I2p => Some(".i2p"),
        }
    }

    /// The kind reported in the admin page and the peer table.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Transport::Lan => "lan",
            Transport::Tor => "tor",
            Transport::I2p => "i2p",
        }
    }
}