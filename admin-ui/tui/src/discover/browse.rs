//! Asking the network which boxes answer.

use super::{merge, parse, query, Found};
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
        let local: SocketAddr = match target {
            SocketAddr::V4(_) => (Ipv4Addr::UNSPECIFIED, 0).into(),
            SocketAddr::V6(_) => (Ipv6Addr::UNSPECIFIED, 0).into(),
        };
        let socket = UdpSocket::bind(local)?;
        let packet = query();
        socket.send_to(&packet, target)?;
        let start = Instant::now();
        let mut again = true;
        let mut found = Vec::new();
        let mut buf = [0u8; 9000];
        while let Some(left) = window.checked_sub(start.elapsed()).filter(|d| !d.is_zero()) {
            if again && start.elapsed() >= window / 2 {
                again = false;
                let _ = socket.send_to(&packet, target);
            }
            socket.set_read_timeout(Some(left.min(Duration::from_millis(100))))?;
            match socket.recv_from(&mut buf) {
                Ok((n, _)) => merge(&mut found, parse(&buf[..n])),
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(found)
    }

    /// Every box answering on this network within `window`, over IPv4 and,
    /// where it works, IPv6. A family that cannot send just answers nothing.
    #[must_use]
    pub fn browse(window: Duration) -> Vec<Found> {
        let v6 = std::thread::spawn(move || {
            Self::browse_at(
                (Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 0xfb), 5353).into(),
                window,
            )
            .unwrap_or_default()
        });
        let mut found = Self::browse_at((Ipv4Addr::new(224, 0, 0, 251), 5353).into(), window)
            .unwrap_or_default();
        merge(&mut found, v6.join().unwrap_or_default());
        found
    }
}
