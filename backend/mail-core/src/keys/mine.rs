//! A person's own key, as their page sees it.

use alloc::{string::String, vec::Vec};

use serde::Serialize;

/// A person's own key. `Seal` is what the credential store calls the key
/// the locked half is sealed to.
#[derive(Debug, Clone, Serialize, losos_fields::Fields)]
#[fields(get(fingerprint, locked_key, sealed), build)]
#[serde(rename_all = "camelCase")]
pub struct Mine<Seal> {
    fingerprint: String,
    user_ids: Vec<String>,
    created: i64,
    public_key: String,
    /// The private key, locked with the person's passphrase.
    locked_key: String,
    /// What the locked key is sealed to on the box: `tpm2`, `host`, or
    /// `null` when the box has no credential store.
    sealed: Option<Seal>,
    /// The address the box's Web Key Directory publishes it under.
    wkd: String,
}
