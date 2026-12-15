//! Workspace heads, as a store keeps them and as the wire lists them.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;

use speedrun_core::hash::ObjectId;

use crate::error::Result;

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

    /// Parse "<workspace> <id>" lines.
    pub(super) fn parse(text: &str) -> Heads {
        let pairs = text.lines().filter_map(|l| l.split_once(' '));
        let heads = pairs.filter_map(|(w, h)| Some((w.to_string(), ObjectId::from_hex(h).ok()?)));
        Heads(heads.collect())
    }

    pub(super) fn write<W: Write>(&self, out: &mut W) -> Result<()> {
        for (ws, id) in &self.0 {
            writeln!(out, "{ws} {}", id.to_hex())?;
        }
        Ok(())
    }
}
