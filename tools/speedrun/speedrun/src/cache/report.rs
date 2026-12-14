//! `cache list` and `cache stats`.

use std::fs;
use std::path::Path;

use speedrun_core::sync::reachable_tree;

use super::keys::artifact_trees;
use crate::error::Result;
use crate::repo::{FsStore, Repo};

pub fn list(repo: &Repo, store: &mut FsStore) -> Result<()> {
    let trees = artifact_trees(repo);
    if trees.is_empty() {
        out!("no cached artifacts");
        return Ok(());
    }
    for (name, key, tree) in &trees {
        let reachable = reachable_tree(store, *tree)?;
        // Stored size is the encoded size by construction: stat,
        // don't read+decode+re-encode every object just to count.
        let bytes: u64 = reachable.iter().map(|id| store.object_len(id)).sum();
        out!(
            "{name} {} tree {} ({} object(s), {bytes} byte(s))",
            &key[..12],
            tree.short(),
            reachable.len()
        );
    }
    Ok(())
}

pub(crate) fn dir_stats(path: &Path) -> (usize, u64) {
    let mut count = 0usize;
    let mut total = 0u64;
    let Ok(rd) = fs::read_dir(path) else {
        return (0, 0);
    };
    for e in rd.flatten() {
        let p = e.path();
        if e.file_type().is_ok_and(|f| f.is_dir()) {
            let (c, b) = dir_stats(&p);
            count += c;
            total += b;
        } else if let Ok(m) = e.metadata() {
            count += 1;
            total += m.len();
        }
    }
    (count, total)
}

pub(crate) fn dir_bytes(path: &Path) -> u64 {
    dir_stats(path).1
}

pub fn stats(repo: &Repo) -> Result<()> {
    let objects = repo.common.join("objects");
    let (obj_count, obj_bytes) = dir_stats(&objects);
    out!("object store: {obj_count} object(s), {obj_bytes} byte(s)");
    let checks = repo.common.join("cache/check-cache");
    let per_key = fs::read_dir(repo.common.join("cache/checks"))
        .map(|d| {
            d.flatten()
                .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
                .count()
        })
        .unwrap_or(0);
    let legacy = fs::read_to_string(&checks)
        .map(|t| t.lines().count())
        .unwrap_or(0);
    let entries = per_key + legacy;
    out!(
        "check cache: {entries} entr(ies), {} byte(s) of outputs",
        dir_bytes(&repo.common.join("cache/check-outputs"))
    );
    let cargo = repo.common.join("cache/cargo");
    let cargo_dirs = fs::read_dir(&cargo)
        .map(|d| d.flatten().count())
        .unwrap_or(0);
    out!(
        "cargo target cache: {cargo_dirs} package dir(s), {} byte(s)",
        dir_bytes(&cargo)
    );
    out!("cached artifacts: {} entr(ies)", artifact_trees(repo).len());
    Ok(())
}
