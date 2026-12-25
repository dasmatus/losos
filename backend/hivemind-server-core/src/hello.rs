//! The dialler's first message: who it is, whom it wants, a fresh nonce
//! and a fresh hybrid KEM key (P-521 + ML-KEM-1024) made for this link
//! alone, so the link's keys die with it.

use alloc::string::String;
use alloc::vec::Vec;

use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::hybrid::KemPublic;
use losos_hivemind::Error;

/// The dialler's first message.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(from, to, kem), copy(nonce), take(from), build)]
pub struct Hello {
    from: String,
    to: String,
    nonce: [u8; 32],
    kem: KemPublic,
}

impl Hello {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::default();
        w.bytes(self.from.as_bytes());
        w.bytes(self.to.as_bytes());
        w.value_mut().extend_from_slice(&self.nonce);
        w.bytes(self.kem.ecdh());
        w.bytes(self.kem.mlkem());
        w.into_value()
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one hello.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        let text = |b: &[u8]| String::from_utf8(b.to_vec()).map_err(|_| Error::Malformed);
        let from = text(r.bytes()?)?;
        let to = text(r.bytes()?)?;
        let nonce = r.take(32)?.try_into().map_err(|_| Error::Malformed)?;
        let ecdh = r.bytes()?.to_vec();
        let mlkem = r.bytes()?.to_vec();
        r.end()?;
        Ok(Self {
            from,
            to,
            nonce,
            kem: KemPublic::new(ecdh, mlkem),
        })
    }
}
