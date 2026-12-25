//! Signing and encrypting what goes back.

use super::{Answer, Request};
use crate::keys::{HostKey, KeyError, SeededKey};
use crate::post_quantum::SealingSubkeys;
use losos_access_core::envelope::Claims;
use pgp::composed::{ArmorOptions, MessageBuilder};
use pgp::crypto::hash::HashAlgorithm;
use pgp::crypto::sym::SymmetricKeyAlgorithm;
use pgp::types::Password;

/// Signing and encrypting what goes back.
pub struct Seal;

impl Seal {
    pub(super) fn sign_and_encrypt(
        signer: &HostKey,
        recipient: &SeededKey,
        plaintext: Vec<u8>,
    ) -> Result<String, KeyError> {
        let mut rng = rand::rng();
        let mut builder = MessageBuilder::from_bytes("", plaintext)
            .seipd_v1(&mut rng, SymmetricKeyAlgorithm::AES256);
        for sub in recipient.sealing_subkeys() {
            builder.encrypt_to_key(&mut rng, sub).map_err(|e| {
                KeyError::Pgp(format!("encrypting to {}: {e}", recipient.fingerprint()))
            })?;
        }
        builder.sign(
            &signer.secret().primary_key,
            Password::empty(),
            HashAlgorithm::Sha256,
        );
        builder
            .to_armored_string(&mut rng, ArmorOptions::default())
            .map_err(|e| KeyError::Pgp(format!("sealing: {e}")))
    }

    /// Seal an answer to the key that signed the request.
    ///
    /// # Errors
    /// Why the call was refused.
    pub fn seal(
        host: &HostKey,
        recipient: &SeededKey,
        nonce: &str,
        status: u16,
        body: serde_json::Value,
    ) -> Result<String, KeyError> {
        let answer = Answer {
            v: Claims::current_version(),
            nonce: nonce.to_string(),
            status,
            body,
        };
        let bytes = serde_json::to_vec(&answer).map_err(|e| KeyError::Pgp(e.to_string()))?;
        Self::sign_and_encrypt(host, recipient, bytes)
    }

    /// The client's half, for tests and for Rust callers: seal `request` from
    /// `client` to the server whose public key is `server`.
    ///
    /// # Errors
    /// Why the call was refused.
    pub fn seal_request(
        client: &HostKey,
        server: &SeededKey,
        request: &Request,
    ) -> Result<String, KeyError> {
        let bytes = serde_json::to_vec(request).map_err(|e| KeyError::Pgp(e.to_string()))?;
        Self::sign_and_encrypt(client, server, bytes)
    }
}
