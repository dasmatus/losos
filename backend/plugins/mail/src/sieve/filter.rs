//! A filter as the page sends it.

use super::yes;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a condition looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Field {
    /// The sender's address or name.
    From,
    /// A recipient, in To or Cc.
    To,
    Subject,
}

/// `field` contains `value`, letter case aside.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub field: Field,
    pub value: String,
}

/// Whether every condition must hold, or one is enough.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Match {
    #[default]
    All,
    Any,
}

/// One filter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Filter {
    pub name: String,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default, rename = "match")]
    pub match_: Match,
    pub conditions: Vec<Condition>,
    /// The folder the message goes to, by id; `None` leaves it in the
    /// inbox. The bin is a folder like any other, which is how a filter
    /// deletes.
    #[serde(default)]
    pub move_to: Option<String>,
    #[serde(default)]
    pub mark_read: bool,
    #[serde(default)]
    pub flag: bool,
}

impl Filter {
    /// Reads a list of them. A key of a filter that is null counts as left
    /// out, since GraphQL sends the keys with no value that way.
    ///
    /// # Errors
    /// What is wrong with the list.
    pub fn read_all(mut list: Value) -> serde_json::Result<Vec<Filter>> {
        for filter in list.as_array_mut().into_iter().flatten() {
            if let Some(keys) = filter.as_object_mut() {
                keys.retain(|_, value| !value.is_null());
            }
        }
        serde_json::from_value(list)
    }
}
