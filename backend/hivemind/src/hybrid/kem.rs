//! P-521 ECDH plus ML-KEM-1024. Both shared secrets, both ciphertexts and
//! the recipient's public key go into one KDF, as X-Wing does, so the
//! result is secret if either half is. Secrets live only in memory.

use alloc::vec::Vec;

use aws_lc_rs::agreement::{self, PrivateKey, UnparsedPublicKey, ECDH_P521};
use aws_lc_rs::kem::{Ciphertext, DecapsulationKey, EncapsulationKey, ML_KEM_1024};

use super::Label;
use crate::error::Error;

/// The secret half, made fresh for a session and never written down.
pub struct KemSecret {
    ecdh: PrivateKey,
    mlkem: DecapsulationKey,
}

/// The public half another box encapsulates to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KemPublic {
    pub ecdh: Vec<u8>,
    pub mlkem: Vec<u8>,
}

/// What travels to the holder of the secret half.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KemCiphertext {
    pub ecdh: Vec<u8>,
    pub mlkem: Vec<u8>,
}

impl KemSecret {
    /// # Errors
    /// [`Error::Unsealed`] when the library cannot make a key.
    pub fn generate() -> Result<Self, Error> {
        Ok(Self {
            ecdh: PrivateKey::generate(&ECDH_P521).map_err(|_| Error::Unsealed)?,
            mlkem: DecapsulationKey::generate(&ML_KEM_1024).map_err(|_| Error::Unsealed)?,
        })
    }

    /// # Errors
    /// [`Error::Unsealed`] when the library cannot export a key.
    pub fn public(&self) -> Result<KemPublic, Error> {
        let ecdh = self
            .ecdh
            .compute_public_key()
            .map_err(|_| Error::Unsealed)?;
        let mlkem = self
            .mlkem
            .encapsulation_key()
            .map_err(|_| Error::Unsealed)?;
        let mlkem = mlkem.key_bytes().map_err(|_| Error::Unsealed)?;
        Ok(KemPublic {
            ecdh: ecdh.as_ref().to_vec(),
            mlkem: mlkem.as_ref().to_vec(),
        })
    }

    /// The shared secret in `ct`, sent to [`KemSecret::public`].
    ///
    /// # Errors
    /// [`Error::Unsealed`] when either half does not open.
    pub fn decapsulate(&self, ct: &KemCiphertext) -> Result<[u8; 32], Error> {
        let mine = self.public()?;
        let peer = UnparsedPublicKey::new(&ECDH_P521, &ct.ecdh);
        let ecdh = agreement::agree(&self.ecdh, peer, Error::Unsealed, |s| Ok(s.to_vec()))?;
        let mlkem = self
            .mlkem
            .decapsulate(Ciphertext::from(ct.mlkem.as_slice()))
            .map_err(|_| Error::Unsealed)?;
        Ok(KemPublic::combine(&mine, ct, &ecdh, mlkem.as_ref()))
    }
}

impl KemPublic {
    /// A fresh shared secret for the holder of this key, and the
    /// ciphertext that carries it.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when the key is not a valid key.
    pub fn encapsulate(&self) -> Result<(KemCiphertext, [u8; 32]), Error> {
        let eph = PrivateKey::generate(&ECDH_P521).map_err(|_| Error::Unsealed)?;
        let eph_public = eph.compute_public_key().map_err(|_| Error::Unsealed)?;
        let peer = UnparsedPublicKey::new(&ECDH_P521, &self.ecdh);
        let ecdh = agreement::agree(&eph, peer, Error::Unsealed, |s| Ok(s.to_vec()))?;
        let mlkem =
            EncapsulationKey::new(&ML_KEM_1024, &self.mlkem).map_err(|_| Error::Unsealed)?;
        let (mlkem_ct, mlkem_ss) = mlkem.encapsulate().map_err(|_| Error::Unsealed)?;
        let ct = KemCiphertext {
            ecdh: eph_public.as_ref().to_vec(),
            mlkem: mlkem_ct.as_ref().to_vec(),
        };
        let shared = Self::combine(self, &ct, &ecdh, mlkem_ss.as_ref());
        Ok((ct, shared))
    }

    fn combine(to: &Self, ct: &KemCiphertext, ecdh: &[u8], mlkem: &[u8]) -> [u8; 32] {
        let mut kdf = blake3::Hasher::new_derive_key(Label::Kem.text());
        for part in [mlkem, ecdh, &ct.mlkem, &ct.ecdh, &to.ecdh, &to.mlkem] {
            kdf.update(&(part.len() as u64).to_le_bytes());
            kdf.update(part);
        }
        *kdf.finalize().as_bytes()
    }
}
