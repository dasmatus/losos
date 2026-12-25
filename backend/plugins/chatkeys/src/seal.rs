//! One seal: a person's secret storage key, encrypted in their browser
//! with a key only their passkey can make (WebAuthn PRF, HKDF, AES-GCM).
//! The box checks the shape of the fields and never sees the key itself.

use alloc::string::String;
use core::fmt;
use serde::{Deserialize, Serialize};

/// A seal as the browser made it, every byte field in base64url.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(credential_id))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Seal {
    /// The format; only 1 so far.
    version: u32,
    /// The host the passkey belongs to: a passkey works on one host only.
    rp_id: String,
    /// The passkey's credential ID.
    credential_id: String,
    /// The PRF input and HKDF salt, 32 bytes.
    salt: String,
    /// AES-GCM's nonce, 12 bytes.
    iv: String,
    /// The sealed key and its tag.
    ciphertext: String,
}

/// A field that is not what a browser of ours sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    Version,
    RpId,
    CredentialId,
    Salt,
    Iv,
    Ciphertext,
    TooMany,
    NotJson,
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Invalid::Version => "version must be 1",
            Invalid::RpId => "rpId is not a host name",
            Invalid::CredentialId => "credentialId is not a passkey's ID in base64url",
            Invalid::Salt => "salt is not 32 bytes in base64url",
            Invalid::Iv => "iv is not 12 bytes in base64url",
            Invalid::Ciphertext => "ciphertext is not 32 to 512 bytes in base64url",
            Invalid::TooMany => "a person keeps at most 16 seals, one per passkey",
            Invalid::NotJson => "the body is not a seal",
        })
    }
}

impl core::error::Error for Invalid {}

/// How long each base64url field may be, in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    /// WebAuthn allows IDs up to 1023 bytes.
    CredentialId,
    Salt,
    Iv,
    /// 32 key bytes and a 16-byte tag, with room for a longer key later.
    Ciphertext,
}

impl Span {
    /// The shortest and longest the field may be.
    #[must_use]
    pub fn chars(self) -> (usize, usize) {
        match self {
            Span::CredentialId => (16, 1364),
            Span::Salt => (43, 43),
            Span::Iv => (16, 16),
            Span::Ciphertext => (64, 683),
        }
    }

    /// Whether `text` is base64url without padding, of this field's length.
    #[must_use]
    pub fn holds(self, text: &str) -> bool {
        let (least, most) = self.chars();
        (least..=most).contains(&text.len())
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    }
}

impl Seal {
    /// The seal, if every field has the shape a browser of ours sends.
    ///
    /// # Errors
    /// The first field that does not.
    pub fn check(self) -> Result<Seal, Invalid> {
        let checks = [
            (self.version == 1, Invalid::Version),
            (Seal::is_host(&self.rp_id), Invalid::RpId),
            (
                Span::CredentialId.holds(&self.credential_id),
                Invalid::CredentialId,
            ),
            (Span::Salt.holds(&self.salt), Invalid::Salt),
            (Span::Iv.holds(&self.iv), Invalid::Iv),
            (
                Span::Ciphertext.holds(&self.ciphertext),
                Invalid::Ciphertext,
            ),
        ];
        match checks.into_iter().find(|(ok, _)| !ok) {
            Some((_, why)) => Err(why),
            None => Ok(self),
        }
    }

    /// A host name as a page's `location.hostname` gives it: lower case
    /// labels of letters, digits and `-`, or an IPv4 address.
    fn is_host(name: &str) -> bool {
        (1..=253).contains(&name.len())
            && name.split('.').all(|label| {
                (1..=63).contains(&label.len())
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            })
    }
}
