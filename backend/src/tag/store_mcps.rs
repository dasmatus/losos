//! MCP servers installed from the store, offered to LosOS Tag's turns.
//!
//! The sync worker (modules/quadlets.nix) writes one manifest per installed
//! MCP under the store's state directory; these are read, checked like any
//! registry entry and merged into the registry a turn sees, only while the
//! connection gate is open. Nothing here is saved back to the registry file.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::tag::EVERYONE;

use super::mcps::{load, McpEntry, Registry, EVERY_ASSISTANT, MAX_ENTRIES, MAX_LABEL_CHARS};

/// `LOSOS_STORE_STATE_DIR`, which modules/quadlets.nix gives lososd: the
/// store's state directory, where the sync worker writes one manifest per
/// installed MCP under `mcp/`.
pub const STORE_DIR_ENV: &str = "LOSOS_STORE_STATE_DIR";
/// The store's state directory on a box.
pub const DEFAULT_STORE_DIR: &str = "/var/lib/losos/store";

/// The store's state directory from the environment, else the default.
pub fn store_dir() -> PathBuf {
    std::env::var_os(STORE_DIR_ENV)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_STORE_DIR))
}

/// The registry a turn offers: [`load`], plus every MCP installed from the
/// store while the connection gate is open. Store add-ons are community
/// code; with no accountable edge they are neither offered nor called.
/// Nothing here is ever saved back to the registry file.
pub fn load_with_store() -> Registry {
    let mut registry = load();
    if crate::store::read_connection_gate().open {
        merge_store(&mut registry, store_entries_from(&store_dir(), Some(0)));
    }
    registry
}

/// Append store entries whose slug the registry does not already hold.
pub fn merge_store(registry: &mut Registry, entries: Vec<McpEntry>) {
    for entry in entries {
        if registry.entries.len() >= MAX_ENTRIES {
            break;
        }
        if registry.entries.iter().all(|kept| kept.slug != entry.slug) {
            registry.entries.push(entry);
        }
    }
}

/// The `registry` of each manifest under `<dir>/mcp/`, granted to the
/// assistant it was installed into or to every assistant. A manifest is
/// read only when `owner_uid` (root on a box) owns it and nobody else can
/// write it, the rule the worker holds the records to; anything else is
/// skipped.
pub fn store_entries_from(dir: &Path, owner_uid: Option<u32>) -> Vec<McpEntry> {
    use std::os::unix::fs::MetadataExt;
    let Ok(listing) = std::fs::read_dir(dir.join("mcp")) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = listing
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    let mut out = Vec::new();
    for path in paths.into_iter().take(MAX_ENTRIES) {
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_file()
            || meta.mode() & 0o022 != 0
            || owner_uid.is_some_and(|uid| meta.uid() != uid)
        {
            continue;
        }
        let Some(manifest) = std::fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        else {
            continue;
        };
        let Some(mut entry) = manifest
            .get("registry")
            .cloned()
            .and_then(|v| serde_json::from_value::<McpEntry>(v).ok())
        else {
            continue;
        };
        entry.owner = EVERYONE.to_string();
        entry.display = entry.display.chars().take(MAX_LABEL_CHARS).collect();
        entry.granted = match manifest.get("target").and_then(Value::as_str) {
            Some("assistant") => manifest
                .get("assistantSlug")
                .and_then(Value::as_str)
                .map(|slug| vec![slug.to_string()])
                .unwrap_or_default(),
            _ => vec![EVERY_ASSISTANT.to_string()],
        };
        if entry.checked().is_ok() {
            out.push(entry);
        }
    }
    out
}

#[cfg(test)]
#[path = "store_mcps_tests.rs"]
mod tests;
