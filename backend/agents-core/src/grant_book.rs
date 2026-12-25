//! Everyone's grants, by sign-in name, as `agent-grants.json` holds them.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString as _};

use serde::{Deserialize, Serialize};

use super::grants::Grants;

/// The people who granted their AI tools something, and what.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GrantBook(BTreeMap<String, Grants>);

impl GrantBook {
    /// The book in `bytes`; empty when they are not one.
    #[must_use]
    pub fn read(bytes: &[u8]) -> GrantBook {
        serde_json::from_slice(bytes).unwrap_or_default()
    }

    /// `person`'s grants; none when they set none.
    #[must_use]
    pub fn of(&self, person: &str) -> Grants {
        self.0.get(person).copied().unwrap_or_default()
    }

    /// Set `person`'s grants; granting nothing takes their line out.
    pub fn set(&mut self, person: &str, grants: Grants) {
        if grants == Grants::default() {
            self.0.remove(person);
        } else {
            self.0.insert(person.to_string(), grants);
        }
    }
}
