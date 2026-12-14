//! The branch↔workspace map in `.speedrun/git-map`, and the names
//! a branch gets as a workspace.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;

use crate::error::Result;
use crate::repo::Repo;

pub(crate) fn load_map(repo: &Repo) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Ok(text) = fs::read_to_string(repo.common.join("git-map")) {
        for line in text.lines() {
            if let Some((b, w)) = line.split_once('\t') {
                out.insert(b.trim().to_string(), w.trim().to_string());
            }
        }
    }
    out
}

pub(crate) fn save_map(repo: &Repo, map: &BTreeMap<String, String>) -> Result<()> {
    let mut text = String::new();
    for (b, w) in map {
        text.push_str(&format!("{b}\t{w}\n"));
    }
    let path = repo.common.join("git-map");
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

/// Workspace → the first branch mapped to it.
pub(crate) fn branch_of_workspace(repo: &Repo) -> HashMap<String, String> {
    let mut rev = HashMap::new();
    for (branch, ws) in load_map(repo) {
        rev.entry(ws).or_insert(branch);
    }
    rev
}

/// The branch a workspace exports as: its mapped branch, else its
/// own name.
pub(crate) fn branch_name(rev: &HashMap<String, String>, workspace: &str) -> String {
    rev.get(workspace)
        .cloned()
        .unwrap_or_else(|| workspace.to_string())
}

/// The branch the `main` workspace exports as: the branch it was
/// imported from, else `main`.
pub(crate) fn main_branch(repo: &Repo) -> String {
    load_map(repo)
        .into_iter()
        .find(|(_, ws)| ws == "main")
        .map(|(branch, _)| branch)
        .unwrap_or_else(|| "main".to_string())
}

pub(crate) fn sanitize_workspace(branch: &str, used: &mut BTreeSet<String>) -> String {
    let mut base: String = branch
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

pub(crate) fn short_ref(reference: &str) -> Option<String> {
    reference
        .strip_prefix("refs/heads/")
        .map(ToString::to_string)
}
