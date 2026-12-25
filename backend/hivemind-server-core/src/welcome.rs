//! The answerer's one message of a link's opening: its nonce, the KEM
//! ciphertext and its signature over both and the hello.

use alloc::vec::Vec;

use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::hybrid::{HybridSignature, KemCiphertext};
use losos_hivemind::Error;

use crate::signature::SignatureBytes;

/// The answerer's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Welcome {
    pub nonce: [u8; 32],
    pub ciphertext: KemCiphertext,
    pub signature: HybridSignature,
}

impl Welcome {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::default();
        out.0.extend_from_slice(&self.nonce);
        out.bytes(&self.ciphertext.ecdh);
        out.bytes(&self.ciphertext.mlkem);
        out.0
            .extend_from_slice(&SignatureBytes::encode(&self.signature));
        out.0
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one welcome.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut read = Reader(bytes);
        let nonce = read.take(32)?.try_into().map_err(|_| Error::Malformed)?;
        let ecdh = read.bytes()?.to_vec();
        let mlkem = read.bytes()?.to_vec();
        Ok(Self {
            nonce,
            ciphertext: KemCiphertext { ecdh, mlkem },
            signature: SignatureBytes::decode(read.0)?,
        })
    }
}

#[cfg(test)]
mod tests;
