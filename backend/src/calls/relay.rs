//! Call media through the edge, over one QUIC connection.
//!
//! A box that tunnels through an edge (`losos.proxy`) opens no port of its
//! own, and calls keep it that way: the edge takes the browsers' WebRTC
//! datagrams on a UDP port it allocates to this box and hands each one down
//! this connection as a QUIC DATAGRAM, and the SFU's answers go back the
//! same way. The browsers are told the edge's addresses as ICE candidates.
//! What crosses the edge is DTLS-SRTP around frames the browsers encrypted
//! end to end, so the edge reads no more of a call than the box does.
//!
//! The edge side is `edge/registrar/src/calls_relay.rs`. The protocol:
//!
//! 1. QUIC to the edge's relay port, ALPN [`Relay::alpn`]. The edge's certificate
//!    is self-signed and pinned by its SHA-256, which the box reads from
//!    the registrar's `GET /calls/relay` over the same URL its tunnel and
//!    announce already trust.
//! 2. The box opens one bidirectional stream and writes
//!    `{"id": <appliance id>, "token": <its edge token>}`; the edge answers
//!    `{"addresses": ["ip:port", ...]}`, the addresses browsers send to, or
//!    `{"error": ...}` and closes.
//! 3. Every datagram, either way, is a [`Frame`]: which of those addresses
//!    (one byte), the browser's address, then the packet. A packet larger
//!    than the connection's datagram limit goes as one frame on a
//!    unidirectional stream of its own instead.

use losos_calls_core::relay::{Frame, Relay};
use std::net::SocketAddr;

mod edge;
mod pin;

pub use edge::Edge;

/// A packet from a browser, as the edge took it.
#[derive(losos_fields::Fields)]
#[fields(get(index, packet), copy(peer), take(packet))]
pub struct Incoming {
    index: u8,
    peer: SocketAddr,
    packet: Vec<u8>,
}

impl Incoming {
    /// The packet in a frame of the edge's, or `None` for a malformed one.
    fn read(frame: &[u8]) -> Option<Self> {
        Frame::decode(frame).map(|frame| Incoming {
            index: frame.index(),
            peer: frame.peer(),
            packet: frame.packet().to_vec(),
        })
    }
}

/// The connection to the edge, and the addresses it took for this box.
#[derive(Clone)]
pub struct Link {
    conn: quinn::Connection,
    addresses: Vec<SocketAddr>,
    // Held so the endpoint lives as long as any clone of the link.
    _endpoint: quinn::Endpoint,
}

impl Link {
    fn transport() -> quinn::TransportConfig {
        let mut config = quinn::TransportConfig::default();
        config.keep_alive_interval(Some(Relay::keep_alive()));
        config.max_idle_timeout(Some(
            quinn::IdleTimeout::try_from(Relay::idle_lasts()).expect("a valid idle timeout"),
        ));
        config
    }

    /// The addresses browsers send to, in the order frames name them.
    #[must_use]
    pub fn addresses(&self) -> &[SocketAddr] {
        &self.addresses
    }

    /// Send `packet` to `peer` from the edge's address `index`. Never
    /// blocks: a packet that cannot go now is dropped, as UDP would.
    pub fn send(&self, index: u8, peer: SocketAddr, packet: &[u8]) {
        let f = Frame::build()
            .index(index)
            .peer(peer)
            .packet(packet)
            .done()
            .encode();
        if self
            .conn
            .max_datagram_size()
            .is_some_and(|max| f.len() <= max)
        {
            let _ = self.conn.send_datagram(f.into());
            return;
        }
        let conn = self.conn.clone();
        tokio::spawn(async move {
            if let Ok(mut s) = conn.open_uni().await {
                if s.write_all(&f).await.is_ok() {
                    let _ = s.finish();
                }
            }
        });
    }

    /// Resolves when the connection is gone, with why.
    pub async fn closed(&self) -> quinn::ConnectionError {
        self.conn.closed().await
    }
}
