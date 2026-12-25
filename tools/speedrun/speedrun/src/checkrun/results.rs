//! The shared store of green results under `.speedrun/cache/`.

use crate::prelude::*;
use crate::repo::StatEntry;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

use speedrun_core::check::CheckJob;
use speedrun_core::hash::ObjectId;

use super::job::{JobResult, Outcome};
use crate::error::Result;
use crate::repo::Repo;

pub(crate) struct CacheEntry {
    job_id: String,
    millis: u128,
}

impl Repo {
    /// The legacy shared/per-workspace index files, read lazily and
    /// only on a per-key miss (the immutable per-key files are the
    /// primary store; see `cache_hit`).
    pub(crate) fn load_legacy_cache(&self) -> BTreeMap<String, CacheEntry> {
        let mut out: BTreeMap<String, CacheEntry> = BTreeMap::new();
        let legacy = [
            self.meta_dir(self.workspace()).join("check-cache"),
            self.common().join("cache/check-cache"),
        ];
        for path in &legacy {
            if let Ok(text) = fs::read_to_string(path) {
                for line in text.lines() {
                    let mut f = line.split('\t');
                    if let (Some(k), Some(job)) = (f.next(), f.next()) {
                        out.insert(
                            k.to_string(),
                            CacheEntry {
                                job_id: job.to_string(),
                                millis: f.next().and_then(|s| s.parse().ok()).unwrap_or(0),
                            },
                        );
                    }
                }
            }
        }
        out
    }

    /// Is there a cached green result for `key`? One metadata probe of
    /// the per-key file, falling back to the legacy index (loaded once
    /// per run on first miss). The old shape read and parsed every
    /// cache entry ever written on every check.
    pub(crate) fn cache_hit(
        &self,
        key: &str,
        legacy: &mut Option<BTreeMap<String, CacheEntry>>,
    ) -> bool {
        if self.common().join("cache/checks").join(key).exists() {
            return true;
        }
        legacy
            .get_or_insert_with(|| self.load_legacy_cache())
            .contains_key(key)
    }

    pub(crate) fn write_cache_entry(&self, key: &str, entry: &CacheEntry) -> Result<()> {
        let dir = self.common().join("cache/checks");
        fs::create_dir_all(&dir)?;
        let tmp = dir.join(format!(".tmp-{key}-{}", std::process::id()));
        fs::write(&tmp, format!("{}\t{}\n", entry.job_id, entry.millis))?;
        fs::rename(&tmp, dir.join(key))?;
        Ok(())
    }

    /// Store every green, cacheable result whose inputs are still
    /// exactly what its key was computed from (verify-after-run closes
    /// the snapshot/live-tree TOCTOU), with its output for replay.
    pub(crate) fn persist_results(&self, planned: &[CheckJob], results: &[JobResult]) {
        let outputs_dir = self.outputs_dir();
        let mut verified: HashMap<(String, ObjectId, i128), bool> = HashMap::new();
        for r in results {
            let Outcome::Passed(text) = r.outcome() else {
                continue;
            };
            let job = &planned[r.index()];
            if !job.cacheable() {
                continue;
            }
            let unchanged = r.expected().iter().all(|(path, id, st)| {
                let sig = (
                    path.clone(),
                    *id,
                    st.as_ref().map_or(0, StatEntry::mtime_ns),
                );
                *verified.entry(sig).or_insert_with(|| {
                    self.current_blob(path, id, st.as_ref()).as_ref() == Some(id)
                })
            });
            if !unchanged {
                tracing::warn!(check = %job.id(), "inputs changed during the run; not caching");
                continue;
            }
            let entry = CacheEntry {
                job_id: job.id().clone(),
                millis: SystemTime::now().epoch_millis(),
            };
            if let Err(e) = self.write_cache_entry(r.key(), &entry) {
                tracing::warn!(check = %job.id(), "could not write cache entry: {e}");
                continue;
            }
            if !text.trim().is_empty() && fs::create_dir_all(&outputs_dir).is_ok() {
                let tmp = outputs_dir.join(format!(".tmp{}-{}", std::process::id(), r.key()));
                if fs::write(&tmp, text).is_ok() {
                    let _ = fs::rename(&tmp, outputs_dir.join(format!("{}.log", r.key())));
                }
            }
        }
    }

    /// Where a green result's output waits to be replayed.
    pub(crate) fn outputs_dir(&self) -> PathBuf {
        self.common().join("cache/check-outputs")
    }
}
