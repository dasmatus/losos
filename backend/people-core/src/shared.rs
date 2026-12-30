//! The people, the roles and the sign-in rules an edge gateway keeps the same
//! on every box joined to it, as it sends them. Its admins change them with
//! `losos-gateway-core`; a box takes them over with [`crate::shared_take`].

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::hex::Hex;
use crate::saved_roles::SavedRoles;

/// One person, the same on every box.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set, build)]
#[serde(rename_all = "camelCase")]
pub struct SharedPerson {
    /// What a box calls them when it makes the account. Afterwards they
    /// change it themselves, on each box.
    display_name: String,
    /// Their access, with a custom role's sections written out.
    groups: Vec<String>,
    /// The argon2id hash of their password.
    password: String,
    /// When that password was set (Unix time), on the gateway or on a box.
    /// The newest one counts everywhere.
    password_at: u64,
    /// Kept out of every box.
    #[serde(default)]
    suspended: bool,
    /// When the gateway last took their second factors away; 0 for never.
    #[serde(default)]
    factors_reset: u64,
}

/// The rules of LosOS Login the gateway decided. `None` for one it did not:
/// each box keeps its own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit)]
#[serde(rename_all = "camelCase")]
pub struct SharedRules {
    #[serde(default)]
    two_factor: Option<bool>,
    #[serde(default)]
    password_days: Option<u32>,
    /// The script of the password rules (`losos-password-rules-core`).
    #[serde(default)]
    passwords: Option<String>,
}

/// Everything a box takes over at once.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit)]
#[serde(rename_all = "camelCase")]
pub struct SharedPeople {
    #[serde(default)]
    people: BTreeMap<String, SharedPerson>,
    /// Custom roles, under `roles`.
    #[serde(flatten)]
    roles: SavedRoles,
    #[serde(default)]
    rules: SharedRules,
}

impl SharedPeople {
    /// The SHA-256 of the whole set in hex. A box that answers with it has
    /// taken over exactly this.
    #[must_use]
    pub fn digest(&self) -> String {
        Hex::sha256(&serde_json::to_string(self).unwrap_or_default())
    }
}
