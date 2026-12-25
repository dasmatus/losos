//! What is known of a public key once it was read.

use alloc::{string::String, vec::Vec};

use crate::Address;

/// A key's name, who it says it is for, and when it was made.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, build)]
pub struct KeyFacts {
    fingerprint: String,
    user_ids: Vec<String>,
    /// Unix seconds.
    created: i64,
}

impl KeyFacts {
    /// The addresses its user IDs name, lower case.
    #[must_use]
    pub fn emails(&self) -> Vec<String> {
        self.user_ids
            .iter()
            .filter_map(|u| Self::uid_email(u))
            .collect()
    }

    #[must_use]
    pub fn names(&self, email: &str) -> bool {
        self.emails().contains(&email.to_ascii_lowercase())
    }

    /// The address in a user ID: `Name <a@b>`, or the whole ID when it is
    /// an address.
    #[must_use]
    pub fn uid_email(uid: &str) -> Option<String> {
        let inner = match (uid.rfind('<'), uid.rfind('>')) {
            (Some(a), Some(b)) if a < b => &uid[a + 1..b],
            _ => uid.trim(),
        };
        Address::valid(inner).then(|| inner.to_ascii_lowercase())
    }
}
