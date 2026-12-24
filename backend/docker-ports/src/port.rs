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
    pub(crate) protocol: Protocol,
    pub(crate) number: u16,
}

impl Port {
    /// `tcp/8080`. Port 0 is no port.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let (protocol, number) = text.split_once('/')?;
        let protocol = Protocol::parse(protocol)?;
        let number = number.parse().ok().filter(|number| *number != 0)?;
        Some(Self { protocol, number })
    }
}

impl fmt::Display for Port {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}/{}", self.protocol.name(), self.number)
    }
}

/// All the ports of one account at a moment: one line on the wire.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Ports(pub(crate) BTreeSet<Port>);

impl Ports {
    /// Nothing if any word is not a port, so half a line opens nothing.
    pub(crate) fn parse(line: &str) -> Option<Self> {
        line.split_whitespace()
            .map(Port::parse)
            .collect::<Option<_>>()
            .map(Self)
    }
}

impl fmt::Display for Ports {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let words: Vec<String> = self.0.iter().map(Port::to_string).collect();
        out.write_str(&words.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_comes_back_as_it_went() {
        let line = "tcp/80 tcp/8080 udp/53";
        assert_eq!(Ports::parse(line).unwrap().to_string(), line);
        assert_eq!(Ports::parse(""), Some(Ports::default()));
    }

    #[test]
    fn a_line_with_anything_else_opens_nothing() {
        for line in [
            "tcp/80 -j ACCEPT",
            "tcp/0",
            "tcp/65536",
            "sctp/80",
            "tcp/+",
            "80",
        ] {
            assert_eq!(Ports::parse(line), None, "{line}");
        }
    }
}
