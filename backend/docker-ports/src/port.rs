//! A published port, and how the plugin tells the gate about a set of them.

use std::collections::BTreeSet;
use std::fmt;

/// What a port speaks. SCTP is left out: pasta does not carry it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Protocol {
    Tcp,
    Udp,
}

impl Protocol {
    pub(crate) fn both() -> [Self; 2] {
        [Self::Tcp, Self::Udp]
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Tcp => "tcp",
            Self::Udp => "udp",
        }
    }

    pub(crate) fn parse(text: &str) -> Option<Self> {
        Self::both().into_iter().find(|one| one.name() == text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Port {
    protocol: Protocol,
    number: u16,
}

impl Port {
    /// Port 0 is no port.
    pub(crate) fn new(protocol: Protocol, number: u16) -> Option<Self> {
        (number != 0).then_some(Self { protocol, number })
    }

    pub(crate) fn protocol(self) -> Protocol {
        self.protocol
    }

    pub(crate) fn number(self) -> u16 {
        self.number
    }

    /// `tcp/8080`.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let (protocol, number) = text.split_once('/')?;
        Self::new(Protocol::parse(protocol)?, number.parse().ok()?)
    }
}

impl fmt::Display for Port {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}/{}", self.protocol.name(), self.number)
    }
}

/// All the ports of one account at a moment: one line on the wire.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Ports(BTreeSet<Port>);

impl Ports {
    /// Nothing if any word is not a port, so half a line opens nothing.
    pub(crate) fn parse(line: &str) -> Option<Self> {
        line.split_whitespace()
            .map(Port::parse)
            .collect::<Option<_>>()
            .map(Self)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = Port> + '_ {
        self.0.iter().copied()
    }

    /// Those that `other` does not have.
    pub(crate) fn without<'set>(
        &'set self,
        other: &'set Self,
    ) -> impl Iterator<Item = Port> + 'set {
        self.0.difference(&other.0).copied()
    }
}

impl FromIterator<Port> for Ports {
    fn from_iter<Many: IntoIterator<Item = Port>>(ports: Many) -> Self {
        Self(ports.into_iter().collect())
    }
}

impl Extend<Port> for Ports {
    fn extend<Many: IntoIterator<Item = Port>>(&mut self, ports: Many) {
        self.0.extend(ports);
    }
}

impl fmt::Display for Ports {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let words: Vec<String> = self.0.iter().map(Port::to_string).collect();
        out.write_str(&words.join(" "))
    }
}

#[cfg(test)]
mod tests;
