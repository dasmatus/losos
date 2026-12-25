//! Check detection: the jobs a change set calls for.

use std::collections::BTreeSet;

use speedrun_core::check::RepoSignals;
use tear_pbt::prelude::*;

pub(crate) enum Changed {}

impl Changed {
    pub(crate) fn all() -> [(&'static str, &'static [&'static str]); 5] {
        [
            ("src/main.rs", &["rust-test", "rust-clippy", "rust-fmt"]),
            ("app/x.py", &["python-pytest", "python-ruff"]),
            ("web/a.ts", &["js-test", "js-lint"]),
            ("main.go", &["go-test", "go-vet"]),
            ("notes.md", &[]),
        ]
    }
}

#[tear_pbt::test]
fn check_runs_exactly_the_jobs_the_changed_files_need() {
    property(
        gens::vec(gens::usize_range(0..=Changed::all().len() - 1), 0..=6),
        |cx, picks| {
            let signals = RepoSignals::default()
                .with_manifests(
                    ["Cargo.toml", "pyproject.toml", "package.json", "go.mod"]
                        .into_iter()
                        .map(String::from)
                        .collect(),
                )
                .with_scripts(
                    ["pytest", "ruff", "test", "lint"]
                        .into_iter()
                        .map(String::from)
                        .collect(),
                )
                .with_package_manager(Some("npm".into()))
                .with_has_tests(true);
            let changed: Vec<String> = picks
                .iter()
                .map(|&p| Changed::all()[p].0.to_string())
                .collect();
            let got: Vec<String> = signals
                .detect(&changed)
                .into_iter()
                .map(|j| j.id().clone())
                .collect();
            let unique: BTreeSet<&String> = got.iter().collect();
            prop_assert_eq!(unique.len(), got.len(), "a job twice: {got:?}");
            let want: BTreeSet<String> = picks
                .iter()
                .flat_map(|&p| {
                    Changed::all()[p]
                        .1
                        .iter()
                        .map(std::string::ToString::to_string)
                })
                .collect();
            cx.collect(format!("{} job(s)", want.len()));
            prop_assert_eq!(got.into_iter().collect::<BTreeSet<_>>(), want);
        },
    )
    .example(vec![0])
    .example(vec![])
    .check();
}

#[tear_pbt::test]
fn bun_with_a_typecheck_script_typechecks_with_bun() {
    property(gens::usize_range(0..=3), |_cx, extra| {
        let signals = RepoSignals::default()
            .with_manifests(["package.json".to_string()].into_iter().collect())
            .with_scripts(
                ["test", "lint", "typecheck"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
            )
            .with_package_manager(Some("bun".into()))
            .with_has_tests(true);
        let mut changed = vec!["web/a.ts".to_string()];
        changed.extend((0..extra).map(|n| format!("web/b{n}.tsx")));
        let jobs = signals.detect(&changed);
        prop_assert!(jobs
            .iter()
            .any(|j| *j.id() == "js-typecheck" && *j.program() == "bun"));
    })
    .check();
}

pub(crate) enum Packages {}

impl Packages {
    pub(crate) fn all() -> [&'static str; 3] {
        ["backend", "tools/x", ""]
    }
}

#[tear_pbt::test]
fn rust_jobs_run_in_the_package_each_change_belongs_to() {
    property(
        gens::btree_set(gens::usize_range(0..=Packages::all().len() - 1), 0..=3),
        |_cx, changed_pkgs| {
            let signals = RepoSignals::default().with_manifests(
                ["backend/Cargo.toml", "tools/x/Cargo.toml", "Cargo.toml"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
            );
            let mut changed: Vec<String> = changed_pkgs
                .iter()
                .map(|&p| match Packages::all()[p] {
                    "" => "src/lib.rs".to_string(),
                    pkg => format!("{pkg}/src/lib.rs"),
                })
                .collect();
            changed.push("README.md".into());
            let jobs = signals.detect(&changed);
            prop_assert_eq!(jobs.len(), 3 * changed_pkgs.len());
            for &p in &changed_pkgs {
                let cwd = match Packages::all()[p] {
                    "" => None,
                    pkg => Some(pkg.to_string()),
                };
                prop_assert_eq!(jobs.iter().filter(|j| *j.cwd() == cwd).count(), 3);
            }
        },
    )
    .check();
}
