//! Workspace heads, as a store keeps them and as the wire lists them.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;

use speedrun_core::hash::ObjectId;

use crate::error::Result;
use crate::prelude::WorkspaceName;

/// Workspace name to the snapshot it points at.
#[derive(Default, losos_fields::Fields)]
#[fields(names(value), get, edit, take)]
pub(super) struct Heads(BTreeMap<String, ObjectId>);

impl Heads {
    pub(super) fn of_store(common: &Path) -> Heads {
        let Ok(entries) = fs::read_dir(common.join("refs/workspaces")) else {
            return Heads::default();
        };
        let read = |path: &Path| ObjectId::from_hex(&fs::read_to_string(path).ok()?).ok();
        let heads = entries.flatten().filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            Some(name)
                .filter(|n| Path::new(n).extension().is_none_or(|x| x != "tmp"))
                .zip(read(&e.path()))
        });
        Heads(heads.collect())
    }

    /// Parse "<workspace> <id>" lines, refusing a name that would lead
    /// a clone's refs or worktrees out of their folders (`../x`, `a/b`).
    pub(super) fn parse(text: &str) -> Result<Heads> {
        let mut heads = BTreeMap::new();
        for (name, hex) in text.lines().filter_map(|l| l.split_once(' ')) {
            if name != "main" {
                name.valid_workspace_name()?;
            }
            if let Ok(id) = ObjectId::from_hex(hex) {
                heads.insert(name.to_string(), id);
            }
        }
        Ok(Heads(heads))
    }

    /// Whether one of these heads is `id`.
    pub(super) fn holds(&self, id: &ObjectId) -> bool {
        self.0.values().any(|head| head == id)
    }

    pub(super) fn write<W: Write>(&self, out: &mut W) -> Result<()> {
        for (ws, id) in &self.0 {
            writeln!(out, "{ws} {}", id.to_hex())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
