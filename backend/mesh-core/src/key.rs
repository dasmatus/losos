//! One box's own signing key, the `mesh-config-key` credential.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use ed25519_dalek::{Signer as _, SigningKey};

use crate::digest::Hex;
use crate::seal::{Line, Statement};

/// The credential holds something other than 64 hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the mesh signing key is not 32 bytes of hex")]
pub struct NotAKey;

/// One box's signing key (the `mesh-config-key` credential, 32 hex bytes).
pub struct MeshKey(SigningKey);

impl core::fmt::Debug for MeshKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("MeshKey").field(&self.public()).finish()
    }
}

impl MeshKey {
    /// The key from the credential's text: 64 hex digits, the Ed25519 seed.
    ///
    /// # Errors
    /// When the text is anything else.
    pub fn from_hex(text: &str) -> Result<Self, NotAKey> {
        let seed: Vec<u8> = Hex::decode(text.trim()).ok_or(NotAKey)?;
        let seed: [u8; 32] = seed.try_into().map_err(|_| NotAKey)?;
        Ok(Self(SigningKey::from_bytes(&seed)))
    }

    /// `ed25519:<base64>`, the form `losos.autoprovision.trustedKeys` lists.
    #[must_use]
    pub fn public(&self) -> String {
        format!(
            "ed25519:{}",
            STANDARD.encode(self.0.verifying_key().as_bytes())
        )
    }

    /// The signature file for `text`, pushed by `box_name` at `at`.
    #[must_use]
    pub fn seal(&self, text: &str, box_name: &str, at: i64) -> String {
        let signature = self.0.sign(&Statement::bytes(text, box_name, at));
        let signature = STANDARD.encode(signature.to_bytes());
        format!(
            "{}\n{} {box_name}\n{} {at}\n{} {}\n{} {signature}\n",
            Line::Header.word(),
            Line::Box.word(),
            Line::At.word(),
            Line::Key.word(),
            self.public(),
            Line::Sig.word(),
        )
    }
}
