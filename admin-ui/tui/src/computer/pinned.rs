//! The key a box's certificate is pinned by.

use super::element;
use crate::computer::base64;
use sha2::{Digest, Sha256};

/// The key a box's certificate is pinned by.
pub struct Pinned;

impl Pinned {
    /// `sha256//<base64>` of a certificate's public key, as git's
    /// `http.pinnedPubkey` (libcurl's `CURLOPT_PINNEDPUBLICKEY`) takes it.
    #[must_use]
    pub fn pinned_public_key(cert_der: &[u8]) -> Option<String> {
        let spki = Self::subject_public_key_info(cert_der)?;
        Some(format!("sha256//{}", base64(&Sha256::digest(spki))))
    }

    /// The `subjectPublicKeyInfo` of an X.509 certificate, DER: the seventh
    /// element of `tbsCertificate`, after the optional version.
    #[must_use]
    pub fn subject_public_key_info(cert: &[u8]) -> Option<&[u8]> {
        let (_, certificate, _) = element(cert)?;
        let (_, tbs, _) = element(certificate)?;
        let mut rest = tbs;
        if rest.first() == Some(&0xA0) {
            rest = element(rest)?.2;
        }
        // serialNumber, signature, issuer, validity, subject.
        for _ in 0..5 {
            rest = element(rest)?.2;
        }
        let (whole, _, _) = element(rest)?;
        (whole.first() == Some(&0x30)).then_some(whole)
    }
}
