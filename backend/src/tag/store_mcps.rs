//! MCP servers installed from the store, offered to LosOS Tag's turns. The
//! sync worker (modules/store/) writes one manifest per installed MCP;
//! these are checked like any registry entry and merged into the registry a
//! turn sees, only while the connection gate is open, never saved back.

use std::path::{Path, PathBuf};

use serde_json::Value;

use losos_ai_core::tag::mcp::{McpLimit, StoreManifest};

use super::mcps::{load, Dns, McpEntry, Registry};

/// The store's state directory, where the worker writes `mcp/<id>.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreDir(PathBuf);

impl StoreDir {
    /// `LOSOS_STORE_STATE_DIR` from modules/store/, else the default.
    #[must_use]
    pub fn on_box() -> Self {
        Self(
            std::env::var_os("LOSOS_STORE_STATE_DIR")
                .filter(|v| !v.is_empty())
                .map_or_else(|| PathBuf::from("/var/lib/losos/store"), PathBuf::from),
        )
    }

    #[must_use]
    pub fn at(path: &Path) -> Self {
        Self(path.to_path_buf())
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// The manifests under `mcp/` that `owner_uid` (root on a box) owns and
    /// nobody else can write, the rule the worker holds records to.
    fn manifest_paths(&self, owner_uid: Option<u32>) -> Vec<PathBuf> {
        use std::os::unix::fs::MetadataExt;
        let Ok(listing) = std::fs::read_dir(self.0.join("mcp")) else {
            return Vec::new();
        };
        let mut paths: Vec<PathBuf> = listing
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .filter(|p| {
                std::fs::symlink_metadata(p).is_ok_and(|meta| {
                    meta.is_file()
                        && meta.mode() & 0o022 == 0
                        && owner_uid.is_none_or(|uid| meta.uid() == uid)
                })
            })
            .collect();
        paths.sort();
        paths.truncate(McpLimit::Entries.count());
        paths
    }

    /// Each trusted manifest's `registry`, granted to the assistant it was
    /// installed into or to every assistant; a bad manifest is skipped.
    #[must_use]
    pub fn entries(&self, owner_uid: Option<u32>) -> Vec<McpEntry> {
        self.manifest_paths(owner_uid)
            .iter()
            .filter_map(|path| std::fs::read_to_string(path).ok())
            .filter_map(|raw| serde_json::from_str::<Value>(&raw).ok())
            .filter_map(|manifest| StoreManifest::new(&manifest).entry())
            .filter(|entry| entry.checked(&Dns::lookup).is_ok())
            .collect()
    }

    /// The registry a turn offers: [`load`], plus every store MCP while the
    /// connection gate is open. With no accountable edge, community code is
    /// neither offered nor called.
    #[must_use]
    pub fn registry() -> Registry {
        let mut registry = load();
        if crate::store::GateFile::read_gate().open() {
            registry.merge_store(Self::on_box().entries(Some(0)));
        }
        registry
    }
}

#[cfg(test)]
#[path = "store_mcps_tests.rs"]
mod tests;
