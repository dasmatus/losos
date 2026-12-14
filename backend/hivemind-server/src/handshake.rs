//! How a link between two paired boxes opens. The dialler sends a fresh
//! hybrid KEM key; the answerer encapsulates a secret to it. Each side
//! signs everything said so far with its hybrid key (ECDSA P-521 +
//! ML-DSA-87), so nothing can be replayed on another link, toward another
//! box, or with another key put in. Only a box paired before is accepted.
//!
//!   dialler  -> hello   { from, to, nonce c, kem key k }
//!   answerer -> welcome { nonce s, kem ciphertext e, S(answerer, "welcome", ...) }
//!   dialler  -> auth    { S(dialler, "auth", ...) }
//!
//! Every frame after that is sealed with keys from the KEM secret and
//! the transcript ([`crate::channel::Channel`]).

use losos_hivemind::codec::Writer;
use losos_hivemind::hybrid::{HybridSignature, KemCiphertext, SignPublic, Signer};
use losos_hivemind::Error;

use crate::hello::Hello;

/// Which of the two signatures a message is.
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Side {
    Welcome = 1,
    Auth = 2,
}

/// What both signatures and the link's keys cover.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transcript {
    pub hello: Hello,
    pub answer_nonce: [u8; 32],
    pub ciphertext: KemCiphertext,
}

impl Transcript {
    fn bytes(&self, side: Side) -> Vec<u8> {
        let mut w = Writer::default();
        w.byte(side as u8);
        w.0.extend_from_slice(&self.hello.nonce);
        w.0.extend_from_slice(&self.answer_nonce);
        w.bytes(self.hello.from.as_bytes());
        w.bytes(self.hello.to.as_bytes());
        w.bytes(&self.hello.kem.ecdh);
        w.bytes(&self.hello.kem.mlkem);
        w.bytes(&self.ciphertext.ecdh);
        w.bytes(&self.ciphertext.mlkem);
        w.0
    }

    /// One hash of the whole exchange, mixed into the link's keys.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        *blake3::hash(&self.bytes(Side::Auth)).as_bytes()
    }

    /// The answerer's signature, sent with its nonce and ciphertext.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when signing fails.
    pub fn welcome(&self, me: &Signer) -> Result<HybridSignature, Error> {
        me.sign(&self.bytes(Side::Welcome))
    }

    /// The dialler's signature, sent once the welcome checked out.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when signing fails.
    pub fn auth(&self, me: &Signer) -> Result<HybridSignature, Error> {
        me.sign(&self.bytes(Side::Auth))
    }

    /// # Errors
    /// [`Error::WrongId`] unless the answerer's pinned key signed it.
    pub fn check_welcome(&self, answerer: &SignPublic, sig: &HybridSignature) -> Result<(), Error> {
        answerer.verify(&self.bytes(Side::Welcome), sig)
    }

    /// # Errors
    /// [`Error::WrongId`] unless the dialler's pinned key signed it.
    pub fn check_auth(&self, dialler: &SignPublic, sig: &HybridSignature) -> Result<(), Error> {
        dialler.verify(&self.bytes(Side::Auth), sig)
    }
}
