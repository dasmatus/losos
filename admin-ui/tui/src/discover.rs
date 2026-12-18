//! Boxes on the LAN, through mDNS / DNS-SD: every box announces
//! `_losos._tcp` with its host name as the instance, port 80 and its
//! release tag in TXT (modules/configuration.nix). The same record LosOS
//! Desktop and the Expo app (src/api/discovery.ts) browse.
//!
//! An edge announces `_losos-edge._tcp` instead; that is not asked for, so
//! discovery works the same on an edgeless network. Being found trusts
//! nothing: [`crate::app::Client`] hands the list to the app, which probes
//! each box and signs in with LosOS Login exactly as for a typed address.
//!
//! std only: one PTR query from an ephemeral port (a one-shot query, RFC
//! 6762 section 6.7, so responders answer by unicast and no multicast
//! membership is needed), and a small, bounds-checked reader of what comes
//! back.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use serde::Serialize;

/// The browse name, without the trailing dot.
pub const SERVICE: &str = "_losos._tcp.local";

const PTR: u16 = 12;
const SRV: u16 = 33;
const TXT: u16 = 16;
const A: u16 = 1;
const AAAA: u16 = 28;

/// One box that answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    /// The instance label: the box's host name.
    pub name: String,
    /// `https://<host>.local`, where the app reaches it.
    pub url: String,
    /// The release tag from TXT `version=`.
    pub version: Option<String>,
    pub addresses: Vec<IpAddr>,
}

/// The query: one question, `_losos._tcp.local` PTR, class IN with the
/// unicast-response bit.
#[must_use]
pub fn query() -> Vec<u8> {
    let mut out = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in SERVICE.split('.') {
        out.push(u8::try_from(label.len()).unwrap_or(u8::MAX));
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    out.extend_from_slice(&PTR.to_be_bytes());
    out.extend_from_slice(&0x8001u16.to_be_bytes());
    out
}

pub(crate) struct Reader<'a> {
    pub(crate) buf: &'a [u8],
    pub(crate) at: usize,
}

impl Reader<'_> {
    fn u8(&mut self) -> Option<u8> {
        let b = *self.buf.get(self.at)?;
        self.at += 1;
        Some(b)
    }

    pub(crate) fn u16(&mut self) -> Option<u16> {
        Some(u16::from_be_bytes([self.u8()?, self.u8()?]))
    }

    pub(crate) fn bytes(&mut self, n: usize) -> Option<&[u8]> {
        let end = self.at.checked_add(n)?;
        let slice = self.buf.get(self.at..end)?;
        self.at = end;
        Some(slice)
    }

    /// A name at the cursor, compression pointers followed (16 at most).
    pub(crate) fn name(&mut self) -> Option<String> {
        let (name, next) = name_at(self.buf, self.at)?;
        self.at = next;
        Some(name)
    }
}

/// The name starting at `at`, lowercased and dotted, and where the bytes
/// after it begin.
fn name_at(buf: &[u8], mut at: usize) -> Option<(String, usize)> {
    let mut labels: Vec<String> = Vec::new();
    let mut after = None;
    let mut jumps = 0;
    loop {
        let len = *buf.get(at)?;
        match len {
            0 => {
                let next = after.unwrap_or(at + 1);
                return Some((labels.join("."), next));
            }
            l if l & 0xC0 == 0xC0 => {
                jumps += 1;
                if jumps > 16 {
                    return None;
                }
                let low = *buf.get(at + 1)?;
                if after.is_none() {
                    after = Some(at + 2);
                }
                at = (usize::from(l & 0x3F) << 8) | usize::from(low);
            }
            l if l & 0xC0 == 0 => {
                let label = buf.get(at + 1..at + 1 + usize::from(l))?;
                labels.push(String::from_utf8_lossy(label).to_ascii_lowercase());
                if labels.len() > 128 {
                    return None;
                }
                at += 1 + usize::from(l);
            }
            _ => return None,
        }
    }
}

#[derive(Default)]
struct Instance {
    target: Option<String>,
    version: Option<String>,
}

