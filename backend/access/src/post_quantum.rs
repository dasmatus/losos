//! The host key's post-quantum encryption subkey: ML-KEM-768+X25519 as
//! RFC 9980 defines it, beside the Curve25519 one. A request sealed to it
//! stays closed to someone who records it today and has a quantum computer
//! later; a client that does not know the algorithm (`GnuPG` 2.4, OpenPGP.js
//! 6) skips the subkey and keeps sealing to the classical one.

use std::path::Path;

use pgp::composed::{
    EncryptionCaps, KeyType, SignedPublicSubKey, SignedSecretKey, SignedSecretSubKey, SubkeyParams,
    SubkeyParamsBuilder,
};
use pgp::crypto::public_key::PublicKeyAlgorithm;
use pgp::packet::{KeyFlags, PubKeyInner, PublicSubkey, SecretSubkey};
use pgp::types::{KeyDetails, KeyVersion, Password, Timestamp};

use crate::keys::{encryption_subkeys, write_private, HostKey, KeyError, SeededKey};

/// The subkeys a sealed message goes to.
pub(crate) trait SealingSubkeys {
    /// The post-quantum encryption subkeys when the key has any, else
    /// every encryption subkey. Sealing to both kinds would leave a
    /// classical copy of the session key in the message, which is the
    /// part a recording can be opened through.
    fn sealing_subkeys(&self) -> Vec<&SignedPublicSubKey>;
}

impl SealingSubkeys for SeededKey {
    fn sealing_subkeys(&self) -> Vec<&SignedPublicSubKey> {
        let all = encryption_subkeys(self.key());
        let hybrid: Vec<_> = all
            .iter()
            .copied()
            .filter(|sub| sub.key.algorithm() == PublicKeyAlgorithm::MlKem768X25519)
            .collect();
        if hybrid.is_empty() {
            all
        } else {
            hybrid
        }
    }
}

/// Adds the post-quantum subkey to a host key made before it existed.
pub(crate) struct HybridSubkey;

impl HybridSubkey {
    /// The subkey new host keys get beside the Curve25519 one.
    pub(crate) fn params() -> Result<SubkeyParams, KeyError> {
        SubkeyParamsBuilder::default()
            .key_type(KeyType::MlKem768X25519)
            .can_encrypt(EncryptionCaps::All)
            .build()
            .map_err(|e| KeyError::Pgp(format!("the post-quantum subkey: {e}")))
    }

    /// Whether `secret` already carries one.
    pub(crate) fn present(secret: &SignedSecretKey) -> bool {
        secret
            .secret_subkeys
            .iter()
            .any(|sub| sub.key.algorithm() == PublicKeyAlgorithm::MlKem768X25519)
    }

    /// Make one and bind it to `secret`'s primary, which signs the binding.
    /// The primary and the old subkey stay as they were, so the fingerprint
    /// a client pinned does not change.
    pub(crate) fn bind(secret: &mut SignedSecretKey) -> Result<(), KeyError> {
        let pgp =
            |what: &'static str| move |e: pgp::errors::Error| KeyError::Pgp(format!("{what}: {e}"));
        let mut rng = rand::rng();
        let (public_params, secret_params) = KeyType::MlKem768X25519
            .generate(&mut rng)
            .map_err(pgp("generating the post-quantum subkey"))?;
        let inner = PubKeyInner::new(
            KeyVersion::V4,
            PublicKeyAlgorithm::MlKem768X25519,
            Timestamp::now(),
            None,
            public_params,
        )
        .map_err(pgp("the post-quantum subkey"))?;
        let public = PublicSubkey::from_inner(inner).map_err(pgp("the post-quantum subkey"))?;
        let sub =
            SecretSubkey::new(public, secret_params).map_err(pgp("the post-quantum subkey"))?;
        let mut flags = KeyFlags::default();
        flags.set_encrypt_comms(true);
        flags.set_encrypt_storage(true);
        let primary_public = secret.primary_key.public_key().clone();
        let binding = sub
            .sign(
                &mut rng,
                &secret.primary_key,
                &primary_public,
                &Password::empty(),
                flags,
                None,
            )
            .map_err(pgp("binding the post-quantum subkey"))?;
        let signed = SignedSecretSubKey::new(sub, vec![binding]);
        secret.public_subkeys.push(signed.signed_public_key());
        secret.secret_subkeys.push(signed);
        Ok(())
    }
}

impl HostKey {
    /// `key` as read from `path`, with the post-quantum subkey bound and the
    /// file rewritten when it had none yet: a box made before it gets one on
    /// its next start, under the same fingerprint.
    pub(crate) fn upgraded(path: &Path, key: HostKey) -> Result<HostKey, KeyError> {
        if HybridSubkey::present(key.secret()) {
            return Ok(key);
        }
        let mut secret = key.into_secret();
        HybridSubkey::bind(&mut secret)?;
        let key = HostKey::from_secret(secret)?;
        write_private(path, key.armored_secret()?.as_bytes()).map_err(|source| KeyError::Io {
            what: format!("writing {}", path.display()),
            source,
        })?;
        Ok(key)
    }
}

#[cfg(test)]
mod tests;
