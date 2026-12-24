//! A token's text, `losos_pat_<id>_<secret>`: made, read and hashed.

use alloc::{format, string::String};

use rand_core::Rng;
use sha2::{Digest, Sha256};

/// The random bytes of a token's two parts, each written as hex.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
pub(super) enum Part {
    Id = 4,
    Secret = 20,
}

impl Part {
    /// How many hex characters it is written with.
    pub(super) const fn hex_len(self) -> usize {
        self as usize * 2
    }

    fn matches(self, text: &str) -> bool {
        text.len() == self.hex_len() && text.bytes().all(|b| b.is_ascii_hexdigit())
    }

    /// A new part, from `random`.
    pub(super) fn draw(self, random: &mut impl Rng) -> String {
        let mut bytes = [0u8; Part::Secret as usize];
        let bytes = &mut bytes[..self as usize];
        random.fill_bytes(bytes);
        hex::encode(bytes)
    }
}

/// A well-formed token as a call carries it.
#[derive(Clone, Copy)]
pub struct Presented<'a> {
    text: &'a str,
    id: &'a str,
}

impl<'a> Presented<'a> {
    pub(super) const fn prefix() -> &'static str {
        "losos_pat_"
    }

    /// The token in `text`, when it has a token's shape.
    #[must_use]
    pub fn read(text: &'a str) -> Option<Presented<'a>> {
        let rest = text.strip_prefix(Self::prefix())?;
        let (id, secret) = rest.split_once('_')?;
        (Part::Id.matches(id) && Part::Secret.matches(secret)).then_some(Presented { text, id })
    }

    /// The text of the token with these two parts.
    pub(super) fn write(id: &str, secret: &str) -> String {
        format!("{}{id}_{secret}", Self::prefix())
    }

    pub(super) fn id(&self) -> &'a str {
        self.id
    }

    pub(super) fn hash(&self) -> String {
        Self::hash_of(self.text)
    }

    /// What the file keeps of the token `text`.
    pub(super) fn hash_of(text: &str) -> String {
        hex::encode(Sha256::digest(text.as_bytes()))
    }
}
