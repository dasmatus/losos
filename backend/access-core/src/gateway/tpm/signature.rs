//! The attestation key's signature over a quote.

use alloc::vec::Vec;

use p256::ecdsa::signature::Verifier;

use super::reader::Reader;
use super::{Algorithm, Key, Public, TpmError};

/// A `TPMT_SIGNATURE` made with ECDSA over SHA-256: its two scalars, `r`
/// and `s`, as the TPM wrote them.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take, new)]
pub struct QuoteSignature {
    scalars: (Vec<u8>, Vec<u8>),
}

impl QuoteSignature {
    /// Read a `TPMT_SIGNATURE`.
    ///
    /// # Errors
    /// Why the TPM's bytes do not hold.
    pub fn parse(bytes: &[u8]) -> Result<QuoteSignature, TpmError> {
        let mut reader = Reader::new(bytes);
        if !Algorithm::Ecdsa.is(reader.u16()?) || !Algorithm::Sha256.is(reader.u16()?) {
            return Err(TpmError::Unsupported(
                "a signature other than ECDSA with SHA-256",
            ));
        }
        let scalars = (reader.sized()?.to_vec(), reader.sized()?.to_vec());
        reader.done()?;
        Ok(QuoteSignature { scalars })
    }

    /// Check that `ak` signed `attest`. The attestation key's shape is
    /// checked separately ([`Public::check_attestation_key`]).
    ///
    /// # Errors
    /// Why the TPM's bytes do not hold.
    pub fn verify(&self, ak: &Public, attest: &[u8]) -> Result<(), TpmError> {
        let Key::Ecc { x, y, .. } = ak.key() else {
            return Err(TpmError::Unsupported("an attestation key that is not ECC"));
        };
        let point = p256::Sec1Point::from_affine_coordinates(
            &Self::padded(x)?.into(),
            &Self::padded(y)?.into(),
            false,
        );
        let key = p256::ecdsa::VerifyingKey::from_sec1_point(&point)
            .map_err(|_| TpmError::Crypto("the attestation key is not a point on P-256"))?;
        let (first, second) = &self.scalars;
        let signature =
            p256::ecdsa::Signature::from_scalars(Self::padded(first)?, Self::padded(second)?)
                .map_err(|_| TpmError::Crypto("the quote's signature is not a P-256 signature"))?;
        key.verify(attest, &signature)
            .map_err(|_| TpmError::Crypto("the quote is not signed by the attestation key"))
    }

    /// `value` as the 32 bytes P-256 takes, whatever zeros the TPM wrote or
    /// left out in front.
    fn padded(value: &[u8]) -> Result<[u8; 32], TpmError> {
        let value = match value.iter().position(|b| *b != 0) {
            Some(start) => &value[start..],
            None => &[][..],
        };
        if value.len() > 32 {
            return Err(TpmError::Malformed("a P-256 value longer than 32 bytes"));
        }
        let mut out = [0u8; 32];
        out[32 - value.len()..].copy_from_slice(value);
        Ok(out)
    }
}
