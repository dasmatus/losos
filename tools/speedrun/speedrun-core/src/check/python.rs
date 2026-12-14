//! Python: pytest when the project has tests, ruff and mypy when the
//! project uses them.

use alloc::vec::Vec;

use super::changed::Changed;
use super::jobs::{job, push_job, with_files};
use super::{CheckJob, RepoSignals};

const REASON: &str = "Python sources changed";

pub(crate) fn plan(signals: &RepoSignals, changed: &Changed<'_>, jobs: &mut Vec<CheckJob>) {
    if !changed.any_ext(&["py", "pyi"]) && !changed.named("pyproject.toml") {
        return;
    }
    let py = changed.with_ext(&["py", "pyi"]);
    if signals.scripts.contains("pytest") || signals.has_tests {
        push_job(
            jobs,
            job("python-pytest", "python3", &["-m", "pytest", "-q"], REASON),
        );
    }
    if signals.scripts.contains("ruff") {
        let mut j = with_files("python-ruff", "ruff", &["check"], &py, REASON);
        if py.is_empty() {
            j.args.push(".".into());
        }
        jobs.push(j);
    }
    if signals.scripts.contains("mypy") && !py.is_empty() {
        jobs.push(with_files(
            "python-mypy",
            "python3",
            &["-m", "mypy"],
            &py,
            REASON,
        ));
    }
}
