//! Reading one JSON object's members, with the fallbacks the answers need.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use serde_json::Value;

/// A JSON value whose members are read by name.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub(crate) struct Fields<'doc>(&'doc Value);

impl<'doc> Fields<'doc> {
    pub(crate) fn text(self, key: &str) -> Option<&'doc str> {
        self.0.get(key).and_then(Value::as_str)
    }

    /// The member as text of its own, empty when it is not text.
    pub(crate) fn owned(self, key: &str) -> String {
        self.text(key).unwrap_or("").to_string()
    }

    pub(crate) fn number(self, key: &str) -> Option<u64> {
        self.0.get(key).and_then(Value::as_u64)
    }

    pub(crate) fn flag(self, key: &str) -> Option<bool> {
        self.0.get(key).and_then(Value::as_bool)
    }

    pub(crate) fn list(self, key: &str) -> Option<&'doc Vec<Value>> {
        self.0.get(key).and_then(Value::as_array)
    }

    /// The names of the member's own members.
    pub(crate) fn names(self, key: &str) -> Option<Vec<String>> {
        let object = self.0.get(key).and_then(Value::as_object)?;
        Some(object.keys().cloned().collect())
    }
}
