//! Every call to `git` the server makes, in one place.
//!
//! Each command runs with the same environment: no system or user
//! configuration of the box leaks in (`GIT_CONFIG_NOSYSTEM`, `HOME` is the
//! state directory), git never asks a question on a terminal, and messages
//! are in English so the few that are read back parse. Arguments that came
//! from a request are names that passed [`losos_forge_core::Names`] or object
//! ids, and go after the options, so none of them can be read as an option.
//! The arguments and what git's answers mean are [`losos_forge_core::git`].

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod bundle;
mod history;
mod hooks;
mod setup;
mod tree;
mod write;

pub use losos_forge_core::git::{
    Commit, FileChange, FileDiff, MergeTree, Ref, Signature, TreeEntry,
};
use losos_forge_core::git::{Environment, Repository};

#[derive(Debug, Clone)]
pub struct Git {
    bin: PathBuf,
    /// `HOME` for git: the state directory.
    home: PathBuf,
    /// `core.hooksPath` for every git run here: the speedrun mirror's
    /// hook ([`super::store`]).
    hooks: Option<PathBuf>,
}

impl Git {
    pub fn new(bin: impl Into<PathBuf>, home: impl Into<PathBuf>) -> Git {
        Git {
            bin: bin.into(),
            home: home.into(),
            hooks: None,
        }
    }

    /// Run every git with `core.hooksPath` set to `hooks`.
    pub(crate) fn with_hooks(mut self, hooks: Option<PathBuf>) -> Git {
        self.hooks = hooks;
        self
    }

    /// `git` with the server's environment, not yet pointed at a repository.
    pub(crate) fn command(&self) -> Command {
        let mut command = Command::new(&self.bin);
        command
            .env_clear()
            .envs(self.environment(self.hooks.as_deref()).pairs());
        command
    }

    /// The same environment for a [`tokio::process::Command`], without
    /// the hook: these are git's protocol and reads, and the transport
    /// hands a push to the speedrun store itself, off the push's path
    /// (`super::store::Stores::import_later`).
    pub(crate) fn async_command(&self) -> tokio::process::Command {
        let mut command = tokio::process::Command::new(&self.bin);
        command.env_clear().envs(self.environment(None).pairs());
        command
    }

    fn environment(&self, hooks: Option<&Path>) -> Environment {
        Environment::build()
            .home(self.home.display().to_string())
            .path(std::env::var("PATH").unwrap_or_default())
            .hooks(hooks.map(|hooks| hooks.display().to_string()))
            .done()
    }

    /// `git --git-dir=<repo> <args…>`, not yet started.
    fn at(&self, repo: &Path, args: &[impl AsRef<str>]) -> Command {
        let mut command = self.command();
        command
            .arg(Repository::option(&repo.display().to_string()))
            .args(args.iter().map(AsRef::as_ref));
        command
    }

    /// What the git command `name` printed, or an error with its stderr.
    fn printed(name: &str, out: &Output) -> anyhow::Result<String> {
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            anyhow::bail!(Repository::failure(name, &stderr));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// `git --git-dir=<repo> <args…>`, its stdout, or an error with stderr.
    pub(crate) fn run(&self, repo: &Path, args: &[impl AsRef<str>]) -> anyhow::Result<String> {
        let out = self.at(repo, args).stdin(Stdio::null()).output()?;
        Self::printed(args.first().map_or("", AsRef::as_ref), &out)
    }

    /// Like [`Git::run`], with `input` on stdin.
    pub(crate) fn run_with_input(
        &self,
        repo: &Path,
        args: &[impl AsRef<str>],
        env: &[(&str, &str)],
        input: &[u8],
    ) -> anyhow::Result<String> {
        use std::io::Write;
        let mut child = self
            .at(repo, args)
            .envs(env.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        child
            .stdin
            .take()
            .ok_or_else(|| anyhow::anyhow!("no stdin for git"))?
            .write_all(input)?;
        let out = child.wait_with_output()?;
        Self::printed(args.first().map_or("", AsRef::as_ref), &out)
    }

    /// `git --git-dir=<repo> <args…>`: the exit code, stdout and stderr,
    /// for the commands whose exit code is an answer.
    fn run_status(
        &self,
        repo: &Path,
        args: &[impl AsRef<str>],
    ) -> anyhow::Result<(i32, String, String)> {
        let out = self.at(repo, args).stdin(Stdio::null()).output()?;
        Ok((
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        ))
    }
}

#[cfg(test)]
mod tests;
