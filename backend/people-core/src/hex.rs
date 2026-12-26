//! Bytes as lower-case hexadecimal digits.

use alloc::string::String;
use alloc::vec;

use crate::random::{NoRandom, Random};
use sha2::{Digest, Sha256};

/// Writes bytes in hexadecimal.
#[derive(Debug, Clone, Copy)]
pub struct Hex;

impl Hex {
    /// `bytes`, two digits each.
    #[must_use]
    pub fn of(bytes: &[u8]) -> String {
        bytes
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 15])
            .filter_map(|half| char::from_digit(u32::from(half), 16))
            .collect()
    }

    /// The SHA-256 of `text`.
    #[must_use]
    pub fn sha256(text: &str) -> String {
        Self::of(&Sha256::digest(text.as_bytes()))
    }

    /// `digits` random digits.
    ///
    /// # Errors
    /// When there are no random bytes.
    pub fn random(random: &impl Random, digits: usize) -> Result<String, NoRandom> {
        let mut bytes = vec![0u8; digits / 2];
        random.fill(&mut bytes)?;
        Ok(Self::of(&bytes))
    }
}
