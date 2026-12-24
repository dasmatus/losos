//! The session cookie's value: 32 random bytes, base64url without padding.
//!
//! The box keeps only its SHA-256 ([`Token::digest`]), so a copy of the
//! session file opens nobody's session.

use crate::crypto::Random;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use base64::Engine;
use losos_people_core::hex::Hex;

/// A session token as the browser holds it.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

/// The parts of a token's shape, so a cookie can be checked before lookup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Random bytes in a token.
    Bytes,
    /// Characters of the base64url text of those bytes.
    Chars,
}

impl Shape {
    /// The size of this part of a token.
    #[must_use]
    pub fn size(self) -> usize {
        match self {
            Self::Bytes => 32,
            Self::Chars => 43,
        }
    }
}

impl Token {
    /// A new token from `random`.
    ///
    /// # Errors
    /// When `random` gives no random bytes.
    pub fn fresh(random: &impl Random) -> anyhow::Result<Token> {
        let mut bytes = vec![0_u8; Shape::Bytes.size()];
        random
            .fill(&mut bytes)
            .map_err(|_| anyhow::anyhow!("no random bytes for a session"))?;
        Ok(Token(
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&bytes),
        ))
    }

    /// A token a browser sent, if it has a token's shape.
    #[must_use]
    pub fn parse(text: &str) -> Option<Token> {
        let shaped = text.len() == Shape::Chars.size()
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        shaped.then(|| Token(text.to_owned()))
    }

    /// The text that goes in the cookie.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// The SHA-256 of the token in hex: what the session file keeps.
    #[must_use]
    pub fn digest(&self) -> String {
        Hex::sha256(&self.0)
    }
}

impl core::fmt::Debug for Token {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        out.write_str("Token(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::{Shape, Token};
    use crate::counting_random::{CountingRandom, EmptyRandom};
    use alloc::format;

    #[test]
    fn a_fresh_token_parses_and_differs_from_the_next() {
        let random = CountingRandom::default();
        let one = Token::fresh(&random).expect("random");
        let two = Token::fresh(&random).expect("random");
        assert_eq!(one.expose().len(), Shape::Chars.size());
        assert_eq!(Token::parse(one.expose()), Some(one.clone()));
        assert_ne!(one, two);
    }

    #[test]
    fn no_random_bytes_is_no_token() {
        let error = Token::fresh(&EmptyRandom).expect_err("nothing to draw");
        assert_eq!(
            alloc::string::ToString::to_string(&error),
            "no random bytes for a session"
        );
    }

    #[test]
    fn only_a_token_shape_parses() {
        assert!(Token::parse("").is_none());
        assert!(Token::parse(&"a".repeat(42)).is_none());
        assert!(Token::parse(&format!("{}=", "a".repeat(42))).is_none());
        assert!(Token::parse(&"a".repeat(43)).is_some());
    }

    #[test]
    fn the_digest_is_hex_sha256_and_hides_the_token() {
        let token = Token::parse(&"a".repeat(43)).expect("shape");
        let digest = token.digest();
        assert_eq!(digest.len(), 64);
        assert!(!digest.contains(token.expose()));
        assert!(!format!("{token:?}").contains(token.expose()));
    }
}
