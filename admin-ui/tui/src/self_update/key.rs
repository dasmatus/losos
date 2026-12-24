//! The key releases are signed with, so that whoever can change a release
//! on GitHub still cannot make a computer run what they put there.

use base64::Engine as _;
use rustls::pki_types::alg_id;

use super::install::Agent;
use crate::problem::Problem;

/// The public half of the release key (docs/provisioning/release-key/).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseKey {
    point: Vec<u8>,
}

impl ReleaseKey {
    /// The key this build carries, or `None` before there is one.
    ///
    /// # Errors
    /// When the file holds something that is not an Ed25519 key.
    pub fn built_in() -> Result<Option<ReleaseKey>, Problem> {
        ReleaseKey::parse(include_str!("../../release-key.pem"))
    }

    /// The Ed25519 public key in a PEM file, or `None` when it holds no PEM.
    ///
    /// # Errors
    /// When there is a PEM block and it is not an Ed25519 public key.
    pub fn parse(pem: &str) -> Result<Option<ReleaseKey>, Problem> {
        let Some((_, rest)) = pem.split_once("-----BEGIN ") else {
            return Ok(None);
        };
        rest.strip_prefix("PUBLIC KEY-----")
            .and_then(|rest| rest.split_once("-----END PUBLIC KEY-----"))
            .and_then(|(body, _)| {
                let body: String = body.split_whitespace().collect();
                let der = base64::engine::general_purpose::STANDARD
                    .decode(body)
                    .ok()?;
                // RFC 8410: a fixed header, then the 32 bytes of the key.
                let header = hex::decode("302a300506032b6570032100").ok()?;
                let point = der.strip_prefix(header.as_slice())?;
                (point.len() == 32).then(|| point.to_vec())
            })
            .map(|point| Some(ReleaseKey { point }))
            .ok_or_else(|| ReleaseKey::problem("this losos carries a release key it cannot read"))
    }

    /// Check that `signature` is this key's over `signed`.
    ///
    /// # Errors
    /// When it is not.
    pub fn verify(&self, signed: &[u8], signature: &[u8]) -> Result<(), Problem> {
        let provider = Agent::provider();
        let good = provider
            .signature_verification_algorithms
            .all
            .iter()
            .filter(|one| one.signature_alg_id() == alg_id::ED25519)
            .any(|one| one.verify_signature(&self.point, signed, signature).is_ok());
        if good {
            return Ok(());
        }
        Err(ReleaseKey::problem(
            "the release is not signed with the LosOS release key",
        ))
    }

    pub(crate) fn problem(message: &str) -> Problem {
        Problem::new("losos::self_update::signature", message).help(
            "Nothing was changed. Do not install that release by hand either: \
             ask at https://github.com/dasmatus/losos/issues first.",
        )
    }
}
