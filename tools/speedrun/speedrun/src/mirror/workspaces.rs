//! Branches as workspaces, so `speedrun clone` of the store has one
//! per branch, and workspaces a speedrun client moved as branches.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;
use speedrun_core::store::Store;

use crate::error::Result;
use crate::repo::{write_ref, FsStore};

use super::atomic::WriteAtomically;
use super::head::Head;
use super::refs::StoreRefs;

/// The store's workspaces and `git-map` (branch, tab, workspace).
pub(super) struct Workspaces<'a> {
    common: &'a Path,
}

impl<'a> Workspaces<'a> {
    pub(super) fn new(common: &'a Path) -> Workspaces<'a> {
        Workspaces { common }
    }

    fn branch_map(&self) -> BTreeMap<String, String> {
        let text = fs::read_to_string(self.common.join("git-map")).unwrap_or_default();
        text.lines()
            .filter_map(|l| l.split_once('\t'))
            .map(|(b, w)| (b.trim().to_string(), w.trim().to_string()))
            .collect()
    }

    fn save_branch_map(&self, map: &BTreeMap<String, String>) -> Result<()> {
        let mut text = String::new();
        for (b, w) in map {
            let _ = writeln!(text, "{b}\t{w}");
        }
        self.common
            .join("git-map")
            .write_atomically(text.as_bytes())
    }

    fn heads(&self) -> Result<BTreeMap<String, ObjectId>> {
        let mut out = BTreeMap::new();
        let Ok(entries) = fs::read_dir(self.common.join("refs/workspaces")) else {
            return Ok(out);
        };
        for entry in entries {
            let entry = entry?;
            if let Ok(id) = ObjectId::from_hex(&fs::read_to_string(entry.path())?) {
                out.insert(entry.file_name().to_string_lossy().into_owned(), id);
            }
        }
        Ok(out)
    }

    fn is_commit(&self, id: &ObjectId) -> bool {
        let mut store = FsStore::new(self.common);
        matches!(store.get(id), Ok(Some(Object::Commit(_))))
    }

    /// Name a workspace per branch: HEAD's is `main`, earlier names
    /// stay, new ones are the branch's, made safe.
    fn name_branches(&self, branches: &[(String, ObjectId)]) -> BTreeMap<String, String> {
        let old = self.branch_map();
        let mut map = BTreeMap::new();
        let mut used = BTreeSet::new();
        if let Some(h) = Head::branch(self.common).filter(|h| branches.iter().any(|(b, _)| b == h))
        {
            map.insert(h, "main".to_string());
            used.insert("main".to_string());
        }
        for (b, _) in branches {
            match old.get(b) {
                Some(w) if !map.contains_key(b) && w != "main" && used.insert(w.clone()) => {
                    map.insert(b.clone(), w.clone());
                }
                _ => {}
            }
        }
        for (b, _) in branches {
            if !map.contains_key(b) {
                map.insert(b.clone(), crate::git::sanitize_workspace(b, &mut used));
            }
        }
        map
    }

    /// Make one workspace per branch in `refs`; drop the rest.
    pub(super) fn derive(&self, refs: &BTreeMap<String, ObjectId>) -> Result<()> {
        let branches: Vec<(String, ObjectId)> = refs
            .iter()
            .filter_map(|(r, id)| Some((r.strip_prefix("refs/heads/")?.to_string(), *id)))
            .filter(|(_, id)| self.is_commit(id))
            .collect();
        let map = self.name_branches(&branches);
        let dir = self.common.join("refs/workspaces");
        fs::create_dir_all(&dir)?;
        let wanted: BTreeSet<&String> = map.values().collect();
        let current = self.heads()?;
        for ws in current.keys().filter(|ws| !wanted.contains(ws)) {
            let _ = fs::remove_file(dir.join(ws));
        }
        for (b, id) in &branches {
            if current.get(&map[b]) != Some(id) {
                write_ref(&dir.join(&map[b]), *id)?;
            }
        }
        self.save_branch_map(&map)
    }

    /// Move each branch whose workspace moved (a speedrun push); a
    /// workspace with no branch yet becomes one of its own name.
    pub(super) fn fold(&self) -> Result<usize> {
        let map = self.branch_map();
        let by_ws: BTreeMap<&String, &String> = map.iter().map(|(b, w)| (w, b)).collect();
        let refs = StoreRefs::new(self.common);
        let known = refs.all()?;
        let mut new_map = map.clone();
        let mut moved = 0;
        for (ws, id) in self.heads()? {
            let branch = match by_ws.get(&ws) {
                Some(b) => (*b).clone(),
                None if ws == "main" => Head::branch(self.common).unwrap_or_else(|| "main".into()),
                None => ws.clone(),
            };
            let name = format!("refs/heads/{branch}");
            if known.get(&name) != Some(&id) {
                refs.set(&name, id)?;
                new_map.insert(branch, ws);
                moved += 1;
            }
        }
        if new_map != map {
            self.save_branch_map(&new_map)?;
        }
        Ok(moved)
    }
}
