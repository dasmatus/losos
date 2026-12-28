//! The endorsement key's certificate: the TPM maker's word that the key
//! belongs to a real TPM, not to software pretending to be one.
//!
//! A box ships the makers' and the cloud vTPM providers' root certificates
//! and walks the gateway's EK certificate up to one of them through whatever
//! intermediates the gateway sends along. Only the signatures and the CA
//! flag are checked: EK certificates are issued at the factory with
//! validity periods that firmware and makers treat loosely (some end in
//! 9999, some before the chip's service life does), so a box does not judge
//! a TPM by its certificate's dates, as other attestation verifiers do not.

pub use losos_access_core::gateway::ekcert::CertError;
use losos_access_core::gateway::ekcert::{Certificate, EkCert};

use super::tpm::Public;

/// Parse DER, with the padding a TPM may keep behind it ([`EkCert::parse`]).
///
/// # Errors
/// Why the certificate does not hold.
pub fn parse(der: &[u8]) -> Result<Certificate, CertError> {
    EkCert::parse(der)
}

/// Does `cert` certify the RSA endorsement key `ek`?
///
/// # Errors
/// Why the certificate does not hold.
pub fn certifies(cert: &Certificate, ek: &Public) -> Result<(), CertError> {
    EkCert::new(cert).certifies(ek)
}

/// Walk `leaf` up through `intermediates` to one of `roots`. Every issuer
/// on the way that is not a root must say it is a CA.
///
/// # Errors
/// Why the certificate does not hold.
pub fn chains_to(
    leaf: &Certificate,
    intermediates: &[Certificate],
    roots: &[Certificate],
) -> Result<(), CertError> {
    EkCert::new(leaf).chains_to(intermediates, roots)
}
