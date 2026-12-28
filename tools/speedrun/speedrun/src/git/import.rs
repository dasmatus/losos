//! `speedrun import-git`: every branch of a git repository becomes
//! a workspace, with its whole history.

use crate::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use speedrun_core::ObjectId;

use super::feed::Feed;
use super::importer::Importer;

use crate::error::{Fail, Result};
use crate::repo::{FsStore, Repo};

impl Repo {
    pub(crate) fn import_git(
        &self,
        store: &mut FsStore,
        jobs: usize,
        git_path: &Path,
    ) -> Result<()> {
        if !self.is_main() {
            return Err(Fail::new(
                "speedrun::import-git",
                "import-git runs at the repository root (the main workspace)",
            ));
        }
        let prior_files = self.ensure_snapshot(store, jobs)?.files().clone();
        let (branches, head_branch) = git_path.list_branches()?;

        let feed = Feed::start(git_path, &branches)?;
        let mut importer = Importer::new(self, store)?;
        for received in feed.items() {
            let item = received.map_err(|e| Fail::new("speedrun::import-git", e))?;
            importer.apply(store, item)?;
        }
        feed.finish()?;
        let heads = importer.branch_head();

        // Read before the heads move: a workspace checked out already
        // changes only what differs from its old head.
        let mut used: BTreeSet<String> = self.workspace_names();
        let mut map = self.load_branch_map();
        used.extend(map.values().cloned());
        let prior_heads: BTreeMap<String, Option<ObjectId>> = used
            .iter()
            .map(|w| (w.clone(), self.workspace_head(w).ok().flatten()))
            .collect();

        let main = head_branch.main_or_first(heads);
        for (branch, id) in heads {
            let ws = if Some(branch) == main.as_ref() {
                map.insert(branch.clone(), "main".to_string());
                "main".to_string()
            } else if let Some(existing) = map.get(branch).cloned() {
                existing
            } else {
                let ws = branch.sanitize_workspace(&mut used);
                map.insert(branch.clone(), ws.clone());
                ws
            };
            self.set_workspace_head(&ws, *id)?;
        }
        self.save_branch_map(&map)?;
        self.land_workspaces(store, jobs, heads, &map, &prior_heads, &prior_files)?;

        tracing::info!(
            branches = heads.len(),
            commits = importer.commits(),
            "import-git"
        );
        out!(
            "imported {} branch(es), {} commit(s) from {}",
            heads.len(),
            importer.commits(),
            git_path.display()
        );
        Ok(())
    }
}

pub(crate) trait GitBranches {
    /// The repository's branches and the one HEAD names, if any.
    fn list_branches(&self) -> Result<(Vec<String>, Option<String>)>;
}

impl GitBranches for std::path::Path {
    fn list_branches(&self) -> Result<(Vec<String>, Option<String>)> {
        let listed =
            self.git_output(&["for-each-ref", "--format=%(refname:short)", "refs/heads"])?;
        let branches: Vec<String> = String::from_utf8_lossy(&listed)
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        if branches.is_empty() {
            return Err(Fail::new(
                "speedrun::import-git",
                format!("{} has no branches", self.display()),
            ));
        }
        let head = self
            .git_output(&["symbolic-ref", "-q", "--short", "HEAD"])
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        Ok((branches, head))
    }
}

pub(crate) trait MainBranch {
    /// The branch git had checked out becomes the main workspace; that
    /// is what makes the round trip land where it started.
    fn main_or_first(self, heads: &BTreeMap<String, ObjectId>) -> Option<String>;
}

impl MainBranch for Option<String> {
    fn main_or_first(self, heads: &BTreeMap<String, ObjectId>) -> Option<String> {
        [self, Some("main".to_string()), Some("master".to_string())]
            .into_iter()
            .flatten()
            .find(|b| heads.contains_key(b))
            .or_else(|| heads.keys().next().cloned())
    }
}
