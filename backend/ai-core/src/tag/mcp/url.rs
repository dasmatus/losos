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
            || PlainText(raw).has_control()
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
        let name = HostName(host);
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
            Err(_) if HostName(host).is_loopback() => Vec::new(),
            Err(why) => return Err(format!("the MCP host did not resolve: {why}")),
        };
        let ip = Resolved(found).pinned(HostName(host))?;
        Ok(if ip.is_ipv6() {
            format!("[{bare}]:{port}:{ip}")
        } else {
            format!("{bare}:{port}:{ip}")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn pin(url: &str, found: &Result<Vec<IpAddr>, String>) -> Result<String, String> {
        McpUrl::parse(url)?.pin(&|_, _| found.clone())
    }

    #[test]
    fn a_local_endpoint_is_pinned_to_the_address_it_resolved_to() {
        let here = Ok(vec!["127.0.0.1".parse().unwrap()]);
        assert_eq!(
            pin("http://127.0.0.1:9999/mcp", &here).unwrap(),
            "127.0.0.1:9999:127.0.0.1"
        );
        let here = Ok(vec!["::1".parse().unwrap()]);
        assert_eq!(pin("http://[::1]/mcp", &here).unwrap(), "[::1]:80:::1");
        let away = Err("no such name".to_string());
        assert_eq!(
            pin("https://app.localhost/mcp", &away).unwrap(),
            "app.localhost:443:127.0.0.1"
        );
        assert_eq!(
            pin("http://notes.lan/mcp", &away),
            Err("the MCP host did not resolve: no such name".into())
        );
    }

    #[test]
    fn a_name_that_leads_off_the_network_is_refused() {
        let public = Ok(vec!["93.184.216.34".parse().unwrap()]);
        let refused = pin("http://example.org/mcp", &public).unwrap_err();
        assert!(refused.contains("non-local address"), "{refused}");
    }

    #[test]
    fn unsafe_shapes_are_refused_without_a_lookup() {
        for bad in [
            "http://user:pass@127.0.0.1/mcp",
            "http://user@127.0.0.1/mcp",
            "file:///etc/passwd",
            "ftp://127.0.0.1/mcp",
            "javascript:alert(1)",
            "http://127.0.0.1/mcp\nX",
            "http://127.0.0.1/mcp#x",
            "http://0.0.0.0/mcp",
            "http://8.8.8.8/mcp",
            "http://[2001:4860:4860::8888]/mcp",
            "http://a_b.lan/mcp",
        ] {
            assert!(McpUrl::parse(bad).is_err(), "{bad}");
        }
        assert!(McpUrl::parse("http://notes.lan:9000/mcp").is_ok());
    }
}
