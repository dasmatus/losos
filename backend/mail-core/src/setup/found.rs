//! The ids of objects found or made while a plan is applied.

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};

use serde_json::{Map, Value};

use super::Entry;

/// Ids so far, by type, key property and key value.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Found(BTreeMap<(String, String, String), String>);

impl Found {
    #[must_use]
    pub fn id(&self, kind: &str, key: &str, name: &str) -> Option<&str> {
        self.0
            .get(&(kind.to_string(), key.to_string(), name.to_string()))
            .map(String::as_str)
    }

    fn put(&mut self, kind: &str, key: &str, name: &str, id: &str) {
        self.0.insert(
            (kind.to_string(), key.to_string(), name.to_string()),
            id.to_string(),
        );
    }

    /// `value` with every `{"$ref": [type, key, value]}` replaced by its id.
    /// # Errors
    /// When a reference names an object the server lacks.
    pub fn resolve(&self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Object(map) => {
                if let Some(r) = map.get("$ref") {
                    return self.reference(r, map.len()).map(Value::String);
                }
                let mut out = Map::new();
                for (k, v) in map {
                    out.insert(k.clone(), self.resolve(v)?);
                }
                Ok(Value::Object(out))
            }
            Value::Array(a) => Ok(Value::Array(
                a.iter()
                    .map(|v| self.resolve(v))
                    .collect::<Result<_, _>>()?,
            )),
            other => Ok(other.clone()),
        }
    }

    /// The id a reference stands for; it must be all its object holds.
    fn reference(&self, reference: &Value, members: usize) -> Result<String, String> {
        let parts: Vec<&str> = reference
            .as_array()
            .map_or_default(|a| a.iter().filter_map(Value::as_str).collect());
        let (&[kind, key, name], 1) = (parts.as_slice(), members) else {
            return Err(format!("not a reference: {reference}"));
        };
        self.id(kind, key, name)
            .map(str::to_string)
            .ok_or_else(|| format!("{kind} {name} is not made yet"))
    }

    /// Remember the ids of an entry's items, from the objects the server
    /// had and the ones the `set` made.
    pub fn remember(&mut self, entry: &Entry, existing: &[Value], set: Option<&Value>) {
        let Some(key) = entry.key().as_deref() else {
            return;
        };
        for current in existing {
            if let (Some(id), Some(name)) = (
                current.get("id").and_then(Value::as_str),
                current.get(key).and_then(Value::as_str),
            ) {
                self.put(entry.kind(), key, name, id);
            }
        }
        let Some(created) = set
            .and_then(|s| s.get("created"))
            .and_then(Value::as_object)
        else {
            return;
        };
        for (n, item) in entry.items().iter().enumerate() {
            let made = created.get(&format!("i{n}"));
            if let (Some(id), Some(name)) = (
                made.and_then(|m| m.get("id")).and_then(Value::as_str),
                item.get(key).and_then(Value::as_str),
            ) {
                self.put(entry.kind(), key, name, id);
            }
        }
    }
}
