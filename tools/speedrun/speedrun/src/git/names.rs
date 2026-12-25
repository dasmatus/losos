//! The branch↔workspace map in `.speedrun/git-map`, and the names
//! a branch gets as a workspace.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;

use crate::error::Result;
use crate::repo::Repo;

impl Repo {
    pub(crate) fn load_branch_map(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        if let Ok(text) = fs::read_to_string(self.common().join("git-map")) {
            for line in text.lines() {
                if let Some((b, w)) = line.split_once('\t') {
                    out.insert(b.trim().to_string(), w.trim().to_string());
                }
            }
        }
        out
    }

    pub(crate) fn save_branch_map(&self, map: &BTreeMap<String, String>) -> Result<()> {
        let mut text = String::new();
        for (b, w) in map {
            let _ = writeln!(text, "{b}\t{w}");
        }
        let path = self.common().join("git-map");
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, text)?;
        fs::rename(&tmp, &path)?;
        Ok(())
    }

    /// Workspace → the first branch mapped to it.
    pub(crate) fn branch_of_workspace(&self) -> HashMap<String, String> {
        let mut rev = HashMap::new();
        for (branch, ws) in self.load_branch_map() {
            rev.entry(ws).or_insert(branch);
        }
        rev
    }

    /// The branch the `main` workspace exports as: the branch it was
    /// imported from, else `main`.
    pub(crate) fn main_branch(&self) -> String {
        self.load_branch_map()
            .into_iter()
            .find(|(_, ws)| ws == "main")
            .map_or_else(|| "main".to_string(), |(branch, _)| branch)
    }
}

pub(crate) trait BranchNames {
    /// The branch a workspace exports as: its mapped branch, else its
    /// own name.
    fn branch_name(&self, workspace: &str) -> String;
}

impl BranchNames for std::collections::HashMap<String, String> {
    fn branch_name(&self, workspace: &str) -> String {
        self.get(workspace)
            .cloned()
            .unwrap_or_else(|| workspace.to_string())
    }
}

pub(crate) trait RefNames {
    fn sanitize_workspace(&self, used: &mut BTreeSet<String>) -> String;

    fn short_ref(&self) -> Option<String>;
}

impl RefNames for str {
    fn sanitize_workspace(&self, used: &mut BTreeSet<String>) -> String {
        let mut base: String = self
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        while base.starts_with('.') || base.ends_with('.') {
            base = base.trim_matches('.').to_string();
        }
        if base.is_empty() {
            base = "imported".to_string();
        }
        let mut candidate = base.clone();
        let mut n = 2;
        while used.contains(&candidate) {
            candidate = format!("{base}-{n}");
            n += 1;
        }
        used.insert(candidate.clone());
        candidate
    }

    fn short_ref(&self) -> Option<String> {
        self.strip_prefix("refs/heads/").map(ToString::to_string)
    }
}
