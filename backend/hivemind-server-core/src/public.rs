//! A paired box's hybrid public key as the index keeps it.

use alloc::vec::Vec;

use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::hybrid::SignPublic;
use losos_hivemind::Error;

/// [`SignPublic`] to and from bytes.
pub struct PublicBytes;

impl PublicBytes {
    #[must_use]
    pub fn encode(public: &SignPublic) -> Vec<u8> {
        let mut w = Writer::default();
        w.bytes(public.ecdsa());
        w.bytes(public.mldsa());
        w.into_value()
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one key.
    pub fn decode(bytes: &[u8]) -> Result<SignPublic, Error> {
        let mut r = Reader::new(bytes);
        let ecdsa = r.bytes()?.to_vec();
        let mldsa = r.bytes()?.to_vec();
        r.end()?;
        Ok(SignPublic::new(ecdsa, mldsa))
    }
}
