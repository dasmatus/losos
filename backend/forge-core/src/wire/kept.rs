//! How much of a push's body the server holds.

use alloc::vec::Vec;

/// The two limits on it, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// The start, kept to read the commands and the push options: enough
    /// for hundreds of refs, never the pack.
    Preamble,
    /// A push kept to its author's own branches, which is read whole
    /// before git sees it.
    OwnBranches,
}

impl Limit {
    #[must_use]
    pub fn bytes(self) -> usize {
        match self {
            Limit::Preamble => 64 * 1024,
            Limit::OwnBranches => 64 * 1024 * 1024,
        }
    }
}

/// The start of a push's body, up to [`Limit::Preamble`].
#[derive(Debug, Clone, Default)]
pub struct Kept(Vec<u8>);

impl Kept {
    /// Keep as much of the next `bytes` as there is room for.
    pub fn add(&mut self, bytes: &[u8]) {
        let room = Limit::Preamble.bytes().saturating_sub(self.0.len());
        self.0.extend_from_slice(&bytes[..bytes.len().min(room)]);
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn only_the_start_is_kept() {
        let mut kept = Kept::default();
        kept.add(b"0000");
        kept.add(&vec![7; Limit::Preamble.bytes() - 5]);
        kept.add(b"ab");
        kept.add(b"cd");
        assert_eq!(kept.bytes().len(), Limit::Preamble.bytes());
        assert!(kept.bytes().starts_with(b"0000"));
        assert!(kept.bytes().ends_with(&[7, b'a']));
    }
}
