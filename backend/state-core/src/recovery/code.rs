//! The spelling of a recovery code: a lowercase version 4 UUID.

use alloc::string::String;
use core::fmt::Write as _;

/// A recovery code's spelling.
pub struct Code;

impl Code {
    /// 16 random bytes as an RFC 4122 version 4 UUID, lowercase, so a code
    /// has exactly one spelling. The version and the variant overwrite 6 of
    /// the 128 bits.
    #[must_use]
    pub fn from_bytes(mut bytes: [u8; 16]) -> String {
        bytes[6] = (bytes[6] & 0x0f) | 0x40;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        let mut out = String::with_capacity(36);
        for (at, byte) in bytes.iter().enumerate() {
            if matches!(at, 4 | 6 | 8 | 10) {
                out.push('-');
            }
            let _ = write!(out, "{byte:02x}");
        }
        out
    }

    /// Whether `candidate` is a code the box would have minted. Loosening
    /// this is always safe. Tightening it is not: a code that stops passing
    /// is one the box mints over, though its owner wrote it down.
    #[must_use]
    pub fn is_well_formed(candidate: &str) -> bool {
        let bytes = candidate.as_bytes();
        bytes.len() == 36
            && bytes.iter().enumerate().all(|(at, byte)| match at {
                8 | 13 | 18 | 23 => *byte == b'-',
                // The version nibble, then the variant's.
                14 => *byte == b'4',
                19 => matches!(byte, b'8' | b'9' | b'a' | b'b'),
                _ => matches!(byte, b'0'..=b'9' | b'a'..=b'f'),
            })
    }

    /// The code an owner typed, trimmed and lowercased, or `None` when it is
    /// not one.
    #[must_use]
    pub fn typed(code: &str) -> Option<String> {
        let code = code.trim().to_ascii_lowercase();
        Self::is_well_formed(&code).then_some(code)
    }
}
