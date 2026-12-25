//! The gateway's TLS key, as a box pins it.
//!
//! A gateway that passes every check could still sit behind another
//! machine that ends TLS and passes the two passport requests on. So the
//! gateway signs the key its own front door presents, and the box makes its
//! attestation and every market request with that key pinned: a machine in
//! between that ends TLS with any other key gets no answer. The pin is the
//! form curl's `--pinnedpubkey sha256//` takes: the base64 SHA-256 of the
//! certificate's DER `SubjectPublicKeyInfo`.

use losos_access_core::gateway::pin::TlsPin;

/// The pin of the leaf certificate `der`.
///
/// # Errors
/// Not a DER certificate.
pub fn spki_pin(der: &[u8]) -> Result<String, String> {
    TlsPin::of(der)
}

/// Whether `pin` has the shape of one: 32 bytes in standard base64.
#[must_use]
pub fn pin_ok(pin: &str) -> bool {
    TlsPin::new(pin).is_well_formed()
}
