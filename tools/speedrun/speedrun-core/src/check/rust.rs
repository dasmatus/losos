//! Rust: test, clippy and fmt per Cargo package holding a changed
//! `.rs` file (or a changed Cargo.toml); bare rustfmt outside one.

use alloc::vec::Vec;

use super::changed::Changed;
use super::jobs::{job_in, push_job, scoped_id, with_files};
use super::packages::packages;
use super::{CheckJob, RepoSignals};

const REASON: &str = "Rust sources changed";

pub(crate) fn plan(signals: &RepoSignals, changed: &Changed<'_>, jobs: &mut Vec<CheckJob>) {
    if !changed.any_ext(&["rs"]) && !changed.named("Cargo.toml") {
        return;
    }
    let (dirs, groups) = packages(signals, changed, "Cargo.toml", &["rs"]);
    let has_root_manifest = dirs.contains("");
    for (cwd, files) in &groups {
        if cwd.is_some() || has_root_manifest {
            let dir = cwd.clone().unwrap_or_default();
            for (base, args) in [
                ("rust-test", &["test"][..]),
                (
                    "rust-clippy",
                    &["clippy", "--all-targets", "--", "-D", "warnings"],
                ),
                ("rust-fmt", &["fmt", "--check"]),
            ] {
                let j = job_in(scoped_id(base, &dir), "cargo", args, REASON, cwd.clone());
                push_job(jobs, j);
            }
        } else if !files.is_empty() {
            let reason = "Rust sources changed (no Cargo.toml)";
            jobs.push(with_files(
                "rustfmt",
                "rustfmt",
                &["--check"],
                files,
                reason,
            ));
        }
    }
}
