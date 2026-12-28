//! What a `ResolveService` reply says about one edge.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::net::IpAddr;
use losos_edge_path::Advert;
use serde_json::Value;

/// A `ResolveService` reply's parameters: `{services: [{priority, weight,
/// port, hostname, canonicalName?, addresses?: [{ifindex?, family, address:
/// [byte, …]}]}], txt?: [string], canonical, flags}`.
#[derive(Debug, Clone, Copy)]
pub struct Resolved<'a> {
    parameters: &'a Value,
}

impl<'a> Resolved<'a> {
    /// The [`Advert`] for the instance `name`, from the first service, since
    /// an edge publishes a single SRV record. `None` for anything malformed
    /// (no service, port, hostname or usable address, a `txt` that is not a
    /// list), so a broken advert is skipped rather than dialled.
    #[must_use]
    pub fn advert(name: &str, parameters: &'a Value) -> Option<Advert> {
        let reply = Resolved { parameters };
        let service = parameters.get("services")?.as_array()?.first()?;
        let port = u16::try_from(service.get("port")?.as_u64()?)
            .ok()
            .filter(|port| *port != 0)?;
        let host = service
            .get("hostname")?
            .as_str()?
            .trim_end_matches('.')
            .to_string();
        if host.is_empty() {
            return None;
        }
        let address = Self::address(service)?.to_string();
        let txt = reply.txt()?;
        Some(
            Advert::build()
                .name(name.to_string())
                .host(host)
                .address(address)
                .port(port)
                .url(Self::record(&txt, "url"))
                .tunnel(Self::record(&txt, "tunnel"))
                .done(),
        )
    }

    /// The address to dial. IPv4 is preferred: the box's own network is
    /// IPv4-first. Without one, a routable IPv6 address comes before a
    /// link-local one, which means nothing in a URL without its interface.
    fn address(service: &Value) -> Option<IpAddr> {
        let addresses: Vec<IpAddr> = service
            .get("addresses")?
            .as_array()?
            .iter()
            .filter_map(Self::read_address)
            .collect();
        let link_local =
            |ip: &IpAddr| matches!(ip, IpAddr::V6(v6) if v6.segments()[0] & 0xffc0 == 0xfe80);
        addresses
            .iter()
            .find(|ip| ip.is_ipv4())
            .or_else(|| addresses.iter().find(|ip| !link_local(ip)))
            .or_else(|| addresses.first())
            .copied()
    }

    /// One address entry. The family must agree with the length, or the entry
    /// is not one resolved wrote: `AF_INET` is 2 and `AF_INET6` 10 on Linux.
    fn read_address(entry: &Value) -> Option<IpAddr> {
        let bytes: Vec<u8> = entry
            .get("address")?
            .as_array()?
            .iter()
            .map(|byte| byte.as_u64().and_then(|byte| u8::try_from(byte).ok()))
            .collect::<Option<_>>()?;
        match (entry.get("family")?.as_i64()?, bytes.len()) {
            (2, 4) => Some(IpAddr::from(<[u8; 4]>::try_from(bytes).ok()?)),
            (10, 16) => Some(IpAddr::from(<[u8; 16]>::try_from(bytes).ok()?)),
            _ => None,
        }
    }

    /// The TXT strings. resolved leaves `txt` out when the service has none.
    fn txt(self) -> Option<Vec<&'a str>> {
        match self.parameters.get("txt") {
            None | Some(Value::Null) => Some(Vec::new()),
            Some(txt) => Some(txt.as_array()?.iter().filter_map(Value::as_str).collect()),
        }
    }

    /// One `key=value` record. DNS-SD keys are case-insensitive (RFC 6763
    /// section 6.4). A value resolved had to escape keeps its backslashes and
    /// fails the URL and endpoint checks downstream.
    fn record(txt: &[&str], key: &str) -> Option<String> {
        txt.iter()
            .filter_map(|record| record.split_once('='))
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value.to_string())
    }
}
