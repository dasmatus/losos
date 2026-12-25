//! A person's own key, as their page sees it.

use alloc::{string::String, vec::Vec};

use serde::Serialize;

/// A person's own key. `Seal` is what the credential store calls the key
/// the locked half is sealed to.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mine<Seal> {
    pub fingerprint: String,
    pub user_ids: Vec<String>,
    pub created: i64,
    pub public_key: String,
    /// The private key, locked with the person's passphrase.
    pub locked_key: String,
    /// What the locked key is sealed to on the box: `tpm2`, `host`, or
    /// `null` when the box has no credential store.
    pub sealed: Option<Seal>,
    /// The address the box's Web Key Directory publishes it under.
    pub wkd: String,
}
