//! The registry of MCP servers, and who may change it.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::TagName;
use super::{Lookup, McpEntry, McpLimit};

/// The registered servers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit, new)]
pub struct Registry {
    #[serde(default)]
    entries: Vec<McpEntry>,
}

impl Registry {
    /// What the registry file holds, its well formed entries alone. No name
    /// is resolved: a server that does not resolve right now keeps its place
    /// and its owner, and is only refused when it is called.
    /// # Errors
    /// When `raw` is no registry. Writing over it would lose what it holds.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let value: Value = serde_json::from_str(raw)
            .map_err(|e| format!("the MCP registry is damaged and was left as it is: {e}"))?;
        let list = value
            .get("entries")
            .unwrap_or(&value)
            .as_array()
            .ok_or("the MCP registry is damaged and was left as it is: it has no entries")?;
        let entries = list
            .iter()
            .filter_map(|entry| serde_json::from_value::<McpEntry>(entry.clone()).ok())
            .filter(|entry| entry.well_formed().is_ok())
            .take(McpLimit::Entries.count())
            .collect();
        Ok(Self { entries })
    }

    /// The registry file's text.
    /// # Errors
    /// The reason, when an entry may not be kept.
    pub fn text(&self) -> Result<String, String> {
        for entry in &self.entries {
            entry.well_formed()?;
        }
        if self.entries.len() > McpLimit::Entries.count() {
            return Err(Self::full());
        }
        serde_json::to_string(self).map_err(|e| format!("the registry: {e}"))
    }

    fn full() -> String {
        format!("a box registers at most {} MCPs", McpLimit::Entries.count())
    }

    /// Entries a person may see: their own and the box's own.
    #[must_use]
    pub fn list(&self, who: &str, admin: bool) -> Vec<&McpEntry> {
        self.entries
            .iter()
            .filter(|e| admin || *e.owner() == who || *e.owner() == TagName::Everyone.text())
            .collect()
    }

    /// One enabled entry by slug.
    #[must_use]
    pub fn find(&self, slug: &str) -> Option<&McpEntry> {
        self.entries
            .iter()
            .find(|e| *e.slug() == slug && e.enabled())
    }

    /// Install or replace one entry. The caller's own entry is theirs;
    /// the box's own only an administrator's.
    /// # Errors
    /// The reason, when the entry is refused or not the caller's.
    pub fn install(
        &mut self,
        who: &str,
        admin: bool,
        entry: McpEntry,
        lookup: Lookup<'_>,
    ) -> Result<McpEntry, String> {
        entry.checked(lookup)?;
        let at = self.entries.iter().position(|e| *e.slug() == *entry.slug());
        if let Some(kept) = at.map(|index| &self.entries[index]) {
            if !kept.editable_by(who, admin) {
                return Err(format!("not {who}'s MCP: {}", entry.slug()));
            }
            if !admin && *entry.owner() != *kept.owner() {
                return Err("an MCP keeps its maker".into());
            }
        } else if self.entries.len() >= McpLimit::Entries.count() {
            return Err(Self::full());
        }
        let owner = if admin {
            entry.owner().clone()
        } else {
            who.to_string()
        };
        let stored = entry.with_owner(owner);
        stored.checked(lookup)?;
        match at {
            Some(index) => self.entries[index] = stored.clone(),
            None => self.entries.push(stored.clone()),
        }
        Ok(stored)
    }

    /// Remove one entry, with the same ownership rule.
    /// # Errors
    /// The reason, when the entry is missing or not the caller's.
    pub fn remove(&mut self, who: &str, admin: bool, slug: &str) -> Result<(), String> {
        let Some(kept) = self.entries.iter().find(|e| *e.slug() == slug) else {
            return Err(format!("no such MCP: {slug}"));
        };
        if !kept.editable_by(who, admin) {
            return Err(format!("not {who}'s MCP: {slug}"));
        }
        self.entries.retain(|e| *e.slug() != slug);
        Ok(())
    }

    /// Append store entries whose slug the registry does not already hold.
    pub fn merge_store(&mut self, entries: Vec<McpEntry>) {
        for entry in entries {
            if self.entries.len() >= McpLimit::Entries.count() {
                break;
            }
            if self
                .entries
                .iter()
                .all(|kept| *kept.slug() != *entry.slug())
            {
                self.entries.push(entry);
            }
        }
    }
}

#[cfg(test)]
mod tests;
