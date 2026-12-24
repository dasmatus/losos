//! The gateway's TLS key, as a box pins it: the form curl's
//! `--pinnedpubkey sha256//` takes, the base64 SHA-256 of the certificate's
//! DER `SubjectPublicKeyInfo`.

use alloc::{format, string::String};

use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};
use x509_cert::der::{Decode, Encode};
use x509_cert::Certificate;

/// A pin as it travels.
pub struct TlsPin<'a>(pub &'a str);

impl TlsPin<'_> {
    /// The pin of the leaf certificate `der`.
    ///
    /// # Errors
    /// Not a DER certificate.
    pub fn of(der: &[u8]) -> Result<String, String> {
        let cert = Certificate::from_der(der).map_err(|e| format!("not a certificate: {e}"))?;
        let spki = cert
            .tbs_certificate()
            .subject_public_key_info()
            .to_der()
            .map_err(|e| format!("the key: {e}"))?;
        Ok(STANDARD.encode(Sha256::digest(spki)))
    }

    /// Whether it has the shape of one: 32 bytes in standard base64.
    #[must_use]
    pub fn is_well_formed(&self) -> bool {
        self.0.len() == 44 && STANDARD.decode(self.0).is_ok_and(|b| b.len() == 32)
    }
}

#[cfg(test)]
mod tests {
    use super::TlsPin;
    use crate::gateway::tpm_keys::TpmKeys;

    #[test]
    fn a_certificate_pins_to_its_key_and_nothing_else_parses() {
        let der = TpmKeys::CaCert.bytes();
        let pin = TlsPin::of(&der).unwrap();
        assert!(TlsPin(&pin).is_well_formed(), "{pin}");
        assert_eq!(TlsPin::of(&der).unwrap(), pin);
        assert_ne!(TlsPin::of(&TpmKeys::EkCert.bytes()).unwrap(), pin);
        assert!(TlsPin::of(b"not a certificate").is_err());
        assert!(!TlsPin("short").is_well_formed());
        assert!(!TlsPin(&"A".repeat(44)[..43]).is_well_formed());
    }
}
