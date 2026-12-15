//! Running git itself: the error for a missing git, one command's
//! output, a fresh bare repository and the HEAD of a new export.

use std::process::Command;

use crate::error::{Fail, Result};

pub(crate) trait GitMissing {
    fn git_missing(self) -> Fail;
}

impl GitMissing for std::io::Error {
    fn git_missing(self) -> Fail {
        if self.kind() == std::io::ErrorKind::NotFound {
            Fail::new("speedrun::git-not-found", "git is not on PATH").help(
                "git is only needed for import-git/export-git/push-git; every other speedrun command works without it",
            )
        } else {
            Fail::from(self)
        }
    }
}

pub(crate) trait GitStderr {
    /// git's stderr as the help line of a failure.
    fn stderr_help(&self) -> String;
}

impl GitStderr for [u8] {
    fn stderr_help(&self) -> String {
        String::from_utf8_lossy(self).trim().to_string()
    }
}

pub(crate) trait GitDir {
    fn git_output(&self, args: &[&str]) -> Result<Vec<u8>>;

    /// `git init --bare -q TARGET`, failing under `code`.
    fn init_bare(&self, code: &'static str) -> Result<()>;

    /// Point an unborn HEAD at `branch` once it exists. `git init --bare`
    /// leaves HEAD on `refs/heads/master` (or init.defaultBranch), which
    /// no export writes, so a clone of a fresh export checked nothing out.
    /// A HEAD that already names a commit is the far side's choice and
    /// stays.
    fn adopt_head(&self, branch: &str) -> Result<()>;
}

impl GitDir for std::path::Path {
    fn git_output(&self, args: &[&str]) -> Result<Vec<u8>> {
        let out = Command::new("git")
            .arg("-C")
            .arg(self)
            .args(args)
            .output()
            .map_err(GitMissing::git_missing)?;
        if out.status.success() {
            Ok(out.stdout)
        } else {
            Err(Fail::new(
                "speedrun::git",
                format!("git {} failed", args.first().copied().unwrap_or("?")),
            )
            .help(out.stderr.stderr_help()))
        }
    }

    fn init_bare(&self, code: &'static str) -> Result<()> {
        let out = Command::new("git")
            .args(["init", "--bare", "-q"])
            .arg(self)
            .output()
            .map_err(GitMissing::git_missing)?;
        if out.status.success() {
            Ok(())
        } else {
            Err(
                Fail::new(code, format!("git init --bare {} failed", self.display()))
                    .help(out.stderr.stderr_help()),
            )
        }
    }

    fn adopt_head(&self, branch: &str) -> Result<()> {
        if self
            .git_output(&["rev-parse", "-q", "--verify", "HEAD"])
            .is_ok()
        {
            return Ok(());
        }
        let reference = format!("refs/heads/{branch}");
        if self
            .git_output(&["rev-parse", "-q", "--verify", &reference])
            .is_err()
        {
            return Ok(());
        }
        self.git_output(&["symbolic-ref", "HEAD", &reference])
            .map(|_| ())
    }
}
