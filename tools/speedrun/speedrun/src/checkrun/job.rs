//! Running one check and what it came to.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use speedrun_core::check::CheckJob;
use speedrun_core::hash::ObjectId;

use crate::repo::{Repo, StatEntry};

#[derive(Clone)]
pub(crate) enum Outcome {
    Passed(String),
    Failed(String),
    Skipped(String),
    Cached,
}

/// A relevant file as the key saw it: path, blob and stat.
pub(crate) type Expected = Vec<(String, ObjectId, Option<StatEntry>)>;

pub(crate) struct JobResult {
    pub(crate) index: usize,
    pub(crate) outcome: Outcome,
    pub(crate) millis: u128,
    pub(crate) key: String,
    pub(crate) expected: Expected,
}

fn cap_output(text: &str) -> String {
    const MAX: usize = 256 * 1024;
    if text.len() <= MAX {
        return text.to_string();
    }
    let start = text.len() - MAX;
    let mut at = start;
    while at < text.len() && !text.is_char_boundary(at) {
        at += 1;
    }
    format!("…(truncated)\n{}", &text[at..])
}

pub(crate) fn run_one(
    repo: &Repo,
    job: &CheckJob,
    target_dir: Option<&Path>,
    use_sccache: bool,
) -> (Outcome, u128, String) {
    let start = Instant::now();
    let cwd = match &job.cwd {
        Some(d) => repo.root.join(d),
        None => repo.root.clone(),
    };
    let mut cmd = Command::new(&job.program);
    cmd.args(&job.args).current_dir(&cwd);
    if let Some(dir) = target_dir {
        cmd.env("CARGO_TARGET_DIR", dir);
    }
    if use_sccache {
        if std::env::var_os("RUSTC_WRAPPER").is_none() {
            cmd.env("RUSTC_WRAPPER", "sccache");
        }
        // sccache cannot cache incremental artifacts.
        if std::env::var_os("CARGO_INCREMENTAL").is_none() {
            cmd.env("CARGO_INCREMENTAL", "0");
        }
    }
    let combined = |out: &Output| {
        let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
        if !out.stderr.is_empty() {
            s.push_str(&String::from_utf8_lossy(&out.stderr));
        }
        cap_output(&s)
    };
    match cmd.output() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (
            Outcome::Skipped(format!("{} not on PATH", job.program)),
            start.elapsed().as_millis(),
            String::new(),
        ),
        Err(e) => (
            Outcome::Failed(format!("could not run: {e}")),
            start.elapsed().as_millis(),
            String::new(),
        ),
        Ok(out) => {
            let ms = start.elapsed().as_millis();
            let text = combined(&out);
            if out.status.success() {
                (Outcome::Passed(text.clone()), ms, text)
            } else {
                let tail = text
                    .chars()
                    .rev()
                    .take(1500)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>();
                (
                    Outcome::Failed(format!("exit {}\n{tail}", out.status)),
                    ms,
                    text,
                )
            }
        }
    }
}

/// A check the cache could not answer.
pub(crate) struct Pending {
    pub(crate) index: usize,
    pub(crate) job: CheckJob,
    pub(crate) key: String,
    pub(crate) target: Option<PathBuf>,
    pub(crate) expected: Expected,
}

/// Run every pending check on up to `jobs` threads.
pub(crate) fn run_all(
    repo: &Repo,
    pending: &[Pending],
    jobs: usize,
    use_sccache: bool,
) -> Vec<JobResult> {
    let next = AtomicUsize::new(0);
    let bag: Mutex<Vec<JobResult>> = Mutex::new(Vec::new());
    let workers = jobs.max(1).min(pending.len());
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                while let Some(p) = pending.get(next.fetch_add(1, Ordering::SeqCst)) {
                    let (outcome, millis, _text) =
                        run_one(repo, &p.job, p.target.as_deref(), use_sccache);
                    let result = JobResult {
                        index: p.index,
                        outcome,
                        millis,
                        key: p.key.clone(),
                        expected: p.expected.clone(),
                    };
                    if let Ok(mut b) = bag.lock() {
                        b.push(result);
                    }
                }
            });
        }
    });
    bag.into_inner().unwrap_or_else(|e| e.into_inner())
}
