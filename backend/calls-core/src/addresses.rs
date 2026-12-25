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
mod tests {
    use super::*;

    impl Addresses {
        fn ip(text: &str) -> IpAddr {
            text.parse().unwrap()
        }
    }

    #[test]
    fn one_address_is_bound_and_offered() {
        let (lan, seen) = (Addresses::ip("192.168.1.5"), Addresses::ip("203.0.113.9"));
        let read = Addresses::bind_and_offered;
        assert_eq!(read("192.168.1.5"), Ok((lan, lan)));
        assert_eq!(read("192.168.1.5=203.0.113.9"), Ok((lan, seen)));
        let six = Addresses::ip("2001:db8::7");
        assert_eq!(read("2001:db8::7=203.0.113.9"), Ok((six, seen)));
    }

    #[test]
    fn a_wrong_address_is_named() {
        let read = |text| Addresses::bind_and_offered(text).unwrap_err();
        assert_eq!(read("box"), "box: invalid IP address syntax");
        assert_eq!(read("192.168.1.5="), ": invalid IP address syntax");
        assert_eq!(read("192.168.1.5=1=2"), "1=2: invalid IP address syntax");
        assert!(Addresses::bind_and_offered("192.168.1.5:7882").is_err());
    }

    #[test]
    fn a_persons_token_goes_to_loopback_only() {
        let read = Addresses::loopback;
        assert_eq!(read("127.0.0.1:8008"), Ok("127.0.0.1:8008".into()));
        assert_eq!(read("[::1]:8008"), Ok("[::1]:8008".into()));
        for text in ["192.168.1.5:8008", "127.0.0.1", "localhost:8008"] {
            let error = format!("{text}: not a loopback address and port");
            assert_eq!(read(text), Err(error));
        }
    }

    #[test]
    fn the_clusters_interfaces_are_not_offered() {
        for name in ["lo", "docker0", "veth1a2b", "cni0", "vxlan.calico"] {
            assert!(!Addresses::reachable(name), "{name}");
        }
        for name in ["enp3s0", "eth0", "wlan0", "wg0"] {
            assert!(Addresses::reachable(name), "{name}");
        }
    }
}
