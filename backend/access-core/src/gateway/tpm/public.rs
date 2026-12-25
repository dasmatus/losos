//! A key's public area, `TPMT_PUBLIC`.

use alloc::vec::Vec;

use sha2::{Digest, Sha256};

use super::reader::{Reader, Sized2b};
use super::{Algorithm, Curve, KeyAttribute, TpmError};

/// The key half of a public area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Rsa {
        bits: u16,
        exponent: u32,
        modulus: Vec<u8>,
        /// The symmetric algorithm of a storage key (an EK): `(AES, bits)`.
        symmetric: Option<(u16, u16)>,
    },
    Ecc {
        curve: u16,
        /// The signing scheme and its hash, [`Algorithm::Null`] when the key
        /// may use any.
        scheme: (u16, u16),
        x: Vec<u8>,
        y: Vec<u8>,
    },
}

impl Key {
    fn read_rsa(reader: &mut Reader<'_>, symmetric: Option<(u16, u16)>) -> Result<Key, TpmError> {
        let scheme = reader.u16()?;
        if !Algorithm::Null.is(scheme) {
            let _hash = reader.u16()?;
        }
        let bits = reader.u16()?;
        let exponent = match reader.u32()? {
            0 => 65_537,
            exponent => exponent,
        };
        Ok(Key::Rsa {
            bits,
            exponent,
            modulus: reader.sized()?.to_vec(),
            symmetric,
        })
    }

    fn read_ecc(reader: &mut Reader<'_>) -> Result<Key, TpmError> {
        let scheme = reader.u16()?;
        let hash = if Algorithm::Null.is(scheme) {
            scheme
        } else if Algorithm::Ecdsa.is(scheme) {
            reader.u16()?
        } else {
            return Err(TpmError::Unsupported("an ECC scheme other than ECDSA"));
        };
        let curve = reader.u16()?;
        let kdf = reader.u16()?;
        if !Algorithm::Null.is(kdf) {
            let _kdf_hash = reader.u16()?;
        }
        Ok(Key::Ecc {
            curve,
            scheme: (scheme, hash),
            x: reader.sized()?.to_vec(),
            y: reader.sized()?.to_vec(),
        })
    }
}

/// A `TPMT_PUBLIC`: what a key is, and the bytes its name is made from.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name_alg, key))]
pub struct Public {
    name_alg: u16,
    attributes: u32,
    key: Key,
    area: Vec<u8>,
}

impl Public {
    /// Parse a `TPM2B_PUBLIC`, as `tpm2_createek -u` and `tpm2_createak -u`
    /// write it.
    ///
    /// # Errors
    /// Why the TPM's bytes do not hold.
    pub fn from_tpm2b(bytes: &[u8]) -> Result<Public, TpmError> {
        let mut reader = Reader::new(bytes);
        let area = reader.sized()?;
        reader.done()?;
        Public::from_area(area)
    }

    fn from_area(area: &[u8]) -> Result<Public, TpmError> {
        let mut reader = Reader::new(area);
        let kind = reader.u16()?;
        let name_alg = reader.u16()?;
        let attributes = reader.u32()?;
        let _auth_policy = reader.sized()?;
        let cipher = reader.u16()?;
        let symmetric = if Algorithm::Null.is(cipher) {
            None
        } else {
            let bits = reader.u16()?;
            let _mode = reader.u16()?;
            Some((cipher, bits))
        };
        let key = if Algorithm::Rsa.is(kind) {
            Key::read_rsa(&mut reader, symmetric)?
        } else if Algorithm::Ecc.is(kind) {
            Key::read_ecc(&mut reader)?
        } else {
            return Err(TpmError::Unsupported("a key that is neither RSA nor ECC"));
        };
        reader.done()?;
        Ok(Public {
            name_alg,
            attributes,
            key,
            area: area.to_vec(),
        })
    }

    /// The object's name: its name algorithm, then that hash of the public
    /// area. What credential activation binds and a quote's signer names.
    ///
    /// # Errors
    /// Why the TPM's bytes do not hold.
    pub fn name(&self) -> Result<Vec<u8>, TpmError> {
        if !Algorithm::Sha256.is(self.name_alg) {
            return Err(TpmError::Unsupported("a name algorithm other than SHA-256"));
        }
        let mut out = self.name_alg.to_be_bytes().to_vec();
        out.extend_from_slice(&Sha256::digest(&self.area));
        Ok(out)
    }

    /// The `TPM2B_PUBLIC` bytes again.
    #[must_use]
    pub fn to_tpm2b(&self) -> Vec<u8> {
        Sized2b::new(&self.area).to_vec()
    }

    /// Is this an attestation key: a restricted P-256 ECDSA signing key with
    /// SHA-256, fixed to its TPM.
    ///
    /// # Errors
    /// Why the TPM's bytes do not hold.
    pub fn check_attestation_key(&self) -> Result<(), TpmError> {
        let needed = KeyAttribute::attestation_key();
        if self.attributes & needed != needed || self.attributes & KeyAttribute::Decrypt.bit() != 0
        {
            return Err(TpmError::Crypto(
                "the attestation key is not a restricted signing key fixed to its TPM",
            ));
        }
        match &self.key {
            Key::Ecc { curve, scheme, .. }
                if *curve == Curve::NistP256.id()
                    && *scheme == (Algorithm::Ecdsa.id(), Algorithm::Sha256.id()) =>
            {
                Ok(())
            }
            _ => Err(TpmError::Unsupported(
                "an attestation key other than P-256 ECDSA with SHA-256",
            )),
        }
    }
}
