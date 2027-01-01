//! Which change to `overrides.nix` is the gateway's to make.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::{Alias, OptionDoc, OptionsDoc};
use crate::overrides::Overrides;

/// Who sets an option once the box has joined a gateway
/// (`nix/options-managed.nix`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Keeper {
    /// The gateway sets it. A document that does not say keeps the option
    /// with the box.
    #[serde(default, deserialize_with = "Keeper::said")]
    managed: bool,
    /// Managed, but with a value of its own on each box.
    #[serde(
        default,
        deserialize_with = "Keeper::said",
        skip_serializing_if = "core::ops::Not::not"
    )]
    per_box: bool,
    /// Why the gateway may not set it: `updates`, `secrets`, `link`,
    /// `access`, `outside`, `folders` or `fixed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    owner_only: Option<String>,
}

impl Keeper {
    /// GraphQL answers a field the document leaves out with `null`, and the
    /// page hands its answer to the settings help as it came.
    fn said<'de, D: Deserializer<'de>>(answer: D) -> Result<bool, D::Error> {
        Option::<bool>::deserialize(answer).map(Option::unwrap_or_default)
    }
}

impl OptionDoc {
    /// Whether the gateway the box joined sets it.
    #[must_use]
    pub fn managed(&self) -> bool {
        self.keeper.managed
    }

    /// Whether `one` and `other` give the option the same value, where
    /// `None` is the default.
    fn same(&self, one: Option<&str>, other: Option<&str>) -> bool {
        let default = match &self.default {
            Value::Bool(_) | Value::Number(_) | Value::String(_) => self.default.to_string(),
            _ => String::new(),
        };
        let value = |raw: Option<&str>| raw.map_or(default.clone(), |raw| raw.trim().to_string());
        one == other || value(one) == value(other)
    }
}

impl OptionsDoc {
    /// The managed options whose value differs between two bodies of
    /// `overrides.nix`, by their names of today.
    #[must_use]
    pub fn managed_changes(&self, before: &str, after: &str) -> Vec<String> {
        let (before, after) = (Overrides::new(before), Overrides::new(after));
        let (before, after) = (before.assignments(), after.assignments());
        let value = |set: &[(String, String)], name: &str| {
            let line = set.iter().find(|(key, _)| Alias::canonical(key) == name);
            line.map(|(_, raw)| raw.clone())
        };
        let differs = |option: &&OptionDoc| {
            let was = value(&before, &option.name);
            let now = value(&after, &option.name);
            option.managed() && !option.same(was.as_deref(), now.as_deref())
        };
        let changed = self.options.iter().filter(differs);
        changed.map(|option| option.name.clone()).collect()
    }
}
