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

/// Which transports an edgeless box is allowed to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgelessOptions {
    pub lan: bool,
    pub tor: bool,
    pub i2p: bool,
}

impl Default for EdgelessOptions {
    fn default() -> Self {
        Self {
            lan: true,
            tor: false,
            i2p: false,
        }
    }
}

impl EdgelessOptions {
    /// Whether this transport is enabled. mDNS is always needed to find a
    /// box at all, so it is on by default; the overlays are strictly opt-in.
    #[must_use]
    pub const fn allows(self, t: Transport) -> bool {
        match t {
            Transport::Lan => self.lan,
            Transport::Tor => self.tor,
            Transport::I2p => self.i2p,
        }
    }

    /// Transports in a stable order, for display.
    #[must_use]
    pub const fn enabled(self) -> [bool; 3] {
        [self.lan, self.tor, self.i2p]
    }
}

/// One peer: the box's name and the address it answers at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Peer {
    /// The name after the `@` in `eva@box`, lower case DNS form.
    pub name: String,
    /// The WebSocket base URL, no trailing slash, such as
    /// `wss://abcdef123456.onion` or `https://kitchenbox.local`.
    pub url: String,
    pub transport: Transport,
}

/// The transport of a peer name. `.onion` and `.i2p` are the only overlay
/// suffixes; everything else is treated as an mDNS/LAN name. Names are lower
/// case DNS labels, so a mixed-case `.ONION` is not an onion name.
#[must_use]
pub fn transport_of(name: &str) -> Transport {
    if name.ends_with(".onion") {
        Transport::Tor
    } else if name.ends_with(".i2p") {
        Transport::I2p
    } else {
        Transport::Lan
    }
}

/// A box name other boxes can reach: a DNS name, lower case, no port, no
/// path. `.onion` is a 56-character base32 host, `.i2p` a base32 destination
/// with the `b32.i2p` form; both are kept as names so a peer table can map
/// them to the login part of an address.
#[must_use]
pub fn valid_peer_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 253 || name.starts_with('.') || name.ends_with('.') {
        return false;
    }
    if name.contains("..") || name.contains("://") || name.contains('/') {
        return false;
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
    {
        return false;
    }
    match transport_of(name) {
        Transport::Tor => {
            let host = &name[..name.len() - ".onion".len()];
            host.len() == 56
                && host
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b))
        }
        Transport::I2p => {
            let host = &name[..name.len() - ".i2p".len()];
            !host.is_empty()
                && host.len() <= 128
                && host
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
        }
        Transport::Lan => true,
    }
}

/// A WebSocket base URL `wss://<host>` or `https://<host>`, no port, no path,
/// no username. Onions are only ever reached over `wss://` (the onion service
/// terminates TLS); every transport keeps TLS on the wire, so plain `http`
/// and `ws` are refused. I2P's local proxy is a separate hop, not the URL's
/// scheme.
#[must_use]
pub fn valid_peer_url(url: &str, name: &str) -> bool {
    let rest = url
        .strip_prefix("wss://")
        .or_else(|| url.strip_prefix("https://"))
        .or_else(|| url.strip_prefix("ws://"))
        .or_else(|| url.strip_prefix("http://"));
    let Some(rest) = rest else { return false };
    let host = rest.trim_end_matches('/');
    if host.contains('@')
        || host.contains('/')
        || host.contains('?')
        || host.contains('#')
        || host.contains(':')
    {
        return false;
    }
    let t = transport_of(name);
    let scheme_ok = match t {
        Transport::Tor => url.starts_with("wss://"),
        Transport::Lan | Transport::I2p => url.starts_with("wss://") || url.starts_with("https://"),
    };
    scheme_ok && host.eq_ignore_ascii_case(name)
}

/// Parse `name=url` from `--mesh-peer`, refusing an address that would make
/// this box dial something other than the named peer. The name must be a
/// valid DNS form and the URL must name exactly that host, so a peer entry
/// cannot redirect a login to another box. A transport that the owner has
/// not enabled is refused too, rather than silently falling back to LAN.
#[must_use]
pub fn parse_peer(entry: &str, options: EdgelessOptions) -> Option<Peer> {
    let (name, url) = entry.split_once('=')?;
    let (name, url) = (name.trim(), url.trim().trim_end_matches('/'));
    if !valid_peer_name(name) || !valid_peer_url(url, name) {
        return None;
    }
    let transport = transport_of(name);
    if !options.allows(transport) {
        return None;
    }
    Some(Peer {
        name: name.to_string(),
        url: url.to_string(),
        transport,
    })
}

