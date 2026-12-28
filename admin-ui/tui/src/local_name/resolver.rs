//! ureq's resolver for this client: `.local` over mDNS first
//! ([`super::LocalName`]), the system resolver for the rest and for a
//! `.local` name that no box answers.

use std::io::{Error, ErrorKind};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

use super::LocalName;

/// The two mDNS groups, both on port 5353.
#[derive(Debug, Clone, Copy)]
pub enum Group {
    V4,
    V6,
}

impl Group {
    #[must_use]
    pub fn address(self) -> SocketAddr {
        match self {
            Group::V4 => (Ipv4Addr::new(224, 0, 0, 251), 5353).into(),
            Group::V6 => (Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 0xfb), 5353).into(),
        }
    }
}

/// Where an answer came from, for the scope of link-local addresses.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(super) struct Scoped(SocketAddr);

impl Scoped {
    pub(super) fn apply(&self, found: &[IpAddr]) -> Vec<SocketAddr> {
        let scope = match self.0 {
            SocketAddr::V6(from) => from.scope_id(),
            SocketAddr::V4(_) => 0,
        };
        let mut out: Vec<SocketAddr> = found
            .iter()
            .map(|ip| match ip {
                IpAddr::V6(v6) if v6.segments()[0] & 0xffc0 == 0xfe80 => {
                    std::net::SocketAddrV6::new(*v6, 0, 0, scope).into()
                }
                other => SocketAddr::new(*other, 0),
            })
            .collect();
        out.sort_by_key(SocketAddr::is_ipv6);
        out
    }
}

/// ureq's resolver: mDNS for `.local`, the system resolver for the rest
/// and for a `.local` name no box answers.
pub struct LocalResolver {
    groups: Vec<SocketAddr>,
    window: Duration,
    /// Names nobody answered for this client, not asked on the LAN again.
    unanswered: Mutex<Vec<LocalName>>,
}

impl LocalResolver {
    /// The LAN's two groups, waiting a second and a half.
    #[must_use]
    pub fn lan() -> LocalResolver {
        LocalResolver::at(
            vec![Group::V4.address(), Group::V6.address()],
            Duration::from_millis(1500),
        )
    }

    /// Asking `groups` instead, for tests.
    #[must_use]
    pub fn at(groups: Vec<SocketAddr>, window: Duration) -> LocalResolver {
        LocalResolver {
            groups,
            window,
            unanswered: Mutex::new(Vec::new()),
        }
    }

    /// The first answer from any group, IPv4 first, or nothing.
    fn ask(&self, name: &LocalName) -> Vec<SocketAddr> {
        let (tx, rx) = mpsc::channel();
        for group in &self.groups {
            let (tx, name, group, window) = (tx.clone(), name.clone(), *group, self.window);
            std::thread::spawn(move || {
                let _ = tx.send(name.ask_at(group, window).unwrap_or_default());
            });
        }
        drop(tx);
        let deadline = Instant::now() + self.window + Duration::from_millis(200);
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            match rx.recv_timeout(left) {
                Ok(found) if !found.is_empty() => return found,
                Ok(_) => {}
                Err(_) => break,
            }
        }
        Vec::new()
    }

    /// `netloc` (`host:port`) through mDNS first when the host is `.local`.
    /// # Errors
    /// When neither mDNS nor the system resolver knows the name.
    pub fn lookup(&self, netloc: &str) -> std::io::Result<Vec<SocketAddr>> {
        let (host, port) = netloc
            .rsplit_once(':')
            .and_then(|(host, port)| Some((host, port.parse::<u16>().ok()?)))
            .ok_or_else(|| Error::new(ErrorKind::InvalidInput, format!("no port in {netloc}")))?;
        let Some(name) = LocalName::of(host) else {
            return netloc.to_socket_addrs().map(Iterator::collect);
        };
        let asked = !self
            .unanswered
            .lock()
            .is_ok_and(|known| known.contains(&name));
        if asked {
            let mut found = self.ask(&name);
            if !found.is_empty() {
                for address in &mut found {
                    address.set_port(port);
                }
                return Ok(found);
            }
            if let Ok(mut known) = self.unanswered.lock() {
                known.push(name);
            }
        }
        netloc
            .to_socket_addrs()
            .map(Iterator::collect)
            .map_err(|error| {
                Error::new(
                    ErrorKind::NotFound,
                    format!(
                        "no box answered for {host} over mDNS, and the system resolver: {error}"
                    ),
                )
            })
    }
}

impl ureq::Resolver for LocalResolver {
    fn resolve(&self, netloc: &str) -> std::io::Result<Vec<SocketAddr>> {
        self.lookup(netloc)
    }
}
