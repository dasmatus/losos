//! The owner's repositories, as LosOS Repos lists them.

use alloc::vec::Vec;

use serde_json::{json, Value};

use super::PinLimit;

/// The rows of a LosOS Repos repository list.
#[derive(Debug, Clone, Copy)]
pub struct RepoRows;

impl RepoRows {
    /// Every row of `doc`, sorted by name; with `query`, those whose name or
    /// description holds the text, whatever its case.
    #[must_use]
    pub fn read(doc: &Value, query: Option<&str>) -> Vec<Value> {
        let mut rows: Vec<Value> = doc
            .as_array()
            .map_or_default(Vec::as_slice)
            .iter()
            .filter_map(Self::row)
            .take(PinLimit::Repos.size())
            .collect();
        rows.sort_by_key(|row| row["name"].as_str().unwrap_or("").to_lowercase());
        if let Some(text) = query.map(str::to_lowercase) {
            rows.retain(|row| Self::holds(row, &text));
        }
        rows
    }

    fn row(repo: &Value) -> Option<Value> {
        let name = repo.get("name")?.as_str()?;
        let owner = repo.get("owner")?.get("login")?.as_str()?;
        if !losos_names::repo_part(owner) || !losos_names::repo_part(name) {
            return None;
        }
        Some(json!({
            "owner": owner,
            "name": name,
            "private": repo.get("private").and_then(Value::as_bool).unwrap_or(false),
            "description": repo.get("description").and_then(Value::as_str).unwrap_or(""),
        }))
    }

    fn holds(row: &Value, text: &str) -> bool {
        ["name", "description"].iter().any(|key| {
            row[key]
                .as_str()
                .is_some_and(|value| value.to_lowercase().contains(text))
        })
    }
}
