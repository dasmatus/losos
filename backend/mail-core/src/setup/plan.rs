//! The plan `modules/mail.nix` writes, and which plans make sense.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use serde::Deserialize;
use serde_json::{json, Value};

/// One entry of a plan, for one object type. A value `{"$ref":
/// ["x:Domain", "name", "box.home.arpa"]}` stands for the id of that
/// object, found or made by an earlier entry.
#[derive(Debug, Clone, Deserialize, PartialEq, losos_fields::Fields)]
#[fields(get, edit(items))]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The object type, `x:NetworkListener` and so on.
    #[serde(rename = "type")]
    kind: String,
    /// The one object of the type; `value` holds what to set.
    #[serde(default)]
    singleton: bool,
    /// The singleton's properties.
    #[serde(default)]
    value: Option<Value>,
    /// The property that names an item.
    #[serde(default)]
    key: Option<String>,
    /// Objects found by their `key`, made when missing and changed where
    /// they differ.
    #[serde(default)]
    items: Vec<Value>,
    /// Destroy every object of the type the items do not name.
    #[serde(default)]
    only: bool,
    /// Properties every existing object gets.
    #[serde(default)]
    all: Option<Value>,
}

impl Entry {
    /// The id Stalwart gives a singleton.
    pub(crate) fn singleton_id() -> &'static str {
        "singleton"
    }

    /// The `get` call that reads every object of the entry's type.
    #[must_use]
    pub fn get_call(&self) -> Value {
        let ids = if self.singleton {
            json!([Entry::singleton_id()])
        } else {
            Value::Null
        };
        json!([format!("{}/get", self.kind), { "ids": ids }, "g"])
    }

    /// Whether it has exactly one shape, with what that shape needs.
    fn check(&self) -> Result<(), String> {
        let shapes = [self.singleton, !self.items.is_empty(), self.all.is_some()];
        if shapes.iter().filter(|s| **s).count() != 1 {
            return Err(format!(
                "{}: an entry is a singleton, a list of items or `all`",
                self.kind
            ));
        }
        if self.singleton && self.value.is_none() {
            return Err(format!("{}: a singleton needs a value", self.kind));
        }
        if !self.items.is_empty() {
            let key = self
                .key
                .as_deref()
                .ok_or_else(|| format!("{}: items need a key", self.kind))?;
            if self.items.iter().any(|i| i.get(key).is_none()) {
                return Err(format!("{}: every item needs its {key}", self.kind));
            }
        }
        Ok(())
    }

    /// The id of one of the server's objects.
    pub(crate) fn id_of(object: &Value) -> Result<String, String> {
        object
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| "an object without an id".to_string())
    }
}

/// A plan as `modules/mail.nix` writes it.
#[derive(Debug, Clone, Deserialize, PartialEq, losos_fields::Fields)]
#[fields(get, edit)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    entries: Vec<Entry>,
}

impl Plan {
    /// # Errors
    /// When the text does not parse, or an entry has no one shape.
    pub fn parse(text: &str) -> Result<Plan, String> {
        let plan: Plan = serde_json::from_str(text).map_err(|e| format!("the plan: {e}"))?;
        for entry in &plan.entries {
            entry.check()?;
        }
        Ok(plan)
    }
}
