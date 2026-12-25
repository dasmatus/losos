//! Making a repository, cloning one, and its settings.

use super::{Git, Ref, Signature};
use losos_forge_core::git::{Commit, Repository};
use std::path::Path;
use std::process::Stdio;

impl Git {
    /// A new, empty bare repository whose `HEAD` names `branch`.
    pub(crate) fn init_bare(&self, path: &Path, branch: &str) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let out = self
            .command()
            .args(Repository::init_args(branch))
            .arg(path)
            .stdin(Stdio::null())
            .output()?;
        Self::printed("init", &out)?;
        self.configure(path)
    }

    /// Every repository's setup ([`Repository::settings`]).
    pub(crate) fn configure(&self, path: &Path) -> anyhow::Result<()> {
        for (key, value) in Repository::settings() {
            self.run(path, &["config", key, value])?;
        }
        Ok(())
    }

    /// Point `HEAD` at `branch`.
    pub(crate) fn set_head(&self, path: &Path, branch: &str) -> anyhow::Result<()> {
        self.run(path, &Ref::set_head_args(branch)).map(|_| ())
    }

    /// A first commit holding one `README.md` on `branch`, for a repository
    /// made with "add a README".
    pub(crate) fn initial_commit(
        &self,
        path: &Path,
        branch: &str,
        readme: &str,
        who: &Signature,
    ) -> anyhow::Result<String> {
        let blob = self.write_blob(path, readme.as_bytes())?;
        let tree = self
            .run_with_input(
                path,
                &["mktree"],
                &[],
                Repository::readme_tree(&blob).as_bytes(),
            )?
            .trim()
            .to_string();
        let commit = self
            .run_with_input(
                path,
                &Commit::write_args(&tree, &[]),
                &who.environment(),
                b"Initial commit\n",
            )?
            .trim()
            .to_string();
        self.move_branch(path, branch, &commit, "")?;
        Ok(commit)
    }

    /// A bare copy of `from` (a URL or a path) at `to`. This is how a box
    /// takes a project from the network, so it does not pass `--no-local`.
    pub(crate) fn clone_bare_from(&self, from: &str, to: &Path) -> anyhow::Result<()> {
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let out = self
            .command()
            .args(["clone", "--bare", "--quiet"])
            .arg(from)
            .arg(to)
            .stdin(Stdio::null())
            .output()?;
        Self::printed("clone", &out)?;
        self.configure(to)
    }

    /// Point `origin` at `url`, replacing one already there.
    pub(crate) fn set_origin(&self, repo: &Path, url: &str) -> anyhow::Result<()> {
        let _ = self.run(repo, &["remote", "remove", "origin"]);
        self.run(repo, &["remote", "add", "origin", url])
            .map(|_| ())
    }

    /// `git remote get-url origin`, if that remote is there.
    pub(crate) fn origin_url(&self, repo: &Path) -> Option<String> {
        self.run(repo, &["remote", "get-url", "origin"])
            .ok()
            .and_then(|out| Repository::answer(&out))
    }
}
