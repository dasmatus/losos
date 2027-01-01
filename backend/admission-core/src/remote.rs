//! The address a request is attributed to.

use alloc::string::{String, ToString};
use core::net::IpAddr;

/// Finds it.
#[derive(Debug, Clone, Copy)]
pub struct Remote;

impl Remote {
    /// The client's address from the connection's `peer` and nginx's
    /// `X-Real-IP`.
    // The listener is loopback only, so the peer is nginx and the client is
    // whatever nginx put in the header (it overwrites what the client sent).
    // Anything else, the VM tests or curl on the box, is the peer.
    #[must_use]
    pub fn of(peer: Option<IpAddr>, real_ip: Option<&str>) -> String {
        peer.filter(IpAddr::is_loopback)
            .and_then(|_| real_ip?.trim().parse::<IpAddr>().ok())
            .or(peer)
            .map_or_else(|| "unknown".to_string(), |address| address.to_string())
    }
}
