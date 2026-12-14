//! `speedrun check`: run only the test suites and linters that the
//! changed files need, in parallel — and cache heavily.
//!
//! The cache is shared by every workspace (`.speedrun/cache/`, not
//! per-workspace state) and keyed by exactly what a result depends
//! on: the job's program, args and working directory, the tool's
//! own `--version`, and the blob ids of the changed files relevant
//! to that job's language in that package. A hit replays the stored
//! output instead of re-running the suite. Cargo test/clippy jobs
//! additionally run against a persistent per-package
//! `CARGO_TARGET_DIR` (compiled dependencies survive across runs
//! and workspaces) with `sccache` as `RUSTC_WRAPPER` when present.
//!
//! Files: `signals` and `relevant` decide what runs on which files,
//! `probe` and `key` make the keys, `job` runs the checks, `verify`
//! and `results` keep the green ones, `run` ties it together.

mod job;
mod key;
mod probe;
mod relevant;
mod results;
mod run;
mod signals;
mod verify;

pub use run::run_check;
