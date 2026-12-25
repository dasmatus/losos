//! Keys seeded at install, and who may sign with them.

use super::{encryption_subkeys, KeyError, SeededKey};
use crate::fingerprint_hex;
use pgp::composed::SignedPublicKey;
use pgp::types::KeyDetails;
use pgp::types::VerifyingKey;

impl SeededKey {
    pub(crate) fn from_key(key: SignedPublicKey) -> Result<SeededKey, KeyError> {
        let fingerprint = fingerprint_hex(&key.fingerprint());
        key.verify_bindings()
            .map_err(|e| KeyError::Unusable(format!("{fingerprint}: {e}")))?;
        if encryption_subkeys(&key).is_empty() {
            return Err(KeyError::Unusable(format!(
                "{fingerprint} has no encryption subkey, so no answer could be sealed to it"
            )));
        }
        let user_ids = key
            .details
            .users
            .iter()
            .map(|u| String::from_utf8_lossy(u.id.id()).into_owned())
            .collect();
        let created = i64::from(key.created_at().as_secs());
        Ok(SeededKey {
            fingerprint,
            user_ids,
            created,
            key,
        })
    }

    /// The primary key and every subkey bound for signing: what may have made
    /// a request's signature. gpg signs with the primary unless the key has a
    /// signing subkey.
    pub(crate) fn verifiers(&self) -> Vec<&dyn VerifyingKey> {
        let mut out: Vec<&dyn VerifyingKey> = vec![&self.key.primary_key];
        for sub in &self.key.public_subkeys {
            if sub.signatures.iter().any(|s| s.key_flags().sign()) {
                out.push(&sub.key);
            }
        }
        out
    }
}
