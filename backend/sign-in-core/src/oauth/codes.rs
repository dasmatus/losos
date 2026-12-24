//! The random values the device flow hands out: tokens and device codes,
//! each with a prefix that says what it is, and the short user code a
//! person types. The box keeps only the SHA-256 of tokens and device codes.

use crate::crypto::Random;
use crate::token::Token;
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use losos_people_core::hex::Hex;

/// A kind of opaque value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opaque {
    /// An access token, sent as `Authorization: Bearer`.
    Access,
    /// A refresh token, good for one new pair.
    Refresh,
    /// A device code, polled at the token endpoint.
    Device,
}

impl Opaque {
    /// The prefix of each kind.
    #[must_use]
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Access => "losos_at_",
            Self::Refresh => "losos_rt_",
            Self::Device => "losos_dc_",
        }
    }

    /// A new value of this kind.
    ///
    /// # Errors
    /// When `random` gives no random bytes.
    pub fn fresh(self, random: &impl Random) -> anyhow::Result<String> {
        Ok(format!(
            "{}{}",
            self.prefix(),
            Token::fresh(random)?.expose()
        ))
    }

    /// The SHA-256 of `text` in hex: what the store keeps.
    #[must_use]
    pub fn digest(text: &str) -> String {
        Hex::sha256(text)
    }
}

/// The code a person types or confirms on the approval page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserCode {
    /// Eight letters from twenty consonants, as RFC 8628 suggests.
    Letters,
}

impl UserCode {
    fn alphabet(self) -> &'static [u8] {
        match self {
            Self::Letters => b"BCDFGHJKLMNPQRSTVWXZ",
        }
    }

    fn length(self) -> usize {
        match self {
            Self::Letters => 8,
        }
    }

    /// A new code, drawn without bias.
    ///
    /// # Errors
    /// When `random` gives no random bytes.
    pub fn fresh(self, random: &impl Random) -> anyhow::Result<String> {
        let alphabet = self.alphabet();
        let size = u8::try_from(alphabet.len()).unwrap_or(u8::MAX);
        let ceiling = u8::MAX - u8::MAX % size;
        let mut code = String::with_capacity(self.length());
        while code.len() < self.length() {
            let mut byte = [0_u8; 1];
            random
                .fill(&mut byte)
                .map_err(|_| anyhow::anyhow!("no random bytes for a user code"))?;
            if byte[0] < ceiling {
                code.push(char::from(alphabet[usize::from(byte[0] % size)]));
            }
        }
        Ok(code)
    }

    /// What a person typed, as the stored code: upper case, with spaces
    /// and dashes dropped; nothing if it cannot be a code.
    #[must_use]
    pub fn normalize(self, typed: &str) -> Option<String> {
        let code: String = typed
            .chars()
            .filter(|letter| !matches!(letter, '-' | ' '))
            .map(|letter| letter.to_ascii_uppercase())
            .collect();
        let shaped =
            code.len() == self.length() && code.bytes().all(|byte| self.alphabet().contains(&byte));
        shaped.then_some(code)
    }

    /// The code as shown, in two groups of four.
    #[must_use]
    pub fn display(self, code: &str) -> String {
        let half = self.length() / 2;
        match (code.get(..half), code.get(half..)) {
            (Some(head), Some(tail)) => format!("{head}-{tail}"),
            _ => code.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Opaque, UserCode};
    use crate::counting_random::CountingRandom;

    #[test]
    fn values_carry_their_prefix_and_differ() {
        let random = CountingRandom::default();
        let one = Opaque::Access.fresh(&random).expect("random");
        assert!(one.starts_with("losos_at_"));
        assert_ne!(one, Opaque::Access.fresh(&random).expect("random"));
        assert_eq!(Opaque::digest(&one).len(), 64);
    }

    #[test]
    fn user_codes_round_trip_through_what_people_type() {
        let code = UserCode::Letters
            .fresh(&CountingRandom::default())
            .expect("random");
        assert_eq!(code.len(), 8);
        let shown = UserCode::Letters.display(&code);
        assert_eq!(
            UserCode::Letters.normalize(&shown.to_lowercase()),
            Some(code)
        );
        assert_eq!(UserCode::Letters.normalize("ABCD-EFGH"), None);
        assert_eq!(UserCode::Letters.normalize("BCDF"), None);
    }
}
