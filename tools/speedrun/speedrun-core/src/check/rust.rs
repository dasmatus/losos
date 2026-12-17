//! Rust: test, clippy and fmt per Cargo package holding a changed
//! `.rs` file (or a changed Cargo.toml); bare rustfmt outside one.

use alloc::vec::Vec;

use super::changed::Changed;
use super::jobs::{JobList, Reason, ScopedId};
use super::{CheckJob, RepoSignals};

impl RepoSignals {
    pub(crate) fn plan_rust(&self, changed: &Changed<'_>, jobs: &mut Vec<CheckJob>) {
        if !changed.any_ext(&["rs"]) && !changed.named("Cargo.toml") {
            return;
        }
        let (dirs, groups) = self.packages(changed, "Cargo.toml", &["rs"]);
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
                    let j = CheckJob::in_dir(
                        base.scoped(&dir),
                        "cargo",
                        args,
                        Reason::RustChanged.text(),
                        cwd.clone(),
                    );
                    jobs.push_unique(j);
                }
            } else if !files.is_empty() {
                let reason = "Rust sources changed (no Cargo.toml)";
                jobs.push(CheckJob::root_with_files(
                    "rustfmt",
                    "rustfmt",
                    &["--check"],
                    files,
                    reason,
                ));
            }
        }
    }
}
