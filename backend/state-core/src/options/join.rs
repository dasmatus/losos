//! The options document with the box's own assignments joined in.

use super::{Alias, OptionsDoc};
use crate::overrides::{Overrides, Retired};
use alloc::string::ToString;
use alloc::vec::Vec;
use serde_json::{json, Value};

impl OptionsDoc {
    /// `GET /api/options`. Each option gains `set`: the raw Nix literal
    /// `overrides` assigns it, or `null` at its default. Lines the document
    /// has no option for come back under `stray`, so the pane can say they
    /// exist rather than drop them on the next Apply.
    #[must_use]
    pub fn join(&self, overrides: &str) -> Value {
        let set = Overrides::new(overrides).assignments();
        let options: Vec<Value> = self
            .options
            .iter()
            .map(|option| {
                let mut row = serde_json::to_value(option).unwrap_or_else(|_| json!({}));
                let raw = set
                    .iter()
                    .find(|(key, _)| Alias::canonical(key) == option.name)
                    .map_or(Value::Null, |(_, raw)| Value::String(raw.clone()));
                if let Some(fields) = row.as_object_mut() {
                    fields.insert("set".to_string(), raw);
                }
                row
            })
            .collect();
        let stray: Vec<Value> = set
            .iter()
            .filter(|(key, _)| self.find(Alias::canonical(key)).is_none() && !Retired::holds(key))
            .map(|(key, raw)| json!({ "key": key, "value": raw }))
            .collect();
        json!({
            "available": true,
            "version": self.version,
            "options": options,
            "stray": stray,
            "excluded": self.excluded,
        })
    }
}
