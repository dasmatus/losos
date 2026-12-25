//! `cache prune`: drop check results, outputs, cargo target folders
//! and artifact pins older than the cutoff.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::Result;
use crate::repo::Repo;

impl Repo {
    pub(crate) fn cache_prune(&self, max_age_days: u64) -> Result<()> {
        let cutoff_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis())
            .saturating_sub(u128::from(max_age_days) * 86_400_000);
        let cut = Cutoff {
            repo: self,
            ms: cutoff_ms,
        };
        let mut remaining: HashSet<String> = HashSet::new();
        let checks = cut.checks(&mut remaining) + cut.legacy(&mut remaining)?;
        let artifacts = cut.artifact_refs();
        let orphans = cut.orphans(&remaining);
        let cargo = cut.cargo();
        out!(
            "pruned {checks} check entr(ies), {cargo} cargo target dir(s), {artifacts} artifact ref(s), {orphans} orphaned output(s)"
        );
        Ok(())
    }
}

struct Cutoff<'r> {
    repo: &'r Repo,
    ms: u128,
}

impl Cutoff<'_> {
    /// Was this entry last changed before the cutoff?
    fn stale(&self, path: &Path) -> bool {
        fs::metadata(path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .is_some_and(|d| d.as_millis() < self.ms)
    }

    /// Does a stored time field say expired? Undated entries have no
    /// known age and are kept.
    fn expired(&self, millis: Option<&str>) -> bool {
        millis.is_some_and(|s| s.trim().parse::<u128>().map_or(true, |ms| ms < self.ms))
    }

    fn drop_output(&self, key: &str) {
        let log = self.repo.common().join("cache/check-outputs");
        let _ = fs::remove_file(log.join(format!("{key}.log")));
    }

    /// Per-key result files: each is read once; expired ones go with
    /// their output.
    fn checks(&self, remaining: &mut HashSet<String>) -> usize {
        let mut removed = 0;
        let Ok(rd) = fs::read_dir(self.repo.common().join("cache/checks")) else {
            return 0;
        };
        for e in rd.flatten() {
            let key = e.file_name().to_string_lossy().into_owned();
            if key.starts_with('.') {
                continue;
            }
            let text = fs::read_to_string(e.path()).unwrap_or_default();
            if self.expired(text.trim().split_once('\t').map(|(_, ms)| ms)) {
                let _ = fs::remove_file(e.path());
                self.drop_output(&key);
                removed += 1;
            } else {
                remaining.insert(key);
            }
        }
        removed
    }

    /// The legacy shared index, rewritten without expired lines.
    fn legacy(&self, remaining: &mut HashSet<String>) -> Result<usize> {
        let path = self.repo.common().join("cache/check-cache");
        let Ok(text) = fs::read_to_string(&path) else {
            return Ok(0);
        };
        let mut kept: Vec<&str> = Vec::new();
        let mut removed = 0;
        for line in text.lines() {
            let mut f = line.split('\t');
            let key = f.next().unwrap_or("");
            if self.expired(f.nth(1)) {
                self.drop_output(key);
                removed += 1;
            } else {
                remaining.insert(key.to_string());
                kept.push(line);
            }
        }
        if removed > 0 {
            let tmp = path.with_extension("tmp");
            fs::write(&tmp, kept.join("\n") + "\n")?;
            fs::rename(&tmp, &path)?;
        }
        Ok(removed)
    }

    /// Expired artifact pins (objects become gc-eligible after the
    /// gc grace period; prune only drops the pin).
    fn artifact_refs(&self) -> usize {
        let mut removed = 0;
        let Ok(names) = fs::read_dir(self.repo.common().join("refs/artifacts")) else {
            return 0;
        };
        for name in names.flatten() {
            let Ok(keys) = fs::read_dir(name.path()) else {
                continue;
            };
            for key in keys.flatten() {
                if self.stale(&key.path()) {
                    let _ = fs::remove_file(key.path());
                    removed += 1;
                }
            }
        }
        removed
    }

    /// Logs whose check entry is gone (by prune or by hand), which
    /// would otherwise accumulate forever.
    fn orphans(&self, remaining: &HashSet<String>) -> usize {
        let mut removed = 0;
        let Ok(rd) = fs::read_dir(self.repo.common().join("cache/check-outputs")) else {
            return 0;
        };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name
                .strip_suffix(".log")
                .is_some_and(|k| !remaining.contains(k))
            {
                let _ = fs::remove_file(e.path());
                removed += 1;
            }
        }
        removed
    }

    fn cargo(&self) -> usize {
        let mut removed = 0;
        let Ok(rd) = fs::read_dir(self.repo.common().join("cache/cargo")) else {
            return 0;
        };
        for e in rd.flatten() {
            if self.stale(&e.path()) && e.path().is_dir() {
                let _ = fs::remove_dir_all(e.path());
                removed += 1;
            }
        }
        removed
    }
}
