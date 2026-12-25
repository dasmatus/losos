//! A new app, or a new version of one, before the box takes it.

use alloc::{
    format,
    string::{String, ToString},
};
use serde_json::Value;

use super::{Invalid, Limit};

/// A new app, or a new version of one.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, set(id), build)]
pub struct Draft {
    id: Option<String>,
    name: String,
    summary: Option<String>,
    prompt: Option<String>,
    source: String,
}

impl Draft {
    /// Read `{"id"?, "name", "summary"?, "prompt"?, "source"}`.
    #[must_use]
    pub fn parse(doc: &Value) -> Option<Draft> {
        Some(Draft {
            id: Draft::text(doc, "id"),
            name: doc.get("name")?.as_str()?.trim().to_string(),
            summary: Draft::text(doc, "summary"),
            prompt: Draft::text(doc, "prompt"),
            source: doc.get("source")?.as_str()?.to_string(),
        })
    }

    /// The text at `key`, trimmed; `None` when it is empty.
    pub(super) fn text(doc: &Value, key: &str) -> Option<String> {
        doc.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
    }

    /// What a save or a pushed version must pass before its source is
    /// compiled: a name and a size.
    /// # Errors
    /// With the sentence the owner reads.
    pub fn check(name: &str, source: &str) -> Result<(), Invalid> {
        if name.is_empty() {
            return Err(Invalid::new("give the app a name"));
        }
        let most = Limit::NameChars.size();
        if name.chars().count() > most {
            return Err(Invalid::new(format!(
                "the name is longer than {most} characters"
            )));
        }
        if name.chars().any(char::is_control) {
            return Err(Invalid::new("the name has a control character in it"));
        }
        Draft::check_size(source)
    }

    /// Whether a source is small enough to compile.
    /// # Errors
    /// With the sentence the owner reads.
    pub fn check_size(source: &str) -> Result<(), Invalid> {
        let most = Limit::SourceBytes.size();
        if source.len() > most {
            return Err(Invalid::new(format!(
                "the app is larger than {} KiB",
                most / 1024
            )));
        }
        Ok(())
    }
}
