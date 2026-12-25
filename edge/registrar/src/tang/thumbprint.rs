//! The names of a Tang server's keys.

use super::TangError;
use base64::Engine as _;
use std::path::Path;

/// The names of a Tang server's keys.
pub struct Thumbprint;

impl Thumbprint {
    /// The RFC 7638 SHA-256 thumbprint of the signing key in a `tangd-keygen`
    /// directory: what `tang-show-keys` prints and Clevis checks.
    pub(crate) async fn signing_thumbprint(keys: &Path) -> Result<String, TangError> {
        let mut entries = tokio::fs::read_dir(keys).await?;
        while let Some(e) = entries.next_entry().await? {
            let Ok(text) = tokio::fs::read_to_string(e.path()).await else {
                continue;
            };
            let Ok(jwk) = serde_json::from_str::<serde_json::Value>(&text) else {
                continue;
            };
            let signs = jwk["key_ops"]
                .as_array()
                .is_some_and(|ops| ops.iter().any(|o| o == "sign"));
            if signs {
                return Self::ec_thumbprint(&jwk)
                    .ok_or_else(|| TangError::Tangd("signing key is not EC".into()));
            }
        }
        Err(TangError::Tangd("no signing key".into()))
    }

    /// RFC 7638 over an EC public key: the required members in lexical order,
    /// no whitespace, SHA-256, base64url without padding.
    #[must_use]
    pub fn ec_thumbprint(jwk: &serde_json::Value) -> Option<String> {
        let member = |k: &str| jwk[k].as_str();
        if member("kty")? != "EC" {
            return None;
        }
        let canonical = format!(
            r#"{{"crv":"{}","kty":"EC","x":"{}","y":"{}"}}"#,
            member("crv")?,
            member("x")?,
            member("y")?
        );
        let d = ring::digest::digest(&ring::digest::SHA256, canonical.as_bytes());
        Some(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(d.as_ref()))
    }
}
