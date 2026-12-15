//! Python: pytest when the project has tests, ruff and mypy when the
//! project uses them.

use alloc::vec::Vec;

use super::changed::Changed;
use super::jobs::{JobList, Reason};
use super::{CheckJob, RepoSignals};

impl RepoSignals {
    pub(crate) fn plan_python(&self, changed: &Changed<'_>, jobs: &mut Vec<CheckJob>) {
        if !changed.any_ext(&["py", "pyi"]) && !changed.named("pyproject.toml") {
            return;
        }
        let py = changed.with_ext(&["py", "pyi"]);
        if self.scripts.contains("pytest") || self.has_tests {
            jobs.push_unique(CheckJob::at_root(
                "python-pytest",
                "python3",
                &["-m", "pytest", "-q"],
                Reason::PythonChanged.text(),
            ));
        }
        if self.scripts.contains("ruff") {
            let mut j = CheckJob::root_with_files(
                "python-ruff",
                "ruff",
                &["check"],
                &py,
                Reason::PythonChanged.text(),
            );
            if py.is_empty() {
                j.args.push(".".into());
            }
            jobs.push(j);
        }
        if self.scripts.contains("mypy") && !py.is_empty() {
            jobs.push(CheckJob::root_with_files(
                "python-mypy",
                "python3",
                &["-m", "mypy"],
                &py,
                Reason::PythonChanged.text(),
            ));
        }
    }
}
