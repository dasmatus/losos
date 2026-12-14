//! The shared store of green results under `.speedrun/cache/`.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use speedrun_core::check::CheckJob;
use speedrun_core::hash::ObjectId;

use super::job::{JobResult, Outcome};
use super::relevant::cacheable;
use super::verify::current_blob;
use crate::error::Result;
use crate::repo::Repo;

pub(crate) fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

pub(crate) struct CacheEntry {
    pub(crate) job_id: String,
    pub(crate) millis: u128,
}

/// The legacy shared/per-workspace index files, read lazily and
/// only on a per-key miss (the immutable per-key files are the
/// primary store; see cache_hit).
pub(crate) fn load_legacy_cache(repo: &Repo) -> BTreeMap<String, CacheEntry> {
    let mut out: BTreeMap<String, CacheEntry> = BTreeMap::new();
    let legacy = [
        repo.meta_dir(&repo.workspace).join("check-cache"),
        repo.common.join("cache/check-cache"),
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
    repo: &Repo,
    key: &str,
    legacy: &mut Option<BTreeMap<String, CacheEntry>>,
) -> bool {
    if repo.common.join("cache/checks").join(key).exists() {
        return true;
    }
    legacy
        .get_or_insert_with(|| load_legacy_cache(repo))
        .contains_key(key)
}

pub(crate) fn write_cache_entry(repo: &Repo, key: &str, entry: &CacheEntry) -> Result<()> {
    let dir = repo.common.join("cache/checks");
    fs::create_dir_all(&dir)?;
    let tmp = dir.join(format!(".tmp-{key}-{}", std::process::id()));
    fs::write(&tmp, format!("{}\t{}\n", entry.job_id, entry.millis))?;
    fs::rename(&tmp, dir.join(key))?;
    Ok(())
}

/// Store every green, cacheable result whose inputs are still
/// exactly what its key was computed from (verify-after-run closes
/// the snapshot/live-tree TOCTOU), with its output for replay.
pub(crate) fn persist(repo: &Repo, planned: &[CheckJob], results: &[JobResult]) {
    let outputs_dir = outputs_dir(repo);
    let mut verified: HashMap<(String, ObjectId, i128), bool> = HashMap::new();
    for r in results {
        let Outcome::Passed(text) = &r.outcome else {
            continue;
        };
        let job = &planned[r.index];
        if !cacheable(job) {
            continue;
        }
        let unchanged = r.expected.iter().all(|(path, id, st)| {
            let sig = (
                path.clone(),
                *id,
                st.as_ref().map(|s| s.mtime_ns).unwrap_or(0),
            );
            *verified
                .entry(sig)
                .or_insert_with(|| current_blob(repo, path, id, st.as_ref()).as_ref() == Some(id))
        });
        if !unchanged {
            tracing::warn!(check = %job.id, "inputs changed during the run; not caching");
            continue;
        }
        let entry = CacheEntry {
            job_id: job.id.clone(),
            millis: now_ms(),
        };
        if let Err(e) = write_cache_entry(repo, &r.key, &entry) {
            tracing::warn!(check = %job.id, "could not write cache entry: {e}");
            continue;
        }
        if !text.trim().is_empty() && fs::create_dir_all(&outputs_dir).is_ok() {
            let tmp = outputs_dir.join(format!(".tmp{}-{}", std::process::id(), r.key));
            if fs::write(&tmp, text).is_ok() {
                let _ = fs::rename(&tmp, outputs_dir.join(format!("{}.log", r.key)));
            }
        }
    }
}

/// Where a green result's output waits to be replayed.
pub(crate) fn outputs_dir(repo: &Repo) -> PathBuf {
    repo.common.join("cache/check-outputs")
}
