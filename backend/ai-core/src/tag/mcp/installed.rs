//! The services installed from the store, as a turn may see them. An
//! install's own settings may hold secrets and are left out.

use alloc::vec::Vec;

use serde_json::{json, Value};

use super::super::PlainText;

/// The store's installed-records file.
pub struct Installed;

impl Installed {
    /// The services in `raw`, whose records lie under `installed`, under
    /// `items` or in a bare list. A broken file is an empty list, not a
    /// failed turn.
    #[must_use]
    pub fn view(raw: &str) -> Value {
        let value = serde_json::from_str::<Value>(raw).unwrap_or_default();
        let list = value
            .get("installed")
            .and_then(Value::as_array)
            .or_else(|| value.get("items").and_then(Value::as_array))
            .or_else(|| value.as_array());
        let items: Vec<Value> = list
            .into_iter()
            .flatten()
            .filter_map(Self::service)
            .take(128)
            .collect();
        json!({ "items": items, "total": items.len() })
    }

    fn service(item: &Value) -> Option<Value> {
        let kind = item.get("kind")?.as_str()?;
        if kind != "service" {
            return None;
        }
        let field = |name: &str| {
            item.get(name)
                .and_then(Value::as_str)
                .map_or(Value::Null, |text| {
                    Value::from(PlainText::new(text).bounded(255))
                })
        };
        Some(json!({
            "id": field("id"), "itemId": field("itemId"), "kind": kind,
            "name": field("name"), "source": field("source"),
            "publisher": field("publisher"), "target": field("target"),
            "assistantSlug": field("assistantSlug"),
        }))
    }
}

#[cfg(test)]
mod tests;
