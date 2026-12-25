//! What crosses the QUIC link to the edge: the box's hello, the edge's
//! answer, and the frames that carry the browsers' packets either way.
//! `backend/src/calls/relay.rs` has the protocol.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use serde::{Deserialize, Serialize};

mod link;

/// What both sides of the link agree on.
pub struct Relay;

impl Relay {
    /// The ALPN both sides insist on.
    #[must_use]
    pub const fn alpn() -> &'static [u8] {
        b"losos-calls-relay/1"
    }

    /// Largest packet carried. WebRTC keeps its datagrams near 1200 bytes.
    #[must_use]
    pub const fn max_packet() -> usize {
        2048
    }

    /// Largest frame: a packet and the longest front there is.
    #[must_use]
    pub const fn max_frame() -> usize {
        Self::max_packet() + 20
    }

    /// `--relay-cert`: 64 hex characters.
    /// # Errors
    /// When `hex` is not 64 hex characters.
    pub fn parse_sha256(hex: &str) -> Result<[u8; 32], String> {
        let hex = hex.trim();
        if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("expected 64 hex characters".into());
        }
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte =
                u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|err| err.to_string())?;
        }
        Ok(out)
    }
}

/// One packet on the link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(index, packet), copy(peer), build)]
pub struct Frame<'a> {
    /// Which of the edge's offered addresses.
    index: u8,
    /// The browser's address.
    peer: SocketAddr,
    packet: &'a [u8],
}

impl<'a> Frame<'a> {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.packet.len() + 20);
        out.push(self.index);
        match self.peer.ip() {
            IpAddr::V4(ip) => {
                out.push(4);
                out.extend_from_slice(&ip.octets());
            }
            IpAddr::V6(ip) => {
                out.push(6);
                out.extend_from_slice(&ip.octets());
            }
        }
        out.extend_from_slice(&self.peer.port().to_be_bytes());
        out.extend_from_slice(self.packet);
        out
    }

    /// The parts of a frame, or `None` for anything malformed.
    #[must_use]
    pub fn decode(frame: &'a [u8]) -> Option<Self> {
        let (&index, rest) = frame.split_first()?;
        let (&family, rest) = rest.split_first()?;
        let (ip, rest) = match family {
            4 => {
                let (ip, rest) = rest.split_first_chunk::<4>()?;
                (IpAddr::V4(Ipv4Addr::from(*ip)), rest)
            }
            6 => {
                let (ip, rest) = rest.split_first_chunk::<16>()?;
                (IpAddr::V6(Ipv6Addr::from(*ip)), rest)
            }
            _ => return None,
        };
        let (port, packet) = rest.split_first_chunk::<2>()?;
        if packet.is_empty() || packet.len() > Relay::max_packet() {
            return None;
        }
        Some(Frame {
            index,
            peer: SocketAddr::new(ip, u16::from_be_bytes(*port)),
            packet,
        })
    }
}

/// The first thing the box says: the pair it registers with.
#[derive(Serialize, losos_fields::Fields)]
#[fields(new)]
pub struct Hello<'a> {
    id: &'a str,
    token: &'a str,
}

/// What the edge says to it.
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Answer {
    Welcome { addresses: Vec<SocketAddr> },
    Refused { error: String },
}

impl Answer {
    /// The addresses the edge took for this box.
    /// # Errors
    /// When it refused the box or offered none, or more than a frame's one
    /// byte can name.
    pub fn addresses(self) -> Result<Vec<SocketAddr>, String> {
        match self {
            Answer::Refused { error } => Err(format!("the edge refused this box: {error}")),
            Answer::Welcome { addresses } if addresses.is_empty() => {
                Err("the edge offered no address".to_owned())
            }
            Answer::Welcome { addresses } if addresses.len() > 256 => {
                Err("the edge offered too many addresses".to_owned())
            }
            Answer::Welcome { addresses } => Ok(addresses),
        }
    }
}

#[cfg(test)]
mod tests;
