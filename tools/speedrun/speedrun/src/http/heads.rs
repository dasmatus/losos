//! Workspace heads, as a store keeps them and as the wire lists them.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;

use speedrun_core::hash::ObjectId;

use crate::error::Result;
use crate::repo::valid_workspace_name;

/// Workspace name to the snapshot it points at.
#[derive(Default)]
pub(super) struct Heads(pub(super) BTreeMap<String, ObjectId>);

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
                valid_workspace_name(name)?;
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
mod tests {
    use super::Heads;

    #[test]
    fn a_server_may_not_name_a_workspace_outside_the_clone() {
        let id = "0".repeat(64);
        assert!(Heads::parse(&format!("main {id}\nfeature-1 {id}\n")).is_ok());
        for name in ["../../.ssh", "a/b", "..", "."] {
            assert!(Heads::parse(&format!("{name} {id}\n")).is_err(), "{name}");
        }
    }
}
