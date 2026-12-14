//! `speedrun check`'s planner: which suites and linters the changed files
//! call for. Pure: the CLI gathers the facts ([`RepoSignals`]) and runs jobs.
//! Files: `changed` (the change set), `jobs` (records), `packages` (owning
//! package), and `rust`, `python`, `js`, `go`, `other` (one family each).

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

/// What the detector may know about a worktree, gathered by the CLI.
/// `manifests` are root-relative manifest paths; `scripts` the root
/// package.json scripts (plus Python tool markers); `package_scripts` and
/// `package_managers` are keyed by folder, so each monorepo package checks at home.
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

impl RepoSignals {
    /// The test and lint jobs `changed` calls for, and only those: a language
    /// runs when a file or manifest of it changed, each monorepo package in its
    /// own folder. No changes run nothing, so `check` on a clean tree is free.
    /// The order is fixed (rust, python, js, go, nix, shell, c) to keep keys stable.
    #[must_use]
    pub fn detect(&self, changed: &[String]) -> Vec<CheckJob> {
        if changed.is_empty() {
            return Vec::new();
        }
        let changed = Changed::new(changed);
        let mut jobs: Vec<CheckJob> = Vec::new();
        self.plan_rust(&changed, &mut jobs);
        self.plan_python(&changed, &mut jobs);
        self.plan_js(&changed, &mut jobs);
        self.plan_go(&changed, &mut jobs);
        self.plan_other(&changed, &mut jobs);
        jobs
    }
}
