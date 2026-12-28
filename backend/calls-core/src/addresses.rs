//! The addresses the SFU takes media on and asks the homeserver at.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use core::net::{IpAddr, SocketAddr};

/// Reads the addresses of the command line and picks among the box's own.
pub struct Addresses;

impl Addresses {
    /// `--address`: the address to bind and the one browsers are told, `IP`
    /// for both or `IP=OFFERED`.
    /// # Errors
    /// When either is not an IP address.
    pub fn bind_and_offered(text: &str) -> Result<(IpAddr, IpAddr), String> {
        let (bind, offered) = text.split_once('=').unwrap_or((text, text));
        let read = |one: &str| {
            one.parse::<IpAddr>()
                .map_err(|error| format!("{one}: {error}"))
        };
        Ok((read(bind)?, read(offered)?))
    }

    /// A homeserver address on loopback, the one place the SFU's question
    /// about a room may go: a person's token never leaves the box.
    /// # Errors
    /// When `text` is not a loopback address with a port.
    pub fn loopback(text: &str) -> Result<String, String> {
        match text.parse::<SocketAddr>() {
            Ok(addr) if addr.ip().is_loopback() => Ok(text.to_owned()),
            _ => Err(format!("{text}: not a loopback address and port")),
        }
    }

    /// Whether a browser could reach the interface `name`: not one of the
    /// meshes' overlays, a container bridge or a veth.
    #[must_use]
    pub fn reachable(name: &str) -> bool {
        ![
            "cali", "vxlan", "tunl", "flannel", "cni", "kube", "docker", "podman", "veth", "virbr",
            "lo",
        ]
        .iter()
        .any(|prefix| name.starts_with(prefix))
    }
}

#[cfg(test)]
mod tests;
