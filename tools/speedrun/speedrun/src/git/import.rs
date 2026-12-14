//! `speedrun import-git`: every branch of a git repository becomes
//! a workspace, with its whole history.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use speedrun_core::ObjectId;

use super::feed::Feed;
use super::importer::Importer;
use super::land::land_workspaces;
use super::names::{load_map, sanitize_workspace, save_map};
use super::run::git_output;
use crate::error::{Fail, Result};
use crate::repo::{ensure_snapshot, FsStore, Repo};

pub fn import_git(repo: &Repo, store: &mut FsStore, jobs: usize, git_path: &Path) -> Result<()> {
    if !repo.is_main {
        return Err(Fail::new(
            "speedrun::import-git",
            "import-git runs at the repository root (the main workspace)",
        ));
    }
    let prior_files = ensure_snapshot(repo, store, jobs)?.files.clone();
    let (branches, head_branch) = list_branches(git_path)?;

    let feed = Feed::start(git_path, &branches)?;
    let mut importer = Importer::new(repo, store)?;
    for received in &feed.items {
        let item = received.map_err(|e| Fail::new("speedrun::import-git", e))?;
        importer.apply(store, item)?;
    }
    feed.finish()?;
    let heads = importer.branch_head;

    // Read before the heads move: a workspace checked out already
    // changes only what differs from its old head.
    let mut used: BTreeSet<String> = repo.workspace_names()?;
    let mut map = load_map(repo);
    used.extend(map.values().cloned());
    let prior_heads: BTreeMap<String, Option<ObjectId>> = used
        .iter()
        .map(|w| (w.clone(), repo.workspace_head(w).ok().flatten()))
        .collect();

    let main = main_of(head_branch, &heads);
    for (branch, id) in &heads {
        let ws = if Some(branch) == main.as_ref() {
            map.insert(branch.clone(), "main".to_string());
            "main".to_string()
        } else if let Some(existing) = map.get(branch).cloned() {
            existing
        } else {
            let ws = sanitize_workspace(branch, &mut used);
            map.insert(branch.clone(), ws.clone());
            ws
        };
        repo.set_workspace_head(&ws, *id)?;
    }
    save_map(repo, &map)?;
    land_workspaces(repo, store, jobs, &heads, &map, &prior_heads, &prior_files)?;

    tracing::info!(
        branches = heads.len(),
        commits = importer.commits,
        "import-git"
    );
    out!(
        "imported {} branch(es), {} commit(s) from {}",
        heads.len(),
        importer.commits,
        git_path.display()
    );
    Ok(())
}

/// The repository's branches and the one HEAD names, if any.
fn list_branches(git_path: &Path) -> Result<(Vec<String>, Option<String>)> {
    let listed = git_output(
        git_path,
        &["for-each-ref", "--format=%(refname:short)", "refs/heads"],
    )?;
    let branches: Vec<String> = String::from_utf8_lossy(&listed)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    if branches.is_empty() {
        return Err(Fail::new(
            "speedrun::import-git",
            format!("{} has no branches", git_path.display()),
        ));
    }
    let head = git_output(git_path, &["symbolic-ref", "-q", "--short", "HEAD"])
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    Ok((branches, head))
}

/// The branch git had checked out becomes the main workspace; that
/// is what makes the round trip land where it started.
fn main_of(head: Option<String>, heads: &BTreeMap<String, ObjectId>) -> Option<String> {
    [head, Some("main".to_string()), Some("master".to_string())]
        .into_iter()
        .flatten()
        .find(|b| heads.contains_key(b))
        .or_else(|| heads.keys().next().cloned())
}
