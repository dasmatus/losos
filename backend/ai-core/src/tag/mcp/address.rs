//! Which addresses an MCP server may live on: this machine and its own
//! network, never a public one.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::net::{IpAddr, Ipv4Addr};

/// A host as a url names it, an IPv6 one with or without its brackets.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct HostName<'a>(&'a str);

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
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Resolved(Vec<IpAddr>);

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
mod tests;
