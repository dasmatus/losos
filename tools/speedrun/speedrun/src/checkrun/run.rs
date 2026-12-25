//! The `check` command from changed files to a verdict.

use crate::prelude::*;
use std::collections::BTreeMap;
use std::fs;

use speedrun_core::check::CheckJob;
use speedrun_core::hash::ObjectId;
use tracing::info;

use super::job::{Expected, JobResult, Outcome, Pending};

use super::results::CacheEntry;
use crate::error::{Fail, Result};
use crate::repo::{FsStore, Repo, Snapshot};

impl Repo {
    pub(crate) fn run_check(
        &self,
        store: &mut FsStore,
        jobs: usize,
        all: bool,
        force: bool,
    ) -> Result<()> {
        let snap = self.ensure_snapshot(store, jobs)?;
        let changed: Vec<String> = if all || snap.head().is_none() {
            snap.files().keys().cloned().collect()
        } else {
            store
                .snapshot_changes(&snap)?
                .into_iter()
                .map(|c| c.path().clone())
                .collect()
        };
        if changed.is_empty() {
            out!("no relevant checks for 0 changed file(s)");
            return Ok(());
        }
        let planned = (self.gather_signals(snap.files())).detect(&changed);
        if planned.is_empty() {
            out!("no relevant checks for {} changed file(s)", changed.len());
            return Ok(());
        }
        for j in &planned {
            info!(check = %j.id(), program = %j.program(), reason = %j.reason(), "planned");
        }
        let (versions, rustc_id) = self.root().probe_versions(&planned);

        let mut legacy: Option<BTreeMap<String, CacheEntry>> = None;
        let mut results: Vec<JobResult> = Vec::new();
        let mut pending: Vec<Pending> = Vec::new();
        for (index, job) in planned.iter().enumerate() {
            let relevant = job.relevant_files(&changed, snap.files());
            let version = versions.get(job.program()).map_or("", String::as_str);
            let key = job.cache_key(&relevant, snap.files(), version);
            if job.cacheable() && !force && self.cache_hit(&key, &mut legacy) {
                results.push(
                    JobResult::build()
                        .index(index)
                        .outcome(Outcome::Cached)
                        .millis(0)
                        .key(key)
                        .expected(Vec::new())
                        .done(),
                );
            } else {
                pending.push(
                    Pending::build()
                        .index(index)
                        .job(job.clone())
                        .key(key)
                        .target(self.cargo_target_dir(job, &rustc_id))
                        .expected(snap.expected_blobs(&relevant))
                        .done(),
                );
            }
        }
        if !pending.is_empty() {
            results.extend(self.run_all(&pending, jobs, ("sccache").on_path()));
            self.persist_results(&planned, &results);
        }
        results.sort_by_key(JobResult::index);
        self.report_check(&planned, &results)
    }

    /// One line per check, replayed output for cached ones, and a
    /// failure naming every check that failed.
    fn report_check(&self, planned: &[CheckJob], results: &[JobResult]) -> Result<()> {
        let outputs = self.outputs_dir();
        let mut failed: Vec<String> = Vec::new();
        for r in results {
            let job = &planned[r.index()];
            match r.outcome() {
                Outcome::Passed(_) => out!("✓ {} ({} ms)", job.id(), r.millis()),
                Outcome::Cached => {
                    out!("↷ {} (cached)", job.id());
                    if let Ok(text) = fs::read_to_string(outputs.join(format!("{}.log", r.key()))) {
                        let text = text.trim_end();
                        if !text.is_empty() {
                            out!("{text}");
                        }
                    }
                }
                Outcome::Skipped(why) => {
                    out!("- {} skipped: {why}", job.id());
                    tracing::warn!(check = %job.id(), "{why}");
                }
                Outcome::Failed(detail) => {
                    out!("✗ {} ({} ms)", job.id(), r.millis());
                    failed.push(format!("{}:\n{detail}", job.id()));
                }
            }
        }
        if failed.is_empty() {
            return Ok(());
        }
        Err(Fail::new(
            "speedrun::check-failed",
            format!("{} check(s) failed", failed.len()),
        )
        .help(failed.join("\n\n")))
    }
}

impl Snapshot {
    /// The relevant files as the snapshot saw them.
    fn expected_blobs(&self, relevant: &[String]) -> Expected {
        relevant
            .iter()
            .filter_map(|path| {
                let (_, id): &(Mode, ObjectId) = self.files().get(path)?;
                Some((path.clone(), *id, self.stats().get(path).cloned()))
            })
            .collect()
    }
}
