//! How a token and its hash are written and compared.

use alloc::string::String;
use core::fmt::Write as _;

/// Bytes as lower-case hex.
pub struct Hex;

impl Hex {
    #[must_use]
    pub fn of(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
    }
}

/// The SHA-256 of a token, in hex, which is all the box keeps of one.
pub struct TokenHash;

impl TokenHash {
    /// Whether an offered token's hash matches a stored one, compared byte
    /// for byte in the same time whatever the bytes: `==` would take a
    /// little longer the further a guess is from the real one. Both sides
    /// are hashes.
    #[must_use]
    pub fn matches(offered: &str, stored: &str) -> bool {
        offered.len() == stored.len()
            && offered
                .bytes()
                .zip(stored.bytes())
                .fold(0u8, |differs, (x, y)| differs | (x ^ y))
                == 0
    }
}

#[cfg(test)]
mod tests;
