//! Password hashes: argon2id in PHC form, with the parameters Authelia
//! used, so the hashes an older box made still check out.

use alloc::string::{String, ToString};

use anyhow::anyhow;
use argon2::password_hash::{phc, PasswordHasher, PasswordVerifier};
use argon2::{Algorithm, Argon2, Params, Version};

use crate::password::Secret;
use crate::random::Random;

/// Makes and checks password hashes.
#[derive(Debug, Clone, Copy)]
pub struct PasswordHash;

impl PasswordHash {
    /// Hash `secret` (`m=65536,t=3,p=4`, 32-byte key) with a fresh 16-byte
    /// salt.
    ///
    /// # Errors
    /// When there are no random bytes or argon2 refuses.
    pub fn make(secret: &Secret, random: &impl Random) -> anyhow::Result<String> {
        let params = Params::new(65_536, 3, 4, Some(32))
            .map_err(|error| anyhow!("argon2 parameters: {error}"))?;
        let mut salt = [0u8; 16];
        random.fill(&mut salt)?;
        let hash: phc::PasswordHash = Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
            .hash_password_with_salt(secret.expose().as_bytes(), &salt)
            .map_err(|error| anyhow!("hashing a password: {error}"))?;
        Ok(hash.to_string())
    }

    /// Whether `secret` is the password behind `hash`.
    #[must_use]
    pub fn matches(hash: &str, secret: &Secret) -> bool {
        phc::PasswordHash::new(hash).is_ok_and(|parsed| {
            Argon2::default()
                .verify_password(secret.expose().as_bytes(), &parsed)
                .is_ok()
        })
    }
}
