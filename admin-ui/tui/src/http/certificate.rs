//! The certificate a box showed, taken without trusting it.

use super::Http;

impl Http {
    /// The SHA-256 of a certificate that was taken only because of the
    /// trust this client was made with: what login pins.
    /// # Panics
    /// When the verifier's lock is poisoned.
    #[must_use]
    pub fn taken_certificate(&self) -> Option<String> {
        self.verifier.seen().lock().unwrap().clone()
    }

    /// The certificate itself, DER, when it passed only by the trust this
    /// client was made with (the box's own, pinned at login).
    /// # Panics
    /// When the verifier's lock is poisoned.
    #[must_use]
    pub fn taken_certificate_der(&self) -> Option<Vec<u8>> {
        self.verifier.seen_der().lock().unwrap().clone()
    }
}
