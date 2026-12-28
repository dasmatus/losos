//! What an issuer says about one person, and whether it may say it.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::{Refusal, Word};

/// What an issuer says about one person. Unknown fields are refused, so a
/// signer cannot slip a password past the wire format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(issuer, subject, display_name, email, groups, sequence, preferences),
    set(subject, groups, sequence),
    build
)]
#[serde(deny_unknown_fields)]
pub struct Claims {
    issuer: String,
    subject: String,
    display_name: String,
    email: String,
    groups: Vec<String>,
    sequence: u64,
    expires_at: u64,
    preferences: BTreeMap<String, String>,
}

impl Claims {
    /// Check the identity facts without a signature or a people file, and
    /// give the local name this person takes on the receiving box.
    ///
    /// # Errors
    /// With the [`Refusal`] that names the fact that fails.
    pub fn local_name(&self, now: u64) -> Result<String, Refusal> {
        if now > self.expires_at {
            return Err(Refusal::Expired);
        }
        if self.preferences.keys().any(|key| Self::names_a_secret(key)) {
            return Err(Refusal::Format);
        }
        if self.makes_admin() {
            return Err(Refusal::Group);
        }
        let local = self
            .subject
            .strip_prefix('@')
            .and_then(|rest| rest.split_once(':'))
            .filter(|(local, server)| !local.is_empty() && *server == self.issuer)
            .map(|(local, _)| local)
            .ok_or(Refusal::Issuer)?;
        if local == Word::Owner.as_str() {
            return Err(Refusal::Owner);
        }
        if local == Word::AppsAccount.as_str() {
            return Err(Refusal::Reserved);
        }
        if !Self::is_account_name(local) {
            return Err(Refusal::Format);
        }
        Ok(local.to_string())
    }

    /// Whether the groups include the administrators.
    pub(super) fn makes_admin(&self) -> bool {
        self.groups
            .iter()
            .any(|group| group == Word::Admins.as_str())
    }

    fn names_a_secret(key: &str) -> bool {
        let lower = key.to_ascii_lowercase();
        ["password", "hash", "token", "secret"]
            .iter()
            .any(|word| lower.contains(word))
    }

    fn is_account_name(name: &str) -> bool {
        name.chars().count() <= 32
            && name.chars().all(|letter| {
                letter.is_ascii_lowercase()
                    || letter.is_ascii_digit()
                    || matches!(letter, '.' | '-' | '_')
            })
    }
}
