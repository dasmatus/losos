//! How a link between two paired boxes opens. The dialler sends a fresh
//! hybrid KEM key; the answerer encapsulates a secret to it. Each side
//! signs everything said so far with its hybrid key, so nothing can be
//! replayed on another link, toward another box, or with another key put
//! in. Only a box paired before is accepted.

// The signatures are ECDSA P-521 + ML-DSA-87:
//
//   dialler  -> hello   { from, to, nonce c, kem key k }
//   answerer -> welcome { nonce s, kem ciphertext e, S(answerer, "welcome", ...) }
//   dialler  -> auth    { S(dialler, "auth", ...) }
//
// Every frame after that is sealed with keys from the KEM secret and the
// transcript (the server's `channel` module).

use alloc::vec::Vec;

use losos_hivemind::codec::Writer;
use losos_hivemind::hybrid::KemCiphertext;

use crate::hello::Hello;

/// Which of the two signatures a message is.
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Side {
    Welcome = 1,
    Auth = 2,
}

/// What both signatures and the link's keys cover.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(hello, ciphertext), with(answer_nonce, ciphertext), build)]
pub struct Transcript {
    hello: Hello,
    answer_nonce: [u8; 32],
    ciphertext: KemCiphertext,
}

impl Transcript {
    fn bytes(&self, side: Side) -> Vec<u8> {
        let mut w = Writer::default();
        w.byte(side as u8);
        w.value_mut().extend_from_slice(&self.hello.nonce());
        w.value_mut().extend_from_slice(&self.answer_nonce);
        w.bytes(self.hello.from().as_bytes());
        w.bytes(self.hello.to().as_bytes());
        w.bytes(self.hello.kem().ecdh());
        w.bytes(self.hello.kem().mlkem());
        w.bytes(self.ciphertext.ecdh());
        w.bytes(self.ciphertext.mlkem());
        w.value().clone()
    }

    /// One hash of the whole exchange, mixed into the link's keys.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        *blake3::hash(&self.bytes(Side::Auth)).as_bytes()
    }

    /// What the answerer signs, sent with its nonce and ciphertext.
    #[must_use]
    pub fn welcome_bytes(&self) -> Vec<u8> {
        self.bytes(Side::Welcome)
    }

    /// What the dialler signs once the welcome checked out.
    #[must_use]
    pub fn auth_bytes(&self) -> Vec<u8> {
        self.bytes(Side::Auth)
    }
}
