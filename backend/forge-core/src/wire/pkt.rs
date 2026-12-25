//! The packets git's protocol is made of.

use alloc::format;
use alloc::vec::Vec;

/// One pkt-line: four hex digits of length, then the payload.
pub struct PktLine;

impl PktLine {
    #[must_use]
    pub fn of(payload: &str) -> Vec<u8> {
        format!("{:04x}{payload}", payload.len() + 4).into_bytes()
    }

    /// The flush packet.
    #[must_use]
    pub fn flush() -> &'static [u8] {
        b"0000"
    }
}

/// A packet as it was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Packet<'a> {
    Flush,
    Line(&'a [u8]),
}

/// Reads packets off the start of some bytes.
pub struct Packets<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Packets<'a> {
    #[must_use]
    pub fn of(bytes: &'a [u8]) -> Packets<'a> {
        Packets { bytes, at: 0 }
    }

    /// The next packet, or `None` when the bytes run out before its end or
    /// are no packet.
    pub fn read(&mut self) -> Option<Packet<'a>> {
        let digits = self.bytes.get(self.at..self.at + 4)?;
        let len = usize::from_str_radix(core::str::from_utf8(digits).ok()?, 16).ok()?;
        if len == 0 {
            self.at += 4;
            return Some(Packet::Flush);
        }
        if len < 4 {
            return None;
        }
        let payload = self.bytes.get(self.at + 4..self.at + len)?;
        self.at += len;
        Some(Packet::Line(payload))
    }

    /// The next packet's payload; `None` at a flush and where there is no
    /// whole packet.
    pub fn line(&mut self) -> Option<&'a [u8]> {
        match self.read()? {
            Packet::Line(line) => Some(line),
            Packet::Flush => None,
        }
    }
}

#[cfg(test)]
mod tests;
