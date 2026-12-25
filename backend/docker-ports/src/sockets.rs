//! Who listens on which port, as the kernel's tables in `/proc/net` say.

use crate::port::{Port, Protocol};
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

/// The listening sockets of a network namespace: each port's owners.
#[derive(Debug, Default)]
pub(crate) struct Sockets(BTreeMap<Port, Vec<u32>>);

impl Sockets {
    /// The tables under `proc` (`/proc/net`). A box without IPv6 has two
    /// of the four.
    pub(crate) fn read(proc: &Path) -> io::Result<Self> {
        let mut found = Self::default();
        for protocol in Protocol::both() {
            found.add(
                protocol,
                &std::fs::read_to_string(proc.join(protocol.name()))?,
            );
            let six = proc.join(format!("{}6", protocol.name()));
            found.add(protocol, &std::fs::read_to_string(six).unwrap_or_default());
        }
        Ok(found)
    }

    fn add(&mut self, protocol: Protocol, table: &str) {
        for (number, owner) in table
            .lines()
            .skip(1)
            .filter_map(|row| Self::row(protocol, row))
        {
            if let Some(port) = Port::new(protocol, number) {
                self.0.entry(port).or_default().push(owner);
            }
        }
    }

    /// `sl local_address rem_address st tx:rx tr:when retrnsmt uid ...`: the
    /// port and the owner of a socket that waits for anyone.
    fn row(protocol: Protocol, row: &str) -> Option<(u16, u32)> {
        let words: Vec<&str> = row.split_whitespace().collect();
        let waiting = match protocol {
            Protocol::Tcp => "0A",
            Protocol::Udp => "07",
        };
        if *words.get(3)? != waiting {
            return None;
        }
        let (_, number) = words.get(1)?.rsplit_once(':')?;
        Some((
            u16::from_str_radix(number, 16).ok()?,
            words.get(7)?.parse().ok()?,
        ))
    }

    pub(crate) fn has(&self, port: Port) -> bool {
        self.0.contains_key(&port)
    }

    /// Whether `owner`, and nobody beside it, listens on `port`.
    pub(crate) fn only(&self, port: Port, owner: u32) -> bool {
        self.0
            .get(&port)
            .is_some_and(|owners| owners.iter().all(|one| *one == owner))
    }
}

#[cfg(test)]
mod tests;
