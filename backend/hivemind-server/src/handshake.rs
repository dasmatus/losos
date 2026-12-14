//! How a link between two paired boxes opens. Each side signs both
//! nonces and both names with its hybrid key (ECDSA P-521 + ML-DSA-87),
//! so no signature can be replayed on another link or toward another box.
//! Only a box paired before is accepted; nothing is learned on first use.
//!
//!   dialler  -> hello   { from, to, nonce c }
//!   answerer -> welcome { nonce s, S(answerer, "welcome", c, s, from, to) }
//!   dialler  -> auth    { S(dialler, "auth", c, s, from, to) }

use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::hybrid::{HybridSignature, SignPublic, Signer};
use losos_hivemind::Error;

/// Which of the two signatures a message is.
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Side {
    Welcome = 1,
    Auth = 2,
}

/// The dialler's first message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hello {
    pub from: String,
    pub to: String,
    pub nonce: [u8; 32],
}

/// What both signatures cover.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transcript {
    pub hello: Hello,
    pub answer_nonce: [u8; 32],
}

impl Transcript {
    fn bytes(&self, side: Side) -> Vec<u8> {
        let mut w = Writer::default();
        w.byte(side as u8);
        w.0.extend_from_slice(&self.hello.nonce);
        w.0.extend_from_slice(&self.answer_nonce);
        w.bytes(self.hello.from.as_bytes());
        w.bytes(self.hello.to.as_bytes());
        w.0
    }

    /// The answerer's signature, sent with its nonce.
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

impl Hello {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::default();
        w.bytes(self.from.as_bytes());
        w.bytes(self.to.as_bytes());
        w.0.extend_from_slice(&self.nonce);
        w.0
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one hello.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader(bytes);
        let text = |b: &[u8]| String::from_utf8(b.to_vec()).map_err(|_| Error::Malformed);
        let from = text(r.bytes()?)?;
        let to = text(r.bytes()?)?;
        let nonce = r.take(32)?.try_into().map_err(|_| Error::Malformed)?;
        r.end()?;
        Ok(Self { from, to, nonce })
    }
}

#[cfg(test)]
mod tests {
    use super::{Hello, Transcript};
    use losos_hivemind::hybrid::Signer;
    use losos_hivemind::Error;

    fn transcript() -> Transcript {
        let hello = Hello {
            from: "a.local".into(),
            to: "b.local".into(),
            nonce: [1; 32],
        };
        assert_eq!(Hello::decode(&hello.encode()), Ok(hello.clone()));
        Transcript {
            hello,
            answer_nonce: [2; 32],
        }
    }

    #[test]
    fn both_sides_prove_their_keys() {
        let (a, b) = (
            Signer::generate().expect("a"),
            Signer::generate().expect("b"),
        );
        let t = transcript();
        let welcome = t.welcome(&b).expect("sign");
        assert_eq!(t.check_welcome(&b.public(), &welcome), Ok(()));
        let auth = t.auth(&a).expect("sign");
        assert_eq!(t.check_auth(&a.public(), &auth), Ok(()));
    }

    #[test]
    fn a_welcome_cannot_stand_in_for_an_auth() {
        let b = Signer::generate().expect("b");
        let t = transcript();
        let welcome = t.welcome(&b).expect("sign");
        assert_eq!(t.check_auth(&b.public(), &welcome), Err(Error::WrongId));
    }

    #[test]
    fn a_signature_does_not_carry_to_another_link() {
        let b = Signer::generate().expect("b");
        let t = transcript();
        let welcome = t.welcome(&b).expect("sign");
        let other = Transcript {
            answer_nonce: [3; 32],
            ..t
        };
        assert_eq!(
            other.check_welcome(&b.public(), &welcome),
            Err(Error::WrongId)
        );
    }

    #[test]
    fn an_unpaired_key_is_refused() {
        let (b, stranger) = (
            Signer::generate().expect("b"),
            Signer::generate().expect("s"),
        );
        let t = transcript();
        let welcome = t.welcome(&stranger).expect("sign");
        assert_eq!(t.check_welcome(&b.public(), &welcome), Err(Error::WrongId));
    }
}
