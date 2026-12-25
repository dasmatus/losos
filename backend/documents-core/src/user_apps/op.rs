//! One write to an app's data, as the frame sends it.

use alloc::{string::String, vec::Vec};
use serde_json::{Map, Value};

use super::Draft;

/// One write to an app's data.
#[derive(Debug, Clone, PartialEq)]
pub enum DataOp {
    /// Add an object to a collection; the box gives it its `id`.
    Add {
        collection: String,
        value: Map<String, Value>,
    },
    /// Change some fields of one object.
    Update {
        collection: String,
        id: String,
        value: Map<String, Value>,
    },
    /// Delete one object.
    Remove { collection: String, id: String },
    /// Put a whole list in a collection's place, keeping the ids it has and
    /// giving the rest new ones.
    Replace {
        collection: String,
        items: Vec<Map<String, Value>>,
    },
    /// Keep one value.
    Set { key: String, value: Value },
}

impl DataOp {
    /// Read one data operation: `{"op": "add" | "update" | "remove" |
    /// "replace" | "set", ...}`.
    #[must_use]
    pub fn parse(doc: &Value) -> Option<DataOp> {
        let collection = || Draft::text(doc, "collection");
        Some(match doc.get("op")?.as_str()? {
            "add" => DataOp::Add {
                collection: collection()?,
                value: DataOp::object(doc.get("value")?)?,
            },
            "update" => DataOp::Update {
                collection: collection()?,
                id: Draft::text(doc, "id")?,
                value: DataOp::object(doc.get("value")?)?,
            },
            "remove" => DataOp::Remove {
                collection: collection()?,
                id: Draft::text(doc, "id")?,
            },
            "replace" => DataOp::Replace {
                collection: collection()?,
                items: doc
                    .get("items")?
                    .as_array()?
                    .iter()
                    .map(DataOp::object)
                    .collect::<Option<Vec<_>>>()?,
            },
            "set" => DataOp::Set {
                key: Draft::text(doc, "key")?,
                value: doc.get("value")?.clone(),
            },
            _ => return None,
        })
    }

    fn object(value: &Value) -> Option<Map<String, Value>> {
        value.as_object().cloned()
    }
}
