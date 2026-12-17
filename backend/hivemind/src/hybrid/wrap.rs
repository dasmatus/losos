//! A person's master key, wrapped to one box's session key: how a home
//! box hands the key to the candidate a person signed in on.

use alloc::vec::Vec;

use super::kem::{KemCiphertext, KemPublic, KemSecret};
use super::Label;
use crate::aes::Aes256Gcm;
use crate::codec::{Reader, Writer};
use crate::error::Error;
use crate::seal::Seal;

/// The KEM ciphertext and the sealed key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyWrap {
    pub ct: KemCiphertext,
    pub sealed: Vec<u8>,
}

impl KeyWrap {
    /// Wrap `master` so only the holder of `to`'s secret opens it.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when `to` is not a valid key.
    pub fn to(to: &KemPublic, master: &[u8; 32]) -> Result<Self, Error> {
        let (ct, shared) = to.encapsulate()?;
        let key = blake3::derive_key(Label::KeyWrap.text(), &shared);
        let sealed = Aes256Gcm.seal(&key, master)?;
        Ok(Self { ct, sealed })
    }

    /// # Errors
    /// [`Error::Unsealed`] when the wrap was made for another key.
    pub fn open(&self, secret: &KemSecret) -> Result<[u8; 32], Error> {
        let shared = secret.decapsulate(&self.ct)?;
        let key = blake3::derive_key(Label::KeyWrap.text(), &shared);
        let plain = Aes256Gcm.open(&key, &self.sealed)?;
        plain.try_into().map_err(|_| Error::Malformed)
    }

    pub fn encode_into(&self, w: &mut Writer) {
        w.bytes(&self.ct.ecdh);
        w.bytes(&self.ct.mlkem);
        w.bytes(&self.sealed);
    }

    /// # Errors
    /// [`Error::Malformed`] when the input ends early.
    pub fn decode_from(r: &mut Reader<'_>) -> Result<Self, Error> {
        let ecdh = r.bytes()?.to_vec();
        let mlkem = r.bytes()?.to_vec();
        Ok(Self {
            ct: KemCiphertext { ecdh, mlkem },
            sealed: r.bytes()?.to_vec(),
        })
    }
}
