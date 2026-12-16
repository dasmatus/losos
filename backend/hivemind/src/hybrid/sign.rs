//! ECDSA P-521 plus ML-DSA-87 over one message. A signature holds only
//! if both halves verify. Both keys are kept as PKCS#8, so a box can
//! seal them with its other credentials.

use alloc::vec::Vec;

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{
    EcdsaKeyPair, KeyPair, PqdsaKeyPair, UnparsedPublicKey, ECDSA_P521_SHA512_ASN1,
    ECDSA_P521_SHA512_ASN1_SIGNING, ML_DSA_87, ML_DSA_87_SIGNING,
};

use super::Label;
use crate::error::Error;

/// A box's signing key.
pub struct Signer {
    ecdsa: EcdsaKeyPair,
    mldsa: PqdsaKeyPair,
}

/// What other boxes pin for this box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignPublic {
    pub ecdsa: Vec<u8>,
    pub mldsa: Vec<u8>,
}

/// One signature of each kind over the same message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HybridSignature {
    pub ecdsa: Vec<u8>,
    pub mldsa: Vec<u8>,
}

impl Signer {
    /// # Errors
    /// [`Error::Unsealed`] when the library cannot make a key.
    pub fn generate() -> Result<Self, Error> {
        Ok(Self {
            ecdsa: EcdsaKeyPair::generate(&ECDSA_P521_SHA512_ASN1_SIGNING)
                .map_err(|_| Error::Unsealed)?,
            mldsa: PqdsaKeyPair::generate(&ML_DSA_87_SIGNING).map_err(|_| Error::Unsealed)?,
        })
    }

    /// Both keys from one 32-byte seed, the box's `hivemind-seed`
    /// credential, so the only secret kept is that seed.
    ///
    /// # Errors
    /// [`Error::Malformed`] when a derived key is refused.
    pub fn from_seed(seed: &[u8; 32]) -> Result<Self, Error> {
        let mldsa_seed = blake3::derive_key(Label::SeedMldsa.text(), seed);
        let mut scalar = [0u8; 66];
        blake3::Hasher::new_derive_key(Label::SeedEcdsa.text())
            .update(seed)
            .finalize_xof()
            .fill(&mut scalar);
        // P-521 scalars are 521 bits: keep the top byte's lowest bit only.
        scalar[0] &= 1;
        Ok(Self {
            ecdsa: EcdsaKeyPair::from_private_key_der(
                &ECDSA_P521_SHA512_ASN1_SIGNING,
                &Self::sec1(&scalar),
            )
            .map_err(|_| Error::Malformed)?,
            mldsa: PqdsaKeyPair::from_seed(&ML_DSA_87_SIGNING, &mldsa_seed)
                .map_err(|_| Error::Malformed)?,
        })
    }

    /// An RFC 5915 `ECPrivateKey` for a P-521 scalar.
    fn sec1(scalar: &[u8; 66]) -> Vec<u8> {
        let mut der = alloc::vec![0x30, 0x50, 0x02, 0x01, 0x01, 0x04, 0x42];
        der.extend_from_slice(scalar);
        der.extend_from_slice(&[0xa0, 0x07, 0x06, 0x05, 0x2b, 0x81, 0x04, 0x00, 0x23]);
        der
    }

    /// The two keys as PKCS#8, to keep.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when the library cannot export a key.
    pub fn to_pkcs8(&self) -> Result<(Vec<u8>, Vec<u8>), Error> {
        let ecdsa = self.ecdsa.to_pkcs8v1().map_err(|_| Error::Unsealed)?;
        let mldsa = self.mldsa.to_pkcs8v1().map_err(|_| Error::Unsealed)?;
        Ok((ecdsa.as_ref().to_vec(), mldsa.as_ref().to_vec()))
    }

    /// # Errors
    /// [`Error::Malformed`] when either key does not parse.
    pub fn from_pkcs8(ecdsa: &[u8], mldsa: &[u8]) -> Result<Self, Error> {
        Ok(Self {
            ecdsa: EcdsaKeyPair::from_pkcs8(&ECDSA_P521_SHA512_ASN1_SIGNING, ecdsa)
                .map_err(|_| Error::Malformed)?,
            mldsa: PqdsaKeyPair::from_pkcs8(&ML_DSA_87_SIGNING, mldsa)
                .map_err(|_| Error::Malformed)?,
        })
    }

    #[must_use]
    pub fn public(&self) -> SignPublic {
        SignPublic {
            ecdsa: self.ecdsa.public_key().as_ref().to_vec(),
            mldsa: self.mldsa.public_key().as_ref().to_vec(),
        }
    }

    /// # Errors
    /// [`Error::Unsealed`] when the library refuses to sign.
    pub fn sign(&self, msg: &[u8]) -> Result<HybridSignature, Error> {
        let framed = SignPublic::framed(msg);
        let ecdsa = self
            .ecdsa
            .sign(&SystemRandom::new(), &framed)
            .map_err(|_| Error::Unsealed)?;
        let mut mldsa = alloc::vec![0u8; ML_DSA_87_SIGNING.signature_len()];
        let n = self
            .mldsa
            .sign(&framed, &mut mldsa)
            .map_err(|_| Error::Unsealed)?;
        mldsa.truncate(n);
        Ok(HybridSignature {
            ecdsa: ecdsa.as_ref().to_vec(),
            mldsa,
        })
    }
}

impl SignPublic {
    /// # Errors
    /// [`Error::WrongId`] unless both halves verify.
    pub fn verify(&self, msg: &[u8], sig: &HybridSignature) -> Result<(), Error> {
        let framed = Self::framed(msg);
        UnparsedPublicKey::new(&ECDSA_P521_SHA512_ASN1, &self.ecdsa)
            .verify(&framed, &sig.ecdsa)
            .map_err(|_| Error::WrongId)?;
        UnparsedPublicKey::new(&ML_DSA_87, &self.mldsa)
            .verify(&framed, &sig.mldsa)
            .map_err(|_| Error::WrongId)
    }

    fn framed(msg: &[u8]) -> Vec<u8> {
        let label = Label::Signature.text().as_bytes();
        let mut out = Vec::with_capacity(label.len() + 1 + msg.len());
        out.extend_from_slice(label);
        out.push(0);
        out.extend_from_slice(msg);
        out
    }
}
