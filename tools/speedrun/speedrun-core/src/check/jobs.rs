//! Building job records and adding them without duplicates.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use super::CheckJob;

/// Add `j` unless the same command already runs in the same place.
pub(crate) fn push_job(jobs: &mut Vec<CheckJob>, j: CheckJob) {
    if !jobs
        .iter()
        .any(|o| o.program == j.program && o.args == j.args && o.cwd == j.cwd)
    {
        jobs.push(j);
    }
}

/// A job at the tree root.
pub(crate) fn job(id: &str, program: &str, args: &[&str], reason: &str) -> CheckJob {
    job_in(id.to_string(), program, args, reason, None)
}

/// A job in `cwd` (`None` is the root).
pub(crate) fn job_in(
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
pub(crate) fn with_files(
    id: &str,
    program: &str,
    first: &[&str],
    files: &[String],
    reason: &str,
) -> CheckJob {
    let mut j = job(id, program, first, reason);
    j.args.extend(files.iter().cloned());
    j
}

/// `base` for the root package, `base:dir` for one in `dir`.
pub(crate) fn scoped_id(base: &str, dir: &str) -> String {
    if dir.is_empty() {
        base.to_string()
    } else {
        alloc::format!("{base}:{dir}")
    }
}
