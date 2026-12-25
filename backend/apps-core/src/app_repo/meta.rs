//! The file that holds an app's name beside its source.

use super::Version;
use alloc::{format, string::String};
use serde::Deserialize;
use serde_json::{json, Map, Value};

/// What the app's metadata file holds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Meta {
    pub name: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub prompt: Option<String>,
}

impl Meta {
    /// The file as the box writes it, without what the app does not have.
    pub(super) fn text_of(app: &Version) -> String {
        let mut fields = Map::new();
        fields.insert("name".into(), json!(app.name));
        for (key, value) in [("summary", app.summary), ("prompt", app.prompt)] {
            if let Some(value) = value {
                fields.insert(key.into(), json!(value));
            }
        }
        format!("{:#}\n", Value::Object(fields))
    }
}
