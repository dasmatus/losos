//! Names under `.local`, asked over mDNS by the client itself, because
//! the release binary's resolver (musl, linked statically) never reaches
//! nss-mdns, Avahi or systemd-resolved's mDNS. One A and AAAA query goes
//! out from an ephemeral port (a one-shot query, RFC 6762 section 5.1,
//! answered by unicast); [`resolver`] falls back to the system resolver.

use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::discover::Reader;

/// The record types asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Record {
    A,
    Aaaa,
}

impl Record {
    fn code(self) -> u16 {
        match self {
            Record::A => 1,
            Record::Aaaa => 28,
        }
    }
}

/// A host name under `.local`, lowercased, without the trailing dot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalName(String);

impl LocalName {
    /// The name, when `host` is under `.local`.
    #[must_use]
    pub fn of(host: &str) -> Option<LocalName> {
        let name = host.trim_end_matches('.').to_ascii_lowercase();
        let label = name.strip_suffix(".local")?;
        (!label.is_empty()
            && label
                .split('.')
                .all(|part| !part.is_empty() && part.len() < 64))
        .then_some(LocalName(name))
    }

    /// One packet asking for the name's A and AAAA records, each question
    /// with the unicast-response bit.
    #[must_use]
    pub fn query(&self) -> Vec<u8> {
        let mut packet = vec![0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0];
        for record in [Record::A, Record::Aaaa] {
            for label in self.0.split('.') {
                packet.push(u8::try_from(label.len()).unwrap_or(u8::MAX));
                packet.extend_from_slice(label.as_bytes());
            }
            packet.push(0);
            packet.extend_from_slice(&record.code().to_be_bytes());
            packet.extend_from_slice(&0x8001u16.to_be_bytes());
        }
        packet
    }

    /// The addresses an answer gives for this name; nothing for a query,
    /// another name or a malformed packet.
    #[must_use]
    pub fn answers(&self, packet: &[u8]) -> Vec<IpAddr> {
        self.read(packet).unwrap_or_default()
    }

    fn read(&self, packet: &[u8]) -> Option<Vec<IpAddr>> {
        let mut reader = Reader { buf: packet, at: 0 };
        let _id = reader.u16()?;
        if reader.u16()? & 0x8000 == 0 {
            return Some(Vec::new());
        }
        let questions = reader.u16()?;
        let records =
            u32::from(reader.u16()?) + u32::from(reader.u16()?) + u32::from(reader.u16()?);
        for _ in 0..questions {
            reader.name()?;
            reader.bytes(4)?;
        }
        let mut found = Vec::new();
        for _ in 0..records {
            let owner = reader.name()?;
            let kind = reader.u16()?;
            reader.bytes(6)?;
            let len = usize::from(reader.u16()?);
            let data = reader.bytes(len)?;
            if owner != self.0 {
                continue;
            }
            if kind == Record::A.code() {
                found.extend(<[u8; 4]>::try_from(data).ok().map(IpAddr::from));
            }
            if kind == Record::Aaaa.code() {
                found.extend(<[u8; 16]>::try_from(data).ok().map(IpAddr::from));
            }
        }
        Some(found)
    }

    /// Ask `group` and wait up to `window` for the first answer, asking
    /// again halfway. A link-local IPv6 address takes the scope of the
    /// interface the answer came in on, without which it cannot be dialled.
    /// # Errors
    /// When the socket cannot be opened or used.
    pub fn ask_at(&self, group: SocketAddr, window: Duration) -> std::io::Result<Vec<SocketAddr>> {
        let local: SocketAddr = match group {
            SocketAddr::V4(_) => (Ipv4Addr::UNSPECIFIED, 0).into(),
            SocketAddr::V6(_) => (Ipv6Addr::UNSPECIFIED, 0).into(),
        };
        let socket = UdpSocket::bind(local)?;
        let packet = self.query();
        socket.send_to(&packet, group)?;
        let start = Instant::now();
        let mut again = true;
        let mut buf = [0u8; 9000];
        while let Some(left) = window
            .checked_sub(start.elapsed())
            .filter(|left| !left.is_zero())
        {
            if again && start.elapsed() >= window / 2 {
                again = false;
                let _ = socket.send_to(&packet, group);
            }
            socket.set_read_timeout(Some(left.min(Duration::from_millis(100))))?;
            match socket.recv_from(&mut buf) {
                Ok((len, from)) => {
                    let found = Scoped(from).apply(&self.answers(&buf[..len]));
                    if !found.is_empty() {
                        return Ok(found);
                    }
                }
                Err(error)
                    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(Vec::new())
    }
}

pub mod resolver;
use resolver::Scoped;

#[cfg(test)]
mod tests;
