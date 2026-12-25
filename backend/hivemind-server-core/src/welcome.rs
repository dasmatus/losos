//! The answerer's one message of a link's opening: its nonce, the KEM
//! ciphertext and its signature over both and the hello.

use alloc::vec::Vec;

use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::hybrid::{HybridSignature, KemCiphertext};
use losos_hivemind::Error;

use crate::signature::SignatureBytes;

/// The answerer's message.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(parts, build)]
pub struct Welcome {
    nonce: [u8; 32],
    ciphertext: KemCiphertext,
    signature: HybridSignature,
}

impl Welcome {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::default();
        out.value_mut().extend_from_slice(&self.nonce);
        out.bytes(self.ciphertext.ecdh());
        out.bytes(self.ciphertext.mlkem());
        out.value_mut()
            .extend_from_slice(&SignatureBytes::encode(&self.signature));
        out.value().clone()
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one welcome.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut read = Reader::new(bytes);
        let nonce = read.take(32)?.try_into().map_err(|_| Error::Malformed)?;
        let ecdh = read.bytes()?.to_vec();
        let mlkem = read.bytes()?.to_vec();
        Ok(Self {
            nonce,
            ciphertext: KemCiphertext::new(ecdh, mlkem),
            signature: SignatureBytes::decode(read.value())?,
        })
    }
}

#[cfg(test)]
mod tests;
