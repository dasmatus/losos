//! Tokens out of random bytes, and bytes as hex.

use alloc::string::String;
use core::fmt::Write;

/// Bytes as text.
pub struct Hex;

impl Hex {
    #[must_use]
    pub fn text(bytes: &[u8]) -> String {
        let mut text = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            let _ = write!(text, "{byte:02x}");
        }
        text
    }
}

/// A token of characters from `[A-Za-z0-9]` in the making. The random
/// bytes come from outside, as many rounds of them as it takes.
#[derive(Debug)]
pub struct Token {
    text: String,
    length: usize,
}

impl Token {
    #[must_use]
    pub fn new(length: usize) -> Token {
        Token {
            text: String::with_capacity(length),
            length,
        }
    }

    const fn alphabet() -> &'static [u8; 62] {
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
    }

    #[must_use]
    pub fn is_full(&self) -> bool {
        self.text.len() >= self.length
    }

    /// Take characters from random bytes until the token is full.
    pub fn feed(&mut self, random: &[u8]) {
        for byte in random {
            // 248 is the largest multiple of 62 below 256: no bias.
            if *byte < 248 && !self.is_full() {
                self.text
                    .push(char::from(Self::alphabet()[usize::from(byte % 62)]));
            }
        }
    }

    #[must_use]
    pub fn finish(self) -> String {
        self.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_takes_what_it_needs_and_skips_biased_bytes() {
        let mut token = Token::new(4);
        token.feed(&[0, 248, 255, 61]);
        assert!(!token.is_full());
        token.feed(&[62, 26, 1, 1]);
        assert!(token.is_full());
        assert_eq!(token.finish(), "A9Aa");
        assert!(Token::new(0).is_full());
    }

    #[test]
    fn bytes_are_two_digits_each() {
        assert_eq!(Hex::text(&[0, 10, 255]), "000aff");
    }
}
