//! Pairing two boxes that share their storage: one shows a code, its owner
//! types it on the other. Each side proves the code over its own name, link
//! address and public key, so a box in the middle without the code can swap
//! neither key nor address. The code is 100 random bits.

use alloc::string::String;
use alloc::vec::Vec;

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
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), get, edit, take, new)]
pub struct Code(String);

/// What a side says about itself: its name and where its link answers.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(with, new)]
pub struct Claim<'a> {
    name: &'a str,
    url: &'a str,
}

/// One side's key and its proof of the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    public: SignPublic,
    proof: [u8; 32],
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

    fn proof(&self, role: Role, claim: Claim<'_>, public: &SignPublic) -> [u8; 32] {
        let mut w = Writer::default();
        w.byte(role as u8);
        w.bytes(claim.name.as_bytes());
        w.bytes(claim.url.as_bytes());
        w.bytes(public.ecdsa());
        w.bytes(public.mldsa());
        *blake3::keyed_hash(&self.key(), w.value()).as_bytes()
    }

    /// The offer of the box that showed the code.
    #[must_use]
    pub fn shown_offer(&self, claim: Claim<'_>, public: SignPublic) -> Offer {
        let proof = self.proof(Role::Shown, claim, &public);
        Offer { public, proof }
    }

    /// The offer of the box the code was typed on.
    #[must_use]
    pub fn typed_offer(&self, claim: Claim<'_>, public: SignPublic) -> Offer {
        let proof = self.proof(Role::Typed, claim, &public);
        Offer { public, proof }
    }

    /// The key in the other side's `offer`, if it knew this code and its
    /// proof covers the name and address in `claim`.
    ///
    /// # Errors
    /// [`Error::WrongId`] when the proof does not match.
    pub fn accept(
        &self,
        claim: Claim<'_>,
        offer: &Offer,
        from_shown_side: bool,
    ) -> Result<SignPublic, Error> {
        let role = if from_shown_side {
            Role::Shown
        } else {
            Role::Typed
        };
        let want = self.proof(role, claim, &offer.public);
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
        w.bytes(self.public.ecdsa());
        w.bytes(self.public.mldsa());
        w.value_mut().extend_from_slice(&self.proof);
        w.into_value()
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one offer.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        let ecdsa = r.bytes()?.to_vec();
        let mldsa = r.bytes()?.to_vec();
        let proof = r.take(32)?.try_into().map_err(|_| Error::Malformed)?;
        r.end()?;
        Ok(Self {
            public: SignPublic::new(ecdsa, mldsa),
            proof,
        })
    }
}
