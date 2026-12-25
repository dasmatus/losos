//! `cache list` and `cache stats`.

use crate::prelude::*;
use std::fs;

use crate::error::Result;
use crate::repo::{FsStore, Repo};

impl Repo {
    pub(crate) fn cache_list(&self, store: &mut FsStore) -> Result<()> {
        let trees = self.artifact_trees();
        if trees.is_empty() {
            out!("no cached artifacts");
            return Ok(());
        }
        for (name, key, tree) in &trees {
            let reachable = store.reachable_tree(*tree)?;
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

    pub(crate) fn cache_stats(&self) {
        let objects = self.common().join("objects");
        let (obj_count, obj_bytes) = objects.dir_stats();
        out!("object store: {obj_count} object(s), {obj_bytes} byte(s)");
        let checks = self.common().join("cache/check-cache");
        let per_key = fs::read_dir(self.common().join("cache/checks")).map_or(0, |d| {
            d.flatten()
                .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
                .count()
        });
        let legacy = fs::read_to_string(&checks).map_or(0, |t| t.lines().count());
        let entries = per_key + legacy;
        out!(
            "check cache: {entries} entr(ies), {} byte(s) of outputs",
            (self.common().join("cache/check-outputs")).dir_bytes()
        );
        let cargo = self.common().join("cache/cargo");
        let cargo_dirs = fs::read_dir(&cargo).map_or(0, |d| d.flatten().count());
        out!(
            "cargo target cache: {cargo_dirs} package dir(s), {} byte(s)",
            cargo.dir_bytes()
        );
        out!(
            "cached artifacts: {} entr(ies)",
            self.artifact_trees().len()
        );
    }
}

pub(crate) trait DirStats {
    fn dir_stats(&self) -> (usize, u64);

    fn dir_bytes(&self) -> u64;
}

impl DirStats for std::path::Path {
    fn dir_stats(&self) -> (usize, u64) {
        let mut count = 0usize;
        let mut total = 0u64;
        let Ok(rd) = fs::read_dir(self) else {
            return (0, 0);
        };
        for e in rd.flatten() {
            let p = e.path();
            if e.file_type().is_ok_and(|f| f.is_dir()) {
                let (c, b) = p.dir_stats();
                count += c;
                total += b;
            } else if let Ok(m) = e.metadata() {
                count += 1;
                total += m.len();
            }
        }
        (count, total)
    }

    fn dir_bytes(&self) -> u64 {
        self.dir_stats().1
    }
}
