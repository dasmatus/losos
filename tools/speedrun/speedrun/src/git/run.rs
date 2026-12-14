//! Running git itself: the error for a missing git, one command's
//! output, a fresh bare repository and the HEAD of a new export.

use std::path::Path;
use std::process::Command;

use crate::error::{Fail, Result};

pub(crate) fn git_missing(e: std::io::Error) -> Fail {
    if e.kind() == std::io::ErrorKind::NotFound {
        Fail::new("speedrun::git-not-found", "git is not on PATH").help(
            "git is only needed for import-git/export-git/push-git; every other speedrun command works without it",
        )
    } else {
        Fail::from(e)
    }
}

/// git's stderr as the help line of a failure.
pub(crate) fn stderr_help(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr).trim().to_string()
}

pub(crate) fn git_output(git_path: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(git_path)
        .args(args)
        .output()
        .map_err(git_missing)?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(Fail::new(
            "speedrun::git",
            format!("git {} failed", args.first().copied().unwrap_or("?")),
        )
        .help(stderr_help(&out.stderr)))
    }
}

/// `git init --bare -q TARGET`, failing under `code`.
pub(crate) fn init_bare(target: &Path, code: &'static str) -> Result<()> {
    let out = Command::new("git")
        .args(["init", "--bare", "-q"])
        .arg(target)
        .output()
        .map_err(git_missing)?;
    if out.status.success() {
        Ok(())
    } else {
        Err(
            Fail::new(code, format!("git init --bare {} failed", target.display()))
                .help(stderr_help(&out.stderr)),
        )
    }
}

/// Point an unborn HEAD at `branch` once it exists. `git init --bare`
/// leaves HEAD on `refs/heads/master` (or init.defaultBranch), which
/// no export writes, so a clone of a fresh export checked nothing out.
/// A HEAD that already names a commit is the far side's choice and
/// stays.
pub(crate) fn adopt_head(git_dir: &Path, branch: &str) -> Result<()> {
    if git_output(git_dir, &["rev-parse", "-q", "--verify", "HEAD"]).is_ok() {
        return Ok(());
    }
    let reference = format!("refs/heads/{branch}");
    if git_output(git_dir, &["rev-parse", "-q", "--verify", &reference]).is_err() {
        return Ok(());
    }
    git_output(git_dir, &["symbolic-ref", "HEAD", &reference]).map(|_| ())
}
