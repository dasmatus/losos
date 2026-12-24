//! A gateway's passport: who runs it, signed by them with `OpenPGP`.
//!
//! The owner signs a short statement naming the gateway's URL, its Ed25519
//! key (made on the gateway, private half never leaving it), where their 2%
//! of the market fee goes on each network, and an expiry. The box verifies
//! the signature with the key that came with it, checks the key itself
//! (self-signatures, not revoked, not expired), and shows the key's user id
//! and fingerprint as the gateway's owner. The fingerprint is pinned to the
//! URL the first time a box sees it, so a later passport for the same URL
//! from another key is refused.
//!
//! The statement is plain text so an owner can read what they sign:
//!
//! ```text
//! losos-gateway-passport-v1
//! url: https://gw.example.net
//! edge-key: 3b6a27bc…(64 hex)
//! owner-payout base: 0x52908400098527886E0F7030069857D2E4169EE7
//! owner-payout solana: 7EcDhSYGxXyscszYEp35KHN8vvw3svAuLKTzXwCFLtV
//! not-after: 1798761600
//! ```

use losos_access_core::gateway::passport::Payout;
pub use losos_access_core::gateway::passport::{Owner, PassportError, Statement};
use pgp::composed::{Deserializable, DetachedSignature, SignedPublicKey};
use pgp::types::KeyDetails;

use crate::fingerprint_hex;

pub const PREFIX: &str = Statement::heading();

/// A network name: lower-case letters, digits and dashes.
#[must_use]
pub fn network_ok(name: &str) -> bool {
    Payout::network_ok(name)
}

/// A payout address in the shape its network uses: `0x` and 40 hex digits
/// on an EVM network, 32 to 44 base58 characters on Solana.
#[must_use]
pub fn address_ok(network: &str, address: &str) -> bool {
    Payout { network, address }.address_ok()
}

/// The address as compared: EVM hex in lower case, Solana as written.
#[must_use]
pub fn normalize_address(network: &str, address: &str) -> String {
    Payout { network, address }.normalized()
}

fn key_err(e: impl std::fmt::Display) -> PassportError {
    PassportError::Key(e.to_string())
}

/// Check the owner's key on its own: it parses, its self-signatures verify,
/// it carries no revocation, it has a user id, and it has not expired.
///
/// # Errors
/// Why the passport does not hold.
pub fn check_owner_key(armored: &str, now: i64) -> Result<(SignedPublicKey, Owner), PassportError> {
    let (key, _) = SignedPublicKey::from_string(armored.trim_start()).map_err(key_err)?;
    key.verify_bindings().map_err(key_err)?;
    if !key.details.revocation_signatures.is_empty() {
        return Err(PassportError::Key("the key is revoked".into()));
    }
    let user = key
        .details
        .users
        .iter()
        .find(|u| u.is_primary())
        .or_else(|| key.details.users.first())
        .ok_or_else(|| PassportError::Key("the key has no user id".into()))?;
    let created = i64::from(key.created_at().as_secs());
    let expires = user
        .signatures
        .iter()
        .filter_map(|s| s.key_expiration_time()?.as_secs())
        .map(|d| created + i64::from(d))
        .max();
    if expires.is_some_and(|at| now >= at) {
        return Err(PassportError::Key("the key has expired".into()));
    }
    let owner = Owner {
        fingerprint: fingerprint_hex(&key.fingerprint()),
        user_id: String::from_utf8_lossy(user.id.id()).into_owned(),
    };
    Ok((key, owner))
}

/// Did `key` (its primary key, or a bound signing subkey) make the armored
/// detached `signature` over exactly `data`?
#[must_use]
pub fn signed_by(key: &SignedPublicKey, signature: &str, data: &[u8]) -> bool {
    let Ok((sig, _)) = DetachedSignature::from_string(signature.trim_start()) else {
        return false;
    };
    sig.verify(&key.primary_key, data).is_ok()
        || key.public_subkeys.iter().any(|sub| {
            sub.verify_bindings(&key.primary_key).is_ok()
                && sub.signatures.iter().any(|s| s.key_flags().sign())
                && sig.verify(&sub.key, data).is_ok()
        })
}

/// Verify a passport: the owner's key, their detached signature over the
/// statement's exact bytes (by the primary key or a signing subkey), the
/// statement's form and its expiry.
/// # Errors
/// Why the passport does not hold.
pub fn verify(
    statement: &str,
    signature: &str,
    owner_key: &str,
    now: i64,
) -> Result<(Statement, Owner), PassportError> {
    let (key, owner) = check_owner_key(owner_key, now)?;
    if !signed_by(&key, signature, statement.as_bytes()) {
        return Err(PassportError::Signature);
    }
    Ok((Statement::in_force(statement, now)?, owner))
}

#[cfg(test)]
pub(crate) mod tests;
