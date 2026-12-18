//! The gateway's TLS key, as a box pins it.
//!
//! A gateway that passes every check could still sit behind another
//! machine that ends TLS and passes the two passport requests on. So the
//! gateway signs the key its own front door presents, and the box makes its
//! attestation and every market request with that key pinned: a machine in
//! between that ends TLS with any other key gets no answer. The pin is the
//! form curl's `--pinnedpubkey sha256//` takes: the base64 SHA-256 of the
//! certificate's DER `SubjectPublicKeyInfo`.

use base64::Engine;
use sha2::{Digest, Sha256};
use x509_cert::der::{Decode, Encode};
use x509_cert::Certificate;

/// The pin of the leaf certificate `der`.
///
/// # Errors
/// Not a DER certificate.
pub fn spki_pin(der: &[u8]) -> Result<String, String> {
    let cert = Certificate::from_der(der).map_err(|e| format!("not a certificate: {e}"))?;
    let spki = cert
        .tbs_certificate()
        .subject_public_key_info()
        .to_der()
        .map_err(|e| format!("the key: {e}"))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(Sha256::digest(spki)))
}

/// Whether `pin` has the shape of one: 32 bytes in standard base64.
#[must_use]
pub fn pin_ok(pin: &str) -> bool {
    pin.len() == 44
        && base64::engine::general_purpose::STANDARD
            .decode(pin)
            .is_ok_and(|b| b.len() == 32)
}

#[cfg(test)]
mod tests {
    use super::{pin_ok, spki_pin};
    use crate::gateway::tpm::tests::vectors;

    #[test]
    fn a_certificate_pins_to_its_key_and_nothing_else_parses() {
        let der = hex::decode(vectors::CA_CERT).unwrap();
        let pin = spki_pin(&der).unwrap();
        assert!(pin_ok(&pin), "{pin}");
        assert_eq!(spki_pin(&der).unwrap(), pin);
        assert_ne!(
            spki_pin(&hex::decode(vectors::EK_CERT).unwrap()).unwrap(),
            pin
        );
        assert!(spki_pin(b"not a certificate").is_err());
        assert!(!pin_ok("short"));
        assert!(!pin_ok(&"A".repeat(44)[..43]));
    }
}
