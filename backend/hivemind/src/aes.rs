//! AES-256-GCM from aws-lc-rs, the library lososd already links for TLS.

use alloc::vec::Vec;

use aws_lc_rs::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};

use crate::error::Error;
use crate::seal::Seal;

/// [`Seal`] with AES-256-GCM and an all-zero nonce, which is safe because
/// [`crate::PersonKey::sealing_key`] gives each content its own key.
#[derive(Debug, Clone, Copy, Default)]
pub struct Aes256Gcm;

impl Aes256Gcm {
    fn key(key: &[u8; 32]) -> Result<LessSafeKey, Error> {
        UnboundKey::new(&AES_256_GCM, key)
            .map(LessSafeKey::new)
            .map_err(|_| Error::Unsealed)
    }

    fn nonce() -> Nonce {
        Nonce::assume_unique_for_key([0u8; 12])
    }
}

impl Seal for Aes256Gcm {
    fn seal(&self, key: &[u8; 32], plain: &[u8]) -> Result<Vec<u8>, Error> {
        let mut buf = plain.to_vec();
        Self::key(key)?
            .seal_in_place_append_tag(Self::nonce(), Aad::empty(), &mut buf)
            .map_err(|_| Error::Unsealed)?;
        Ok(buf)
    }

    fn open(&self, key: &[u8; 32], sealed: &[u8]) -> Result<Vec<u8>, Error> {
        let mut buf = sealed.to_vec();
        let plain_len = Self::key(key)?
            .open_in_place(Self::nonce(), Aad::empty(), &mut buf)
            .map_err(|_| Error::Unsealed)?
            .len();
        buf.truncate(plain_len);
        Ok(buf)
    }
}
