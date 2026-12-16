//! Pairing two boxes that share their storage: the owner of one box is
//! shown a code and types it on the other. Each side proves it knows the
//! code over its own public key, so a box in the middle without the code
//! cannot put its key in place of either. The code is 100 random bits and
//! works once, for ten minutes.

use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::hybrid::SignPublic;
use losos_hivemind::Error;

/// Which side a proof is for, so one side's proof never passes as the other's.
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Role {
    Shown = 1,
    Typed = 2,
}

/// The pairing code as the owner sees it: 20 characters of base32.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Code(pub String);

/// One side's key and its proof of the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub public: SignPublic,
    pub proof: [u8; 32],
}

impl Code {
    /// A fresh code from 13 random bytes (the first 100 bits are used).
    #[must_use]
    pub fn from_random(bytes: &[u8; 13]) -> Self {
        let alphabet = b"abcdefghijkmnpqrstuvwxyz23456789";
        let mut bits = 0u128;
        for b in bytes {
            bits = (bits << 8) | u128::from(*b);
        }
        let text = (0..20)
            .map(|i| char::from(alphabet[usize::try_from((bits >> (i * 5)) & 31).unwrap_or(0)]))
            .collect();
        Self(text)
    }

    fn key(&self) -> [u8; 32] {
        let typed: String = self.0.chars().filter(char::is_ascii_alphanumeric).collect();
        blake3::derive_key(
            "losos hivemind 2026-12 pairing code",
            typed.to_lowercase().as_bytes(),
        )
    }

    fn proof(&self, role: Role, public: &SignPublic) -> [u8; 32] {
        let mut w = Writer::default();
        w.byte(role as u8);
        w.bytes(&public.ecdsa);
        w.bytes(&public.mldsa);
        *blake3::keyed_hash(&self.key(), &w.0).as_bytes()
    }

    /// The offer of the box that showed the code.
    #[must_use]
    pub fn shown_offer(&self, public: SignPublic) -> Offer {
        let proof = self.proof(Role::Shown, &public);
        Offer { public, proof }
    }

    /// The offer of the box the code was typed on.
    #[must_use]
    pub fn typed_offer(&self, public: SignPublic) -> Offer {
        let proof = self.proof(Role::Typed, &public);
        Offer { public, proof }
    }

    /// The key in the other side's `offer`, if it knew this code.
    ///
    /// # Errors
    /// [`Error::WrongId`] when the proof does not match.
    pub fn accept(&self, offer: &Offer, from_shown_side: bool) -> Result<SignPublic, Error> {
        let role = if from_shown_side {
            Role::Shown
        } else {
            Role::Typed
        };
        let want = self.proof(role, &offer.public);
        let same = want
            .iter()
            .zip(offer.proof.iter())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0;
        if same {
            Ok(offer.public.clone())
        } else {
            Err(Error::WrongId)
        }
    }
}

impl Offer {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::default();
        w.bytes(&self.public.ecdsa);
        w.bytes(&self.public.mldsa);
        w.0.extend_from_slice(&self.proof);
        w.0
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one offer.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader(bytes);
        let ecdsa = r.bytes()?.to_vec();
        let mldsa = r.bytes()?.to_vec();
        let proof = r.take(32)?.try_into().map_err(|_| Error::Malformed)?;
        r.end()?;
        Ok(Self {
            public: SignPublic { ecdsa, mldsa },
            proof,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Code, Offer};
    use losos_hivemind::hybrid::Signer;

    #[test]
    fn both_boxes_learn_each_others_key() {
        let code = Code::from_random(&[7; 13]);
        assert_eq!(code.0.len(), 20);
        let (a, b) = (
            Signer::generate().expect("a"),
            Signer::generate().expect("b"),
        );
        let shown = code.shown_offer(a.public());
        let typed = Code(code.0.to_uppercase()).typed_offer(b.public());
        let shown = Offer::decode(&shown.encode()).expect("decode");
        assert_eq!(code.accept(&typed, false), Ok(b.public()));
        assert_eq!(code.accept(&shown, true), Ok(a.public()));
    }

    #[test]
    fn a_box_without_the_code_is_refused() {
        let code = Code::from_random(&[7; 13]);
        let wrong = Code::from_random(&[8; 13]);
        let m = Signer::generate().expect("m");
        assert!(code.accept(&wrong.typed_offer(m.public()), false).is_err());
    }

    #[test]
    fn a_proof_for_one_side_does_not_pass_for_the_other() {
        let code = Code::from_random(&[7; 13]);
        let a = Signer::generate().expect("a");
        assert!(code.accept(&code.shown_offer(a.public()), false).is_err());
    }
}
