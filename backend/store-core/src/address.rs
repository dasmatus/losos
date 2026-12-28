//! Which addresses the store may read, and which count as the box's own.

use alloc::string::{String, ToString};
use core::net::IpAddr;
use url::Url;

use crate::{Invalid, StoreItem, Text};

/// An address the store may read. Loopback, a private address, a bare IP and
/// a userinfo trick all fail the host comparison before a request is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogueUrl;

impl CatalogueUrl {
    /// The hosts the catalogues live on, all of them https.
    #[must_use]
    pub fn hosts() -> [&'static str; 3] {
        [
            "hub.docker.com",
            "api.github.com",
            "raw.githubusercontent.com",
        ]
    }

    /// # Errors
    /// When the address is not one the store may fetch.
    pub fn check(url: &str) -> Result<(), Invalid> {
        let parsed = Url::parse(url).map_err(|_| Invalid::new("not a catalog URL".into()))?;
        if parsed.scheme() != "https"
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.port().is_some()
            || parsed.fragment().is_some()
            || !Self::hosts().contains(&parsed.host_str().unwrap_or(""))
            || url
                .chars()
                .any(|letter| letter.is_control() || letter.is_whitespace())
        {
            return Err(Invalid::new("not an allowed catalog URL".into()));
        }
        Ok(())
    }

    /// An https address a catalogue row may name, with no user in it.
    pub(crate) fn https(raw: &str, max: usize) -> Option<String> {
        let url = Text::clean(raw, max)?;
        let rest = url.strip_prefix("https://")?;
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        (!authority.is_empty() && !authority.contains('@') && !url.contains(char::is_whitespace))
            .then_some(url)
    }

    /// An http(s) endpoint, used for MCP remotes: a self-hosted server may well
    /// speak plain HTTP on loopback. [`LocalOnly`] decides whether to trust it.
    pub(crate) fn http(raw: &str, max: usize) -> Option<String> {
        let url = Text::clean(raw, max)?;
        let parsed = Url::parse(&url).ok()?;
        if !matches!(parsed.scheme(), "http" | "https")
            || parsed.host_str().is_none()
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || url.contains(char::is_whitespace)
        {
            return None;
        }
        Some(url)
    }
}

/// The local-only rule for MCP entries. A catalogue cannot prove that the
/// owner of a public host controls it, so only loopback and private addresses
/// count as self-hosted, beside local packages and commands. A hosted MCP, or
/// a row whose install reference is just a web address, is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalOnly;

impl LocalOnly {
    /// Whether one MCP entry is installable here. Only a package-manager ref, a
    /// local command, or an http(s) endpoint on loopback/a private address passes.
    #[must_use]
    pub fn takes(item: &StoreItem) -> bool {
        let raw = item.install_ref().trim();
        if raw.is_empty() || Self::reaches_out(raw) {
            return false;
        }
        let lower = raw.to_ascii_lowercase();
        if Self::schemes()
            .iter()
            .any(|scheme| lower.starts_with(scheme) && raw.len() > scheme.len())
        {
            return true;
        }
        if lower.starts_with("http://") || lower.starts_with("https://") {
            return Url::parse(raw)
                .ok()
                .and_then(|url| url.host_str().map(str::to_string))
                .is_some_and(|host| Self::is_local(&host));
        }
        let runner = lower.split_whitespace().next().unwrap_or("");
        Self::runners().contains(&runner)
    }

    fn schemes() -> [&'static str; 7] {
        [
            "npm:", "pypi:", "pip:", "cargo:", "docker:", "podman:", "local:",
        ]
    }

    /// Bare commands upstreams put in `installCommand`, all of which run on the
    /// box rather than talk to a hosted HTTP endpoint.
    fn runners() -> [&'static str; 16] {
        [
            "npx", "npm", "pnpm", "yarn", "bunx", "bun", "pipx", "pip", "python", "python3", "uvx",
            "uv", "cargo", "docker", "podman", "node",
        ]
    }

    fn is_local(host: &str) -> bool {
        let name = host
            .trim()
            .trim_matches(['[', ']'])
            .trim_end_matches('.')
            .to_ascii_lowercase();
        if name == "localhost"
            || name == "ip6-localhost"
            || name.ends_with(".localhost")
            || name.rsplit_once('.').is_some_and(|(_, tld)| tld == "local")
        {
            return true;
        }
        match name.parse::<IpAddr>() {
            Ok(IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
            Ok(IpAddr::V6(ip)) => {
                ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local()
            }
            Err(_) => false,
        }
    }

    /// A local wrapper such as `npx mcp-remote https://mcp.linear.app/mcp` still
    /// reaches a hosted service. Refuse it just like a direct remote URL.
    fn reaches_out(raw: &str) -> bool {
        raw.split_whitespace().any(|token| {
            let token = token.trim_matches(['"', '\'', '(', ')', ',', ';']);
            match Url::parse(token) {
                Ok(url) if matches!(url.scheme(), "http" | "https") => {
                    !url.host_str().is_some_and(Self::is_local)
                }
                _ => false,
            }
        })
    }
}
