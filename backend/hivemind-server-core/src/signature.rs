//! A hybrid signature as a link carries it.

use alloc::vec::Vec;

use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::hybrid::HybridSignature;
use losos_hivemind::Error;

/// [`HybridSignature`] to and from bytes.
pub struct SignatureBytes;

impl SignatureBytes {
    #[must_use]
    pub fn encode(sig: &HybridSignature) -> Vec<u8> {
        let mut out = Writer::default();
        out.bytes(sig.ecdsa());
        out.bytes(sig.mldsa());
        out.value().clone()
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one signature.
    pub fn decode(bytes: &[u8]) -> Result<HybridSignature, Error> {
        let mut read = Reader::new(bytes);
        let ecdsa = read.bytes()?.to_vec();
        let mldsa = read.bytes()?.to_vec();
        read.end()?;
        Ok(HybridSignature::new(ecdsa, mldsa))
    }
}
