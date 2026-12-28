//! The two keys and what they are called on their networks.

use alloc::format;
use alloc::string::String;

use ed25519_dalek::SigningKey as Ed25519Key;
use k256::ecdsa::SigningKey;
use sha2::{Digest, Sha256};

use super::{Base58, EvmDecision, Hex};

/// The box's two signing keys.
#[derive(losos_fields::Fields)]
#[fields(get(solana))]
pub struct Keys {
    evm: SigningKey,
    solana: Ed25519Key,
}

impl core::fmt::Debug for Keys {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Keys")
            .field("evm", &self.evm_address())
            .field("solana", &self.solana_address())
            .finish()
    }
}

impl Keys {
    fn derive(label: &[u8], seed: &[u8; 32]) -> [u8; 32] {
        Sha256::new()
            .chain_update(label)
            .chain_update(seed)
            .finalize()
            .into()
    }

    /// Both keys from the credential's 32 bytes.
    ///
    /// # Errors
    /// Only if a derived secp256k1 scalar is zero or past the order, which
    /// SHA-256 output is with probability about 2^-128.
    pub fn from_seed(seed: &[u8; 32]) -> anyhow::Result<Self> {
        let evm = SigningKey::from_slice(&Self::derive(b"losos escrow evm v1", seed))
            .map_err(|_| anyhow::anyhow!("the escrow secret makes no secp256k1 key"))?;
        let solana = Ed25519Key::from_bytes(&Self::derive(b"losos escrow solana v1", seed));
        Ok(Self { evm, solana })
    }

    /// The credential file's text: 64 hex characters.
    ///
    /// # Errors
    /// When the text is anything else.
    pub fn from_hex(text: &str) -> anyhow::Result<Self> {
        let seed: [u8; 32] = Hex::decode(text.trim())
            .and_then(|raw| raw.try_into().ok())
            .ok_or_else(|| anyhow::anyhow!("the escrow secret is not 32 bytes of hex"))?;
        Self::from_seed(&seed)
    }

    /// `0x` and 40 lowercase hex digits.
    #[must_use]
    pub fn evm_address(&self) -> String {
        let point = self.evm.verifying_key().to_sec1_point(false);
        format!(
            "0x{}",
            Hex::encode(&EvmDecision::keccak(&point.as_bytes()[1..])[12..])
        )
    }

    /// Base58, 32 bytes.
    #[must_use]
    pub fn solana_address(&self) -> String {
        Base58::encode(self.solana.verifying_key().as_bytes())
    }

    /// The key for one family of networks.
    #[must_use]
    pub fn address_of(&self, solana: bool) -> String {
        if solana {
            self.solana_address()
        } else {
            self.evm_address()
        }
    }

    /// `0x` + `r ‖ s ‖ v`, `v` 27 or 28, `s` low: the one form the contract
    /// takes.
    pub(super) fn sign_evm(&self, digest: &[u8; 32]) -> String {
        // k256 already normalizes `s` to the low form and folds the flip
        // into the recovery id, so what comes back is the contract's form.
        let (sig, recid) = self.evm.sign_prehash_recoverable(digest);
        let mut out = sig.to_bytes().to_vec();
        out.push(27 + recid.to_byte());
        format!("0x{}", Hex::encode(&out))
    }
}
