//! The endorsement key's certificate: the TPM maker's word that the key
//! belongs to a real TPM, not to software pretending to be one. Only the
//! signatures and the CA flag are checked, never the dates: makers treat an
//! EK certificate's validity loosely, as other verifiers know.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use x509_cert::der::{Decode, Encode};
use x509_cert::ext::pkix::BasicConstraints;
pub use x509_cert::Certificate;

use super::tpm::{Key, Public};

mod algorithm;

use algorithm::SignatureAlgorithm;

/// Why the certificate does not hold.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CertError {
    #[error("not an X.509 certificate")]
    Malformed,
    #[error("the certificate is for another key than the TPM's endorsement key")]
    WrongKey,
    #[error("the certificate does not lead to a TPM maker this box knows")]
    UnknownIssuer,
    #[error("a signature algorithm this box does not check: {0}")]
    Unsupported(String),
}

/// One certificate, a gateway's or a maker's.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct EkCert<'a>(&'a Certificate);

impl<'a> EkCert<'a> {
    /// Parse DER. Some makers size the TPM's NV index larger than the
    /// certificate, so zeros and 0xff after the outer SEQUENCE are dropped.
    ///
    /// # Errors
    /// [`CertError::Malformed`].
    pub fn parse(der: &[u8]) -> Result<Certificate, CertError> {
        let end = Self::der_len(der).ok_or(CertError::Malformed)?;
        if der[end..].iter().any(|b| *b != 0 && *b != 0xff) {
            return Err(CertError::Malformed);
        }
        Certificate::from_der(&der[..end]).map_err(|_| CertError::Malformed)
    }

    /// The length of the DER element at the start of `der`, header included.
    fn der_len(der: &[u8]) -> Option<usize> {
        let first = *der.get(1)?;
        let (header, body) = if first & 0x80 == 0 {
            (2, usize::from(first))
        } else {
            let count = usize::from(first & 0x7f);
            if count == 0 || count > 4 {
                return None;
            }
            let len = der
                .get(2..2 + count)?
                .iter()
                .fold(0usize, |acc, b| (acc << 8) | usize::from(*b));
            (2 + count, len)
        };
        let end = header.checked_add(body)?;
        (end <= der.len()).then_some(end)
    }

    /// Does it certify the RSA endorsement key `ek`?
    ///
    /// # Errors
    /// Why the certificate does not hold.
    pub fn certifies(self, ek: &Public) -> Result<(), CertError> {
        use rsa::pkcs8::DecodePublicKey;
        use rsa::traits::PublicKeyParts;
        let Key::Rsa {
            modulus, exponent, ..
        } = ek.key()
        else {
            return Err(CertError::WrongKey);
        };
        let spki = self.public_key()?;
        let key = rsa::PublicKey::from_public_key_der(&spki).map_err(|_| CertError::WrongKey)?;
        let ours = rsa::BoxedUint::from_be_slice_vartime(modulus).to_be_bytes_trimmed_vartime();
        let our_exponent = rsa::BoxedUint::from(*exponent).to_be_bytes_trimmed_vartime();
        if key.n_bytes() == ours && key.e_bytes() == our_exponent {
            Ok(())
        } else {
            Err(CertError::WrongKey)
        }
    }

    /// Its DER `SubjectPublicKeyInfo`.
    fn public_key(self) -> Result<Vec<u8>, CertError> {
        self.0
            .tbs_certificate()
            .subject_public_key_info()
            .to_der()
            .map_err(|_| CertError::Malformed)
    }

    fn is_ca(self) -> bool {
        self.0
            .tbs_certificate()
            .extensions()
            .into_iter()
            .flatten()
            .find(|e| e.extn_id.to_string() == "2.5.29.19")
            .and_then(|e| BasicConstraints::from_der(e.extn_value.as_bytes()).ok())
            .is_some_and(|b| b.ca)
    }

    /// Did `issuer` sign it?
    fn signed_by(self, issuer: &Certificate) -> Result<bool, CertError> {
        if self.0.tbs_certificate().issuer() != issuer.tbs_certificate().subject() {
            return Ok(false);
        }
        let signed = self
            .0
            .tbs_certificate()
            .to_der()
            .map_err(|_| CertError::Malformed)?;
        let spki = EkCert(issuer).public_key()?;
        let oid = self.0.signature_algorithm().oid.to_string();
        let algorithm = SignatureAlgorithm::from_oid(&oid).ok_or(CertError::Unsupported(oid))?;
        Ok(algorithm.verify(&spki, &signed, self.0.signature().raw_bytes()))
    }

    /// Walk it up through `intermediates` to one of `roots`. Every issuer on
    /// the way that is not a root must say it is a CA.
    ///
    /// # Errors
    /// Why the certificate does not hold.
    pub fn chains_to(
        self,
        intermediates: &'a [Certificate],
        roots: &[Certificate],
    ) -> Result<(), CertError> {
        let mut at = self;
        // Leaf, intermediates, root: more than any maker uses.
        for _ in 0..6 {
            for root in roots {
                if at.signed_by(root)? {
                    return Ok(());
                }
            }
            let mut next = None;
            for issuer in intermediates {
                if EkCert(issuer).is_ca() && at.signed_by(issuer)? {
                    next = Some(EkCert(issuer));
                    break;
                }
            }
            at = next.ok_or(CertError::UnknownIssuer)?;
        }
        Err(CertError::UnknownIssuer)
    }
}

#[cfg(test)]
mod tests;
