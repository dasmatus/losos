//! What the store's sync worker writes for one installed MCP, as a registry
//! entry of the box's own.

use alloc::string::ToString;
use alloc::vec;

use serde_json::Value;

use super::super::grant::Grant;
use super::super::TagName;
use super::{McpEntry, McpLimit};

/// One manifest, as it was read.
#[derive(Debug, Clone, Copy)]
pub struct StoreManifest<'a>(pub &'a Value);

impl StoreManifest<'_> {
    /// Its `registry` entry, granted to the assistant it was installed into
    /// or to every assistant. The entry is not checked yet.
    #[must_use]
    pub fn entry(self) -> Option<McpEntry> {
        let registry = self.0.get("registry")?.clone();
        let mut entry = serde_json::from_value::<McpEntry>(registry).ok()?;
        entry.owner = TagName::Everyone.text().to_string();
        entry.display = entry
            .display
            .chars()
            .take(McpLimit::LabelChars.count())
            .collect();
        entry.granted = match self.0.get("target").and_then(Value::as_str) {
            Some("assistant") => self
                .0
                .get("assistantSlug")
                .and_then(Value::as_str)
                .map_or_default(|slug| vec![slug.to_string()]),
            _ => vec![Grant::EveryAssistant.as_str().to_string()],
        };
        Some(entry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_add_on_is_granted_where_it_was_installed() {
        let registry = json!({
            "slug": "ins-a", "display": "M".repeat(99), "owner": "someone",
            "transport": { "type": "stdio", "command": "socat", "args": [] },
        });
        let manifest = json!({
            "target": "assistant", "assistantSlug": "helper", "registry": registry,
        });
        let entry = StoreManifest(&manifest).entry().unwrap();
        assert_eq!((&*entry.owner, entry.display.len()), ("everyone", 64));
        assert!(entry.grants("helper") && !entry.grants("other"));
        let manifest = json!({ "target": "box", "registry": registry });
        let entry = StoreManifest(&manifest).entry().unwrap();
        assert!(entry.grants("helper") && entry.grants("other"));
        assert_eq!(StoreManifest(&json!({})).entry(), None);
    }
}
