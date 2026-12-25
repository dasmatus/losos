//! Docker's log stream as text.

use alloc::{string::String, vec::Vec};

/// The sizes of Docker's log framing: a stream byte, three zeroes, a
/// big-endian length, then that many bytes.
enum Frame {
    Header,
    LengthAt,
}

impl Frame {
    fn at(&self) -> usize {
        match self {
            Self::Header => 8,
            Self::LengthAt => 4,
        }
    }
}

/// A job's output, both streams in the order they were written.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(text), new)]
pub struct Logs {
    text: String,
    /// The start was cut to keep the text within its cap.
    cut: bool,
}

impl Logs {
    /// How many last lines to ask Docker for, one try after the other: half
    /// as many each time the answer is too long to read whole, because an
    /// answer cut short is missing its end.
    pub fn tails(most: u32) -> impl Iterator<Item = u32> {
        core::iter::successors(Some(most), |&lines| (lines > 1).then_some(lines / 2))
    }

    /// Unframe `GET /services/{id}/logs` and keep the last `most` bytes.
    /// A frame cut short by a capped read gives what it has.
    #[must_use]
    pub fn read(raw: &[u8], most: usize) -> Self {
        let mut bytes = Vec::with_capacity(raw.len());
        let mut rest = raw;
        while let Some((body, after)) = Self::frame(rest) {
            bytes.extend_from_slice(body);
            rest = after;
        }
        let from = bytes.len().saturating_sub(most);
        let cut = from > 0;
        let from = if cut { Self::boundary(&bytes, from) } else { 0 };
        let text = String::from_utf8_lossy(&bytes[from..])
            .chars()
            .filter(|glyph| !glyph.is_control() || matches!(glyph, '\n' | '\t'))
            .collect();
        Self { text, cut }
    }

    fn frame(raw: &[u8]) -> Option<(&[u8], &[u8])> {
        let (header, body) = raw.split_at_checked(Frame::Header.at())?;
        let length: [u8; 4] = header[Frame::LengthAt.at()..].try_into().ok()?;
        let length = usize::try_from(u32::from_be_bytes(length)).ok()?;
        Some(body.split_at(length.min(body.len())))
    }

    /// The first byte at or after `from` that starts a character.
    fn boundary(bytes: &[u8], from: usize) -> usize {
        (from..bytes.len())
            .find(|&at| bytes[at] & 0b1100_0000 != 0b1000_0000)
            .unwrap_or(bytes.len())
    }
}
