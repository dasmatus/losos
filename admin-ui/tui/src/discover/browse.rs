//! Asking the network which boxes and edges answer.

use super::{merge, parse, query, Edge, Found};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

/// Asking the network which boxes answer.
pub struct Browse;

impl Browse {
    /// Ask `target` for boxes and gather answers for `window`; the query goes
    /// out again halfway, for a responder that missed the first.
    /// # Errors
    /// When the socket cannot be opened or used.
    pub fn browse_at(target: SocketAddr, window: Duration) -> std::io::Result<Vec<Found>> {
        let mut found = Vec::new();
        Self::gather(target, window, &query(), |packet| {
            merge(&mut found, parse(packet));
        })?;
        Ok(found)
    }

    /// The edges that answer `target` within `window`, each once.
    /// # Errors
    /// When the socket cannot be opened or used.
    pub fn edges_at(target: SocketAddr, window: Duration) -> std::io::Result<Vec<Edge>> {
        let mut found: Vec<Edge> = Vec::new();
        Self::gather(target, window, &Edge::query(), |packet| {
            for edge in Edge::parse(packet) {
                if !found.contains(&edge) {
                    found.push(edge);
                }
            }
        })?;
        Ok(found)
    }

    /// Send `packet` to `target` and hand every answer to `take`.
    fn gather(
        target: SocketAddr,
        window: Duration,
        packet: &[u8],
        mut take: impl FnMut(&[u8]),
    ) -> std::io::Result<()> {
        let local: SocketAddr = match target {
            SocketAddr::V4(_) => (Ipv4Addr::UNSPECIFIED, 0).into(),
            SocketAddr::V6(_) => (Ipv6Addr::UNSPECIFIED, 0).into(),
        };
        let socket = UdpSocket::bind(local)?;
        socket.send_to(packet, target)?;
        let start = Instant::now();
        let mut again = true;
        let mut buf = [0u8; 9000];
        while let Some(left) = window.checked_sub(start.elapsed()).filter(|d| !d.is_zero()) {
            if again && start.elapsed() >= window / 2 {
                again = false;
                let _ = socket.send_to(packet, target);
            }
            socket.set_read_timeout(Some(left.min(Duration::from_millis(100))))?;
            match socket.recv_from(&mut buf) {
                Ok((n, _)) => take(&buf[..n]),
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    /// Every box answering on this network within `window`, over IPv4 and,
    /// where it works, IPv6. A family that cannot send just answers nothing.
    #[must_use]
    pub fn browse(window: Duration) -> Vec<Found> {
        let (mut found, more) = Self::families(|group| Self::browse_at(group, window));
        merge(&mut found, more);
        found
    }

    /// As [`Browse::browse`], for edges.
    #[must_use]
    pub fn edges(window: Duration) -> Vec<Edge> {
        let (mut found, more) = Self::families(|group| Self::edges_at(group, window));
        for edge in more {
            if !found.contains(&edge) {
                found.push(edge);
            }
        }
        found
    }

    /// What both of mDNS's groups answer, asked at once.
    fn families<T: Send>(
        ask: impl Fn(SocketAddr) -> std::io::Result<Vec<T>> + Sync,
    ) -> (Vec<T>, Vec<T>) {
        let v4 = (Ipv4Addr::new(224, 0, 0, 251), 5353).into();
        let v6 = (Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 0xfb), 5353).into();
        std::thread::scope(|scope| {
            let other = scope.spawn(|| ask(v6).unwrap_or_default());
            let first = ask(v4).unwrap_or_default();
            (first, other.join().unwrap_or_default())
        })
    }
}
