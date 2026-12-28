//! ring behind the traits the `no_std` sign-in rules ask for: random
//! bytes, a passkey's signature, and a client's stretched secret.

use losos_sign_in_core::crypto::{NoRandom, PublicKey, Random, Signatures, Stretched, Stretching};
use ring::pbkdf2::{PBKDF2_HMAC_SHA256, PBKDF2_HMAC_SHA512};
use ring::rand::SecureRandom;
use ring::signature::{
    RsaPublicKeyComponents, UnparsedPublicKey, ECDSA_P256_SHA256_ASN1, ED25519,
    RSA_PKCS1_2048_8192_SHA256,
};

/// The system's random source and ring's checks.
#[derive(Debug, Clone, Copy, Default)]
pub struct RingCrypto;

impl Random for RingCrypto {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandom> {
        ring::rand::SystemRandom::new()
            .fill(bytes)
            .map_err(|_| NoRandom)
    }
}

impl Signatures for RingCrypto {
    fn verifies(&self, key: PublicKey<'_>, message: &[u8], signature: &[u8]) -> bool {
        match key {
            PublicKey::Es256(point) => UnparsedPublicKey::new(&ECDSA_P256_SHA256_ASN1, point)
                .verify(message, signature)
                .is_ok(),
            PublicKey::EdDsa(key) => UnparsedPublicKey::new(&ED25519, key)
                .verify(message, signature)
                .is_ok(),
            PublicKey::Rs256 { modulus, exponent } => RsaPublicKeyComponents {
                n: modulus,
                e: exponent,
            }
            .verify(&RSA_PKCS1_2048_8192_SHA256, message, signature)
            .is_ok(),
        }
    }
}

impl Stretching for RingCrypto {
    fn matches(&self, kept: Stretched<'_>, secret: &[u8]) -> bool {
        let algorithm = if kept.wide() {
            PBKDF2_HMAC_SHA512
        } else {
            PBKDF2_HMAC_SHA256
        };
        ring::pbkdf2::verify(
            algorithm,
            kept.into_rounds(),
            kept.salt(),
            secret,
            kept.hash(),
        )
        .is_ok()
    }
}

#[cfg(test)]
mod tests;
