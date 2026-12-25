//! What the store's sync worker writes for one installed MCP, as a registry
//! entry of the box's own.

use alloc::string::ToString;
use alloc::vec;

use serde_json::Value;

use super::super::grant::Grant;
use super::super::TagName;
use super::{McpEntry, McpLimit};

/// One manifest, as it was read.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct StoreManifest<'a>(&'a Value);

impl StoreManifest<'_> {
    /// Its `registry` entry, granted to the assistant it was installed into
    /// or to every assistant. The entry is not checked yet.
    #[must_use]
    pub fn entry(self) -> Option<McpEntry> {
        let registry = self.0.get("registry")?.clone();
        let mut entry = serde_json::from_value::<McpEntry>(registry).ok()?;
        entry.set_owner(TagName::Everyone.text().to_string());
        entry.set_display(
            entry
                .display()
                .chars()
                .take(McpLimit::LabelChars.count())
                .collect(),
        );
        entry.set_granted(match self.0.get("target").and_then(Value::as_str) {
            Some("assistant") => self
                .0
                .get("assistantSlug")
                .and_then(Value::as_str)
                .map_or_default(|slug| vec![slug.to_string()]),
            _ => vec![Grant::EveryAssistant.as_str().to_string()],
        });
        Some(entry)
    }
}

#[cfg(test)]
mod tests;
