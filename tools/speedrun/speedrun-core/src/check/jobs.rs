//! Building job records and adding them without duplicates.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use super::CheckJob;

/// Adding jobs without running one command twice in one place.
pub(crate) trait JobList {
    /// Add `j` unless the same command already runs in the same place.
    fn push_unique(&mut self, j: CheckJob);
}

impl JobList for Vec<CheckJob> {
    fn push_unique(&mut self, j: CheckJob) {
        if !self
            .iter()
            .any(|o| o.program == j.program && o.args == j.args && o.cwd == j.cwd)
        {
            self.push(j);
        }
    }
}

impl CheckJob {
    /// A job at the tree root.
    pub(crate) fn at_root(id: &str, program: &str, args: &[&str], reason: &str) -> CheckJob {
        Self::in_dir(id.to_string(), program, args, reason, None)
    }

    /// A job in `cwd` (`None` is the root).
    pub(crate) fn in_dir(
        id: String,
        program: &str,
        args: &[&str],
        reason: &str,
        cwd: Option<String>,
    ) -> CheckJob {
        CheckJob {
            id,
            program: program.to_string(),
            args: args.iter().map(ToString::to_string).collect(),
            cwd,
            reason: reason.to_string(),
        }
    }

    /// A root job whose arguments are `first` followed by `files`.
    pub(crate) fn root_with_files(
        id: &str,
        program: &str,
        first: &[&str],
        files: &[String],
        reason: &str,
    ) -> CheckJob {
        let mut j = Self::at_root(id, program, first, reason);
        j.args.extend(files.iter().cloned());
        j
    }
}

/// Job ids scoped to a package directory.
pub(crate) trait ScopedId {
    /// `self` for the root package, `self:dir` for one in `dir`.
    fn scoped(&self, dir: &str) -> String;
}

impl ScopedId for str {
    fn scoped(&self, dir: &str) -> String {
        if dir.is_empty() {
            self.to_string()
        } else {
            alloc::format!("{self}:{dir}")
        }
    }
}

/// Why a language's checks run.
#[derive(Clone, Copy)]
pub(crate) enum Reason {
    PythonChanged,
    RustChanged,
}

impl Reason {
    pub(crate) fn text(self) -> &'static str {
        match self {
            Self::PythonChanged => "Python sources changed",
            Self::RustChanged => "Rust sources changed",
        }
    }
}