/// The boxes a response names; empty for a query, anything malformed or
/// records of any other service.
#[must_use]
pub fn parse(packet: &[u8]) -> Vec<Found> {
    parse_records(packet).unwrap_or_default()
}

fn parse_records(packet: &[u8]) -> Option<Vec<Found>> {
    let mut r = Reader { buf: packet, at: 0 };
    let _id = r.u16()?;
    let flags = r.u16()?;
    if flags & 0x8000 == 0 {
        return Some(Vec::new());
    }
    let questions = r.u16()?;
    let records = u32::from(r.u16()?) + u32::from(r.u16()?) + u32::from(r.u16()?);
    for _ in 0..questions {
        r.name()?;
        r.bytes(4)?;
    }
    let suffix = format!(".{SERVICE}");
    let mut instances: std::collections::BTreeMap<String, Instance> =
        std::collections::BTreeMap::default();
    let mut addresses: Vec<(String, IpAddr)> = Vec::new();
    for _ in 0..records {
        let owner = r.name()?;
        let kind = r.u16()?;
        let _class = r.u16()?;
        r.bytes(4)?;
        let len = usize::from(r.u16()?);
        let start = r.at;
        let data = r.bytes(len)?;
        let label = owner
            .strip_suffix(&suffix)
            .filter(|l| !l.is_empty() && !l.contains('.'));
        match kind {
            PTR if owner == SERVICE => {
                let (instance, _) = name_at(packet, start)?;
                if let Some(l) = instance.strip_suffix(&suffix).filter(|l| !l.is_empty()) {
                    instances.entry(l.to_string()).or_default();
                }
            }
            SRV if label.is_some() && len > 6 => {
                let (target, _) = name_at(packet, start + 6)?;
                instances.entry(label?.to_string()).or_default().target = Some(target);
            }
            TXT if label.is_some() => {
                let mut t = Reader { buf: data, at: 0 };
                while let Some(n) = t.u8() {
                    let Some(s) = t.bytes(usize::from(n)) else {
                        break;
                    };
                    if let Some(v) = std::str::from_utf8(s)
                        .ok()
                        .and_then(|s| s.strip_prefix("version="))
                    {
                        instances.entry(label?.to_string()).or_default().version =
                            Some(v.to_string());
                    }
                }
            }
            A if len == 4 => {
                let ip = Ipv4Addr::new(data[0], data[1], data[2], data[3]);
                addresses.push((owner, IpAddr::V4(ip)));
            }
            AAAA if len == 16 => {
                let octets: [u8; 16] = data.try_into().ok()?;
                addresses.push((owner, IpAddr::V6(Ipv6Addr::from(octets))));
            }
            _ => {}
        }
    }
    let found = instances
        .into_iter()
        .map(|(name, i)| {
            let host = i.target.unwrap_or_else(|| format!("{name}.local"));
            let addresses = addresses
                .iter()
                .filter(|(o, _)| *o == host)
                .map(|(_, ip)| *ip)
                .collect();
            Found {
                url: format!("https://{host}"),
                name,
                version: i.version,
                addresses,
            }
        })
        .collect();
    Some(found)
}

/// `more` into `into`: one entry per name, what either knew kept, sorted.
pub fn merge(into: &mut Vec<Found>, more: Vec<Found>) {
    for f in more {
        match into.iter_mut().find(|g| g.name == f.name) {
            Some(g) => {
                if g.version.is_none() {
                    g.version = f.version;
                }
                for ip in f.addresses {
                    if !g.addresses.contains(&ip) {
                        g.addresses.push(ip);
                    }
                }
            }
            None => into.push(f),
        }
    }
    into.sort_by(|a, b| a.name.cmp(&b.name));
}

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
        browse_at(
            (Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 0xfb), 5353).into(),
            window,
        )
        .unwrap_or_default()
    });
    let mut found =
        browse_at((Ipv4Addr::new(224, 0, 0, 251), 5353).into(), window).unwrap_or_default();
    merge(&mut found, v6.join().unwrap_or_default());
    found
}

#[cfg(test)]
mod tests;
