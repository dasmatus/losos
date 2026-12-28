//! An MCP server's url. It is checked as it is registered and again as it is
//! called, once its name has resolved, and curl is pinned to the address
//! that was checked: no name can lead a call off the box's own network.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::net::IpAddr;

use ::url::Url;

use super::super::PlainText;
use super::{HostName, McpLimit, Resolved};

/// Resolves a host and a port to every address it has.
pub type Lookup<'a> = &'a dyn Fn(&str, u16) -> Result<Vec<IpAddr>, String>;

/// A url whose shape is right and whose address, when it is written as one,
/// is local.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpUrl(Url);

impl McpUrl {
    /// `http` or `https`, no credentials, no fragment, one plain host. This
    /// asks the network nothing.
    /// # Errors
    /// The reason, when no MCP may live there.
    pub fn parse(raw: &str) -> Result<Self, String> {
        if raw.chars().count() > McpLimit::UrlChars.count()
            || raw.trim() != raw
            || PlainText::new(raw).has_control()
        {
            return Err("an MCP url is one short control-free string".into());
        }
        let url = Url::parse(raw).map_err(|e| format!("an MCP url is not a url: {e}"))?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err("an MCP url is http or https".into());
        }
        if url.username() != "" || url.password().is_some() {
            return Err("an MCP url carries no credentials".into());
        }
        if url.fragment().is_some() {
            return Err("an MCP url carries no fragment".into());
        }
        let host = url.host_str().unwrap_or("");
        if host.is_empty() {
            return Err("an MCP url names a host".into());
        }
        let name = HostName::new(host);
        if let Some(ip) = name.literal() {
            if !Resolved::is_local(ip) {
                return Err("an MCP url names only a local/self-hosted address; public hosted endpoints are refused".into());
            }
        } else if !name.is_loopback_name() && !Self::is_plain(host) {
            return Err("an MCP url names one plain host".into());
        }
        Ok(McpUrl(url))
    }

    fn is_plain(host: &str) -> bool {
        host.len() <= 253
            && host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
            && !host.starts_with('.')
            && !host.ends_with('.')
            && !host.contains("..")
    }

    /// The pin for one request, `host:port:ip` as `curl --resolve` takes it.
    /// Pinning keeps curl from resolving a second, different address. A
    /// `localhost` name is loopback even when nothing resolves it.
    /// # Errors
    /// When the host does not resolve, or not to local addresses alone.
    pub fn pin(&self, lookup: Lookup<'_>) -> Result<String, String> {
        let host = self.0.host_str().unwrap_or("");
        // `host_str` keeps an IPv6 address's brackets; the lookup and curl's
        // address both need them gone.
        let bare = host.trim_start_matches('[').trim_end_matches(']');
        let port = self
            .0
            .port_or_known_default()
            .ok_or_else(|| "an MCP url has no port".to_string())?;
        let found = match lookup(bare, port) {
            Ok(found) => found,
            Err(_) if HostName::new(host).is_loopback() => Vec::new(),
            Err(why) => return Err(format!("the MCP host did not resolve: {why}")),
        };
        let ip = Resolved::new(found).pinned(HostName::new(host))?;
        Ok(if ip.is_ipv6() {
            format!("[{bare}]:{port}:{ip}")
        } else {
            format!("{bare}:{port}:{ip}")
        })
    }
}

#[cfg(test)]
mod tests;
