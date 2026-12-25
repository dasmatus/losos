//! Which addresses an MCP server may live on: this machine and its own
//! network, never a public one.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::net::{IpAddr, Ipv4Addr};

/// A host as a url names it, an IPv6 one with or without its brackets.
#[derive(Debug, Clone, Copy)]
pub struct HostName<'a>(pub &'a str);

impl HostName<'_> {
    fn bare(self) -> String {
        let lower = self.0.to_ascii_lowercase();
        lower.trim_start_matches('[').trim_end_matches(']').into()
    }

    /// The address, when the host is written as one.
    pub(super) fn literal(self) -> Option<IpAddr> {
        self.bare().parse().ok()
    }

    /// `localhost` or a name under `.localhost`, which RFC 6761 keeps for
    /// loopback.
    pub(super) fn is_loopback_name(self) -> bool {
        let bare = self.bare();
        bare == "localhost" || bare.ends_with(".localhost")
    }

    /// Such a name, or a loopback address (an IPv4 one mapped into IPv6
    /// included).
    #[must_use]
    pub fn is_loopback(self) -> bool {
        self.is_loopback_name()
            || self
                .literal()
                .is_some_and(|ip| ip.to_canonical().is_loopback())
    }
}

/// The addresses a host resolved to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved(pub Vec<IpAddr>);

impl Resolved {
    /// Loopback, private (RFC 1918), link-local and unique-local addresses
    /// are local; every other one is not. An IPv4 address mapped into IPv6
    /// is judged as the one it wraps.
    #[must_use]
    pub fn is_local(ip: IpAddr) -> bool {
        match ip.to_canonical() {
            IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local(),
            IpAddr::V6(v6) => {
                v6.is_loopback() || v6.is_unique_local() || v6.is_unicast_link_local()
            }
        }
    }

    /// The one address to dial. Every address must be local: a single
    /// public one refuses the whole host.
    pub(super) fn pinned(self, host: HostName<'_>) -> Result<IpAddr, String> {
        let first = self.0.first().copied();
        let Some(first) = first.or_else(|| {
            host.is_loopback()
                .then_some(IpAddr::V4(Ipv4Addr::LOCALHOST))
        }) else {
            return Err("the MCP host did not resolve".into());
        };
        match self.0.into_iter().find(|ip| !Self::is_local(*ip)) {
            Some(bad) => Err(format!(
                "the MCP host resolves to a non-local address ({bad}); only local/self-hosted MCP endpoints are allowed"
            )),
            None => Ok(first),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_is_told_by_name_and_by_address() {
        for here in [
            "127.0.0.1",
            "[::1]",
            "::1",
            "localhost",
            "foo.localhost",
            "::ffff:127.0.0.1",
        ] {
            assert!(HostName(here).is_loopback(), "{here}");
        }
        for elsewhere in ["mcp.example.org", "192.168.1.4", "notlocalhost"] {
            assert!(!HostName(elsewhere).is_loopback(), "{elsewhere}");
        }
    }

    #[test]
    fn one_public_address_refuses_the_host() {
        let ips = |list: &[&str]| Resolved(list.iter().map(|ip| ip.parse().unwrap()).collect());
        let host = HostName("mcp.lan");
        let pinned = ips(&["10.0.0.5", "fd12::1"]).pinned(host);
        assert_eq!(pinned, Ok("10.0.0.5".parse().unwrap()));
        let mixed = ips(&["10.0.0.5", "8.8.8.8"]).pinned(host).unwrap_err();
        assert!(mixed.contains("(8.8.8.8)"), "{mixed}");
        assert!(ips(&[]).pinned(host).is_err());
        let own = ips(&[]).pinned(HostName("app.localhost"));
        assert_eq!(own, Ok(IpAddr::V4(Ipv4Addr::LOCALHOST)));
    }

    #[test]
    fn only_the_boxs_own_networks_are_local() {
        let local = |ip: &str| Resolved::is_local(ip.parse().unwrap());
        for ip in [
            "127.1.2.3",
            "172.31.0.1",
            "169.254.1.1",
            "fe80::1",
            "fc00::1",
            "::ffff:10.0.0.1",
        ] {
            assert!(local(ip), "{ip}");
        }
        for ip in [
            "0.0.0.0",
            "::",
            "100.64.0.1",
            "224.0.0.1",
            "192.0.2.1",
            "::ffff:8.8.8.8",
            "fec0::1",
        ] {
            assert!(!local(ip), "{ip}");
        }
    }
}
