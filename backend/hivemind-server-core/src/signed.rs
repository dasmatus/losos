//! A link's transcript signed and checked with the boxes' hybrid keys.

use losos_hivemind::hybrid::{HybridSignature, SignPublic, Signer};
use losos_hivemind::Error;

use crate::handshake::Transcript;

impl Transcript {
    /// The answerer's signature, sent with its nonce and ciphertext.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when signing fails.
    pub fn welcome(&self, me: &Signer) -> Result<HybridSignature, Error> {
        me.sign(&self.welcome_bytes())
    }

    /// The dialler's signature, sent once the welcome checked out.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when signing fails.
    pub fn auth(&self, me: &Signer) -> Result<HybridSignature, Error> {
        me.sign(&self.auth_bytes())
    }

    /// # Errors
    /// [`Error::WrongId`] unless the answerer's pinned key signed it.
    pub fn check_welcome(&self, answerer: &SignPublic, sig: &HybridSignature) -> Result<(), Error> {
        answerer.verify(&self.welcome_bytes(), sig)
    }

    /// # Errors
    /// [`Error::WrongId`] unless the dialler's pinned key signed it.
    pub fn check_auth(&self, dialler: &SignPublic, sig: &HybridSignature) -> Result<(), Error> {
        dialler.verify(&self.auth_bytes(), sig)
    }
}