/// The URL a peer is dialled at when the owner gave no override: mDNS names
/// resolve locally, onions need a SOCKS proxy and I2P needs its HTTP proxy,
/// so both overlays need an explicit entry in the peer table.
#[must_use]
pub fn default_url(name: &str) -> Option<String> {
    if !valid_peer_name(name) {
        return None;
    }
    match transport_of(name) {
        Transport::Lan => Some(format!("https://{name}")),
        Transport::Tor | Transport::I2p => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transports_are_recognised_by_suffix_only() {
        assert_eq!(transport_of("kitchenbox.local"), Transport::Lan);
        assert_eq!(
            transport_of(&(format!("{}.onion", "a".repeat(56)))),
            Transport::Tor
        );
        assert_eq!(transport_of("abc.b32.i2p"), Transport::I2p);
        assert_eq!(transport_of("KITCHENBOX.ONION"), Transport::Lan);
    }

    #[test]
    fn names_must_be_dns_forms_and_onions_are_56_characters() {
        assert!(valid_peer_name("kitchenbox.local"));
        assert!(valid_peer_name(&format!("{}.onion", "a".repeat(56))));
        assert!(valid_peer_name("abc.b32.i2p"));
        assert!(!valid_peer_name(&format!("{}.onion", "a".repeat(55))));
        assert!(!valid_peer_name("kitchenbox.local:443"));
        assert!(!valid_peer_name("kitchenbox.local/path"));
        assert!(!valid_peer_name("KITCHENBOX.local"));
        assert!(!valid_peer_name("kitchenbox..local"));
        assert!(!valid_peer_name(""));
    }

    #[test]
    fn a_url_must_name_exactly_the_peer_and_use_its_scheme() {
        let onion = format!("{}.onion", "a".repeat(56));
        assert!(valid_peer_url("wss://kitchenbox.local", "kitchenbox.local"));
        assert!(valid_peer_url(
            "https://kitchenbox.local/",
            "kitchenbox.local"
        ));
        assert!(valid_peer_url(&format!("wss://{onion}"), &onion));
        assert!(!valid_peer_url(&format!("http://{onion}"), &onion));
        assert!(!valid_peer_url("wss://other.local", "kitchenbox.local"));
        assert!(!valid_peer_url(
            "wss://user@kitchenbox.local",
            "kitchenbox.local"
        ));
        assert!(!valid_peer_url(
            "wss://kitchenbox.local/mesh",
            "kitchenbox.local"
        ));
    }

    #[test]
    fn parsing_an_entry_respects_the_opt_in() {
        let all = EdgelessOptions {
            lan: true,
            tor: true,
            i2p: true,
        };
        let lan = parse_peer("kitchenbox.local=https://kitchenbox.local", all).unwrap();
        assert_eq!(lan.transport, Transport::Lan);
        let onion = format!("{}.onion", "a".repeat(56));
        let tor = parse_peer(&format!("{onion}=wss://{onion}"), all).unwrap();
        assert_eq!(tor.transport, Transport::Tor);
        assert_eq!(
            parse_peer(
                &format!("{onion}=wss://{onion}"),
                EdgelessOptions::default()
            ),
            None
        );
        assert_eq!(
            parse_peer("kitchenbox.local=wss://elsewhere.local", all),
            None
        );
        assert_eq!(parse_peer("no-equals", all), None);
    }

    #[test]
    fn only_lan_names_have_a_default_url() {
        assert_eq!(
            default_url("kitchenbox.local"),
            Some("https://kitchenbox.local".to_string())
        );
        assert_eq!(default_url(&format!("{}.onion", "a".repeat(56))), None);
        assert_eq!(default_url("abc.b32.i2p"), None);
        assert_eq!(default_url("Bad.Name"), None);
    }
}
