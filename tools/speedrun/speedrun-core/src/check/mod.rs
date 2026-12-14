//! `speedrun check`'s planner: which test suites and linters the
//! changed files call for. Pure: the CLI gathers the facts
//! ([`RepoSignals`]) and runs the jobs.
//!
//! Files: `changed` describes the change set, `jobs` builds job
//! records, `packages` finds the package each file belongs to, and
//! `rust`, `python`, `js`, `go` and `other` each plan one family.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

mod changed;
mod go;
mod jobs;
mod js;
mod other;
mod packages;
mod python;
mod rust;

use changed::Changed;

/// Everything the detector is allowed to know about a worktree,
/// gathered by the CLI (which may touch the filesystem) and judged
/// here (which may not). `manifests` holds manifest paths relative
/// to the tree root (`Cargo.toml`, `backend/package.json`, …);
/// `scripts` holds the root package.json script names for JS (plus
/// Python tool markers), while `package_scripts` and
/// `package_managers` keep sub-package facts keyed by directory so a
/// monorepo checks each package in its own home.
#[derive(Debug, Default, Clone)]
pub struct RepoSignals {
    pub manifests: BTreeSet<String>,
    pub scripts: BTreeSet<String>,
    pub package_manager: Option<String>,
    pub package_scripts: BTreeMap<String, BTreeSet<String>>,
    pub package_managers: BTreeMap<String, String>,
    pub has_tests: bool,
    pub make_targets: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckJob {
    pub id: String,
    pub program: String,
    pub args: Vec<String>,
    /// Directory (relative to the tree root) to run in; `None` is
    /// the root. Monorepos get one job set per package directory.
    pub cwd: Option<String>,
    /// Why this job exists, echoed at info level and in failure
    /// reports: the changed files that made it relevant.
    pub reason: String,
}

/// Pick the test/lint jobs relevant to `changed`, and only those.
///
/// Relevance is intersection: a language runs only if a changed file
/// belongs to it (or its manifest changed), and in a monorepo only
/// the packages containing changed files run, each in its own
/// directory. An empty change set runs nothing, which is what makes
/// `speedrun check` on a clean tree free. Order is fixed (rust,
/// python, js, go, nix, shell, c) so output and cache keys are
/// stable across runs.
pub fn detect(signals: &RepoSignals, changed: &[String]) -> Vec<CheckJob> {
    if changed.is_empty() {
        return Vec::new();
    }
    let changed = Changed::new(changed);
    let mut jobs: Vec<CheckJob> = Vec::new();
    rust::plan(signals, &changed, &mut jobs);
    python::plan(signals, &changed, &mut jobs);
    js::plan(signals, &changed, &mut jobs);
    go::plan(signals, &changed, &mut jobs);
    other::plan(signals, &changed, &mut jobs);
    jobs
}
