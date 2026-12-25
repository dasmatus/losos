//! What each side of a pairing sends the other: its name, its link
//! address and its offer.

use alloc::string::String;
use alloc::vec::Vec;

use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::hybrid::SignPublic;
use losos_hivemind::Error;

use crate::pairing::{Claim, Code, Offer};
use crate::peer::Peer;
use crate::public::PublicBytes;

/// This box as the other side of a pairing learns it.
pub struct Card<'a> {
    pub name: &'a str,
    pub url: &'a str,
    pub public: &'a SignPublic,
}

/// The other box's message, not yet believed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Introduction {
    pub name: String,
    pub url: String,
    pub offer: Offer,
}

impl Card<'_> {
    fn claim(&self) -> Claim<'_> {
        Claim {
            name: self.name,
            url: self.url,
        }
    }

    fn sent(&self, offer: Offer) -> Introduction {
        Introduction {
            name: self.name.into(),
            url: self.url.into(),
            offer,
        }
    }

    /// What this box sends when `code` was typed on it.
    #[must_use]
    pub fn typed(&self, code: &Code) -> Introduction {
        self.sent(code.typed_offer(self.claim(), self.public.clone()))
    }

    /// What this box answers when it showed `code`.
    #[must_use]
    pub fn shown(&self, code: &Code) -> Introduction {
        self.sent(code.shown_offer(self.claim(), self.public.clone()))
    }
}

impl Introduction {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::default();
        out.bytes(self.name.as_bytes());
        out.bytes(self.url.as_bytes());
        out.bytes(&self.offer.encode());
        out.0
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one introduction.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut read = Reader(bytes);
        let text = |raw: &[u8]| String::from_utf8(raw.to_vec()).map_err(|_| Error::Malformed);
        let name = text(read.bytes()?)?;
        let url = text(read.bytes()?)?;
        let offer = Offer::decode(read.bytes()?)?;
        read.end()?;
        Ok(Self { name, url, offer })
    }

    /// The box to pin, if its offer proves `code` for its own name and
    /// address.
    ///
    /// # Errors
    /// [`Error::WrongId`] when the proof does not match.
    pub fn accept(self, code: &Code, from_shown_side: bool) -> Result<Peer, Error> {
        let claim = Claim {
            name: &self.name,
            url: &self.url,
        };
        let public = code.accept(claim, &self.offer, from_shown_side)?;
        Ok(Peer {
            name: self.name,
            public: PublicBytes::encode(&public),
            url: self.url,
        })
    }
}

#[cfg(test)]
mod tests;
