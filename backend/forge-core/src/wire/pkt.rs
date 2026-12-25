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
mod tests {
    use super::*;

    #[test]
    fn pkt_lines_carry_their_own_length() {
        assert_eq!(
            PktLine::of("# service=git-upload-pack\n"),
            b"001e# service=git-upload-pack\n".to_vec()
        );
        assert_eq!(PktLine::of(""), b"0004".to_vec());
    }

    #[test]
    fn packets_are_read_back_until_the_bytes_run_out() {
        let mut bytes = PktLine::of("one");
        bytes.extend(PktLine::flush());
        bytes.extend(PktLine::of(""));
        bytes.extend(b"0009cut");
        let mut packets = Packets::of(&bytes);
        assert_eq!(packets.read(), Some(Packet::Line(b"one")));
        assert_eq!(packets.read(), Some(Packet::Flush));
        assert_eq!(packets.read(), Some(Packet::Line(b"")));
        assert_eq!(packets.read(), None);
        assert_eq!(Packets::of(b"0003").read(), None);
        assert_eq!(Packets::of(b"zzzz").read(), None);
        assert_eq!(Packets::of(b"00").read(), None);
    }
}
