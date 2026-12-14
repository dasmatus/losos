//! The `check` command from changed files to a verdict.

use std::collections::BTreeMap;
use std::fs;

use speedrun_core::check::{detect, CheckJob};
use speedrun_core::hash::ObjectId;
use tracing::info;

use super::job::{run_all, Expected, JobResult, Outcome, Pending};
use super::key::{cache_key, cargo_target_dir};
use super::probe::{on_path, probe_versions};
use super::relevant::{cacheable, relevant_files};
use super::results::{cache_hit, outputs_dir, persist, CacheEntry};
use super::signals::gather_signals;
use crate::error::{Fail, Result};
use crate::repo::{ensure_snapshot, FsStore, Repo, Snapshot};

pub fn run_check(
    repo: &Repo,
    store: &mut FsStore,
    jobs: usize,
    all: bool,
    force: bool,
) -> Result<()> {
    let snap = ensure_snapshot(repo, store, jobs)?;
    let changed: Vec<String> = if all || snap.head.is_none() {
        snap.files.keys().cloned().collect()
    } else {
        crate::repo::snapshot_changes(store, &snap)?
            .into_iter()
            .map(|c| c.path)
            .collect()
    };
    if changed.is_empty() {
        out!("no relevant checks for 0 changed file(s)");
        return Ok(());
    }
    let planned = detect(&gather_signals(repo, &snap.files), &changed);
    if planned.is_empty() {
        out!("no relevant checks for {} changed file(s)", changed.len());
        return Ok(());
    }
    for j in &planned {
        info!(check = %j.id, program = %j.program, reason = %j.reason, "planned");
    }
    let (versions, rustc_id) = probe_versions(&repo.root, &planned);

    let mut legacy: Option<BTreeMap<String, CacheEntry>> = None;
    let mut results: Vec<JobResult> = Vec::new();
    let mut pending: Vec<Pending> = Vec::new();
    for (index, job) in planned.iter().enumerate() {
        let relevant = relevant_files(job, &changed, &snap.files);
        let version = versions.get(&job.program).map(String::as_str).unwrap_or("");
        let key = cache_key(job, &relevant, &snap.files, version);
        if cacheable(job) && !force && cache_hit(repo, &key, &mut legacy) {
            results.push(JobResult {
                index,
                outcome: Outcome::Cached,
                millis: 0,
                key,
                expected: Vec::new(),
            });
        } else {
            pending.push(Pending {
                index,
                job: job.clone(),
                key,
                target: cargo_target_dir(repo, job, &rustc_id),
                expected: expected_of(&snap, &relevant),
            });
        }
    }
    if !pending.is_empty() {
        results.extend(run_all(repo, &pending, jobs, on_path("sccache")));
        persist(repo, &planned, &results);
    }
    results.sort_by_key(|r| r.index);
    report(repo, &planned, &results)
}

/// The relevant files as the snapshot saw them.
fn expected_of(snap: &Snapshot, relevant: &[String]) -> Expected {
    relevant
        .iter()
        .filter_map(|path| {
            let (_, id): &(u32, ObjectId) = snap.files.get(path)?;
            Some((path.clone(), *id, snap.stats.get(path).cloned()))
        })
        .collect()
}

/// One line per check, replayed output for cached ones, and a
/// failure naming every check that failed.
fn report(repo: &Repo, planned: &[CheckJob], results: &[JobResult]) -> Result<()> {
    let outputs = outputs_dir(repo);
    let mut failed: Vec<String> = Vec::new();
    for r in results {
        let job = &planned[r.index];
        match &r.outcome {
            Outcome::Passed(_) => out!("✓ {} ({} ms)", job.id, r.millis),
            Outcome::Cached => {
                out!("↷ {} (cached)", job.id);
                if let Ok(text) = fs::read_to_string(outputs.join(format!("{}.log", r.key))) {
                    let text = text.trim_end();
                    if !text.is_empty() {
                        out!("{text}");
                    }
                }
            }
            Outcome::Skipped(why) => {
                out!("- {} skipped: {why}", job.id);
                tracing::warn!(check = %job.id, "{why}");
            }
            Outcome::Failed(detail) => {
                out!("✗ {} ({} ms)", job.id, r.millis);
                failed.push(format!("{}:\n{detail}", job.id));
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
