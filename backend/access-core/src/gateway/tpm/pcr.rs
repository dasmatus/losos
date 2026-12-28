//! Platform configuration registers of the SHA-256 bank.

use sha2::{Digest, Sha256};

/// What one PCR holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), copy, new)]
pub struct Pcr([u8; 32]);

impl Pcr {
    /// One extend with `digest`.
    #[must_use]
    pub fn extend(self, digest: &[u8]) -> Pcr {
        let mut hash = Sha256::new();
        hash.update(self.0);
        hash.update(digest);
        Pcr(hash.finalize().into())
    }

    /// The digest a quote carries over `values`, in index order.
    #[must_use]
    pub fn quoted(values: &[[u8; 32]]) -> [u8; 32] {
        let mut hash = Sha256::new();
        for value in values {
            hash.update(value);
        }
        hash.finalize().into()
    }
}
