//! Sealing: what turns an object's plaintext into what a standby keeps.

use alloc::vec::Vec;

use crate::error::Error;

/// An AEAD under a key used for exactly one plaintext, so the nonce may
/// be fixed. `aes::Aes256Gcm` is the one lososd uses.
pub trait Seal {
    /// Encrypt and authenticate `plain` under `key`.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when the cipher refuses the key.
    fn seal(&self, key: &[u8; 32], plain: &[u8]) -> Result<Vec<u8>, Error>;

    /// # Errors
    /// [`Error::Unsealed`] when `sealed` was not made under `key`.
    fn open(&self, key: &[u8; 32], sealed: &[u8]) -> Result<Vec<u8>, Error>;
}
