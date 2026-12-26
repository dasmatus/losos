//! The signature algorithms TPM makers sign their certificates with.

use p256::ecdsa::signature::hazmat::PrehashVerifier;
use rsa::pkcs8::DecodePublicKey;
use rsa::signature::Verifier;
use sha2::{Digest, Sha256, Sha384, Sha512};

/// A certificate's signature algorithm, as far as a box checks them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SignatureAlgorithm {
    RsaSha256,
    RsaSha384,
    RsaSha512,
    EcdsaSha256,
    EcdsaSha384,
}

impl SignatureAlgorithm {
    pub(super) fn from_oid(oid: &str) -> Option<SignatureAlgorithm> {
        Some(match oid {
            "1.2.840.113549.1.1.11" => Self::RsaSha256,
            "1.2.840.113549.1.1.12" => Self::RsaSha384,
            "1.2.840.113549.1.1.13" => Self::RsaSha512,
            "1.2.840.10045.4.3.2" => Self::EcdsaSha256,
            "1.2.840.10045.4.3.3" => Self::EcdsaSha384,
            _ => return None,
        })
    }

    /// Whether the key in `spki` made `signature` over `signed`.
    pub(super) fn verify(self, spki: &[u8], signed: &[u8], signature: &[u8]) -> bool {
        match self {
            Self::RsaSha256 => Self::rsa::<Sha256>(spki, signed, signature),
            Self::RsaSha384 => Self::rsa::<Sha384>(spki, signed, signature),
            Self::RsaSha512 => Self::rsa::<Sha512>(spki, signed, signature),
            Self::EcdsaSha256 => Self::ecdsa(spki, &Sha256::digest(signed), signature),
            Self::EcdsaSha384 => Self::ecdsa(spki, &Sha384::digest(signed), signature),
        }
    }

    fn rsa<Hash>(spki: &[u8], signed: &[u8], signature: &[u8]) -> bool
    where
        Hash: Digest + rsa::pkcs8::AssociatedOid,
    {
        let Ok(key) = rsa::PublicKey::from_public_key_der(spki) else {
            return false;
        };
        let Ok(signature) = rsa::pkcs1v15::Signature::try_from(signature) else {
            return false;
        };
        rsa::pkcs1v15::VerifyingKey::<Hash>::new(key)
            .verify(signed, &signature)
            .is_ok()
    }

    /// ECDSA over the digest the algorithm names, on the curve the issuer's
    /// key is on (P-256 or P-384).
    fn ecdsa(spki: &[u8], digest: &[u8], signature: &[u8]) -> bool {
        if let Ok(key) = p256::ecdsa::VerifyingKey::from_public_key_der(spki) {
            return p256::ecdsa::Signature::from_der(signature)
                .is_ok_and(|s| key.verify_prehash(digest, &s).is_ok());
        }
        if let Ok(key) = p384::ecdsa::VerifyingKey::from_public_key_der(spki) {
            return p384::ecdsa::Signature::from_der(signature)
                .is_ok_and(|s| key.verify_prehash(digest, &s).is_ok());
        }
        false
    }
}
