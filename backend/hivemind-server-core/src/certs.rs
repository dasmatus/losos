//! A home box's certificates as its paired standbys hold them: how big
//! one may be, and whether a set of them changed since it was last sent.

use alloc::string::String;
use alloc::vec::Vec;

use losos_hivemind::Error;

/// The most a certificate file may hold, in bytes.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Most {
    Chain = 64 * 1024,
    Key = 16 * 1024,
}

/// One certificate: its name, chain and key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, losos_fields::Fields)]
#[fields(get, build)]
pub struct Pem {
    name: String,
    chain: Vec<u8>,
    key: Vec<u8>,
}

impl Pem {
    /// # Errors
    /// [`Error::Malformed`] for a chain or a key no real one is as long as.
    pub fn check_size(chain: &[u8], key: &[u8]) -> Result<(), Error> {
        if chain.len() > Most::Chain as usize || key.len() > Most::Key as usize {
            return Err(Error::Malformed);
        }
        Ok(())
    }

    /// One hash of a whole set, the same only while nothing in it changed.
    #[must_use]
    pub fn digest(certs: &[Self]) -> [u8; 32] {
        let mut hash = blake3::Hasher::new();
        for cert in certs {
            for part in [cert.name.as_bytes(), &cert.chain, &cert.key] {
                hash.update(&(part.len() as u64).to_le_bytes()).update(part);
            }
        }
        *hash.finalize().as_bytes()
    }
}

#[cfg(test)]
mod tests;
