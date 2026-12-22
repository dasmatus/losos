//! Whether the configuration repository is whole, and its repair. A machine
//! stopped while Git writes can leave objects, the branch, `HEAD` or the
//! index at zero length, and `git init` fixes none of them. The repair keeps
//! the files of the configuration and all the history that is still whole.

use super::{git, git_ok, Paths, FOLLOWED_REF, UPSTREAM_REF};
use anyhow::Context;
use std::path::{Path, PathBuf};
use std::time::Duration;

mod emptied;
#[cfg(test)]
mod tests;

use emptied::Emptied;

/// Limits of the repair.
enum Limit {
    /// How many earlier commits are tried before starting over.
    Commits = 50,
    /// Seconds after which an index lock was left by a dead Git: lososd is
    /// the only writer, and nothing it stages takes this long.
    StaleLock = 60,
}

/// The configuration repository, as files on a disk.
pub(super) struct ConfigHealth<'a> {
    paths: &'a Paths,
    git_dir: PathBuf,
}

impl<'a> ConfigHealth<'a> {
    pub(super) fn new(paths: &'a Paths) -> Self {
        let git_dir = paths.config_dir.join(".git");
        Self { paths, git_dir }
    }

    /// Repair the repository if it is damaged; whether it was.
    pub(super) fn heal(&self) -> anyhow::Result<bool> {
        if self.whole()? {
            return Ok(false);
        }
        if !self.salvage()? {
            self.start_over()?;
        }
        Ok(true)
    }

    /// Nothing emptied, no lock left behind, and every object the refs and
    /// the index name is there. A check that is killed (no memory left) or
    /// cannot start says nothing about the repository, so it is an error.
    fn whole(&self) -> anyhow::Result<bool> {
        if self.stale_lock().is_some() || !Emptied::under(&self.git_dir)?.is_empty() {
            return Ok(false);
        }
        self.connected()
    }

    /// `git fsck` over what is reachable, without unpacking file contents.
    fn connected(&self) -> anyhow::Result<bool> {
        let fsck = ["fsck", "--connectivity-only", "--no-dangling"];
        let out = git(self.paths, false, &fsck)?;
        out.status
            .code()
            .map(|code| code == 0)
            .context("git fsck was stopped before it finished")
    }

    fn stale_lock(&self) -> Option<PathBuf> {
        let lock = self.git_dir.join("index.lock");
        let age = lock.metadata().ok()?.modified().ok()?.elapsed().ok()?;
        (age > Duration::from_secs(Limit::StaleLock as u64)).then_some(lock)
    }

    /// Clear what was lost and move the branch to the newest commit that is
    /// whole. `false` when there is none, or when the marks of the published
    /// tree went with it: without them every later update would be refused.
    fn salvage(&self) -> anyhow::Result<bool> {
        let marked = self.git_dir.join("refs/losos").exists();
        let commits = self.earlier_commits();
        Emptied::under(&self.git_dir)?.remove()?;
        // The index is rebuilt from the files; the log names lost commits.
        for file in ["index", "index.lock"] {
            let _ = std::fs::remove_file(self.git_dir.join(file));
        }
        let _ = std::fs::remove_dir_all(self.git_dir.join("logs"));
        if !git(self.paths, false, &["init", "-q"])?.status.success() {
            return Ok(false);
        }
        for mark in [UPSTREAM_REF, FOLLOWED_REF] {
            if marked && super::git_ref(self.paths, mark)?.is_none() {
                return Ok(false);
            }
        }
        for commit in commits {
            if self.settle_on(&commit)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The commit the branch names, then those its log names, newest first.
    fn earlier_commits(&self) -> Vec<String> {
        let head = super::git_ref(self.paths, "HEAD").ok().flatten();
        let log = std::fs::read(self.git_dir.join("logs/HEAD")).unwrap_or_default();
        let log = String::from_utf8_lossy(&log).into_owned();
        let logged = log.lines().rev().filter_map(|l| l.split(' ').nth(1));
        head.into_iter()
            .chain(logged.map(str::to_string))
            .take(Limit::Commits as usize)
            .collect()
    }

    /// Point the branch at `commit`, put back the files the box lost, and
    /// stage the rest, which writes lost objects again. Whether all is whole.
    fn settle_on(&self, commit: &str) -> anyhow::Result<bool> {
        // With a log, moving off a lost commit would name that commit again.
        let no_log = "core.logAllRefUpdates=false";
        let steps: [&[&str]; 2] = [
            &["-c", no_log, "update-ref", "HEAD", commit],
            &["read-tree", "HEAD"],
        ];
        for step in steps {
            if !git(self.paths, false, step)?.status.success() {
                return Ok(false);
            }
        }
        self.put_back_emptied_files()?;
        Ok(git(self.paths, false, &["add", "-A"])?.status.success() && self.connected()?)
    }

    /// Files of the configuration that are empty on the disk and were not
    /// in the last commit come back from it.
    fn put_back_emptied_files(&self) -> anyhow::Result<()> {
        let tree = git_ok(self.paths, false, &["ls-tree", "-r", "-l", "-z", "HEAD"])?;
        for entry in tree.split('\0') {
            let Some((meta, file)) = entry.split_once('\t') else {
                continue;
            };
            let had = meta
                .split_whitespace()
                .last()
                .is_some_and(|size| size != "0");
            if had && Self::is_empty_file(&self.paths.config_dir.join(file)) {
                // A lost object cannot be put back; the file stays as it is.
                git(self.paths, false, &["checkout", "-q", "HEAD", "--", file])?;
            }
        }
        Ok(())
    }

    fn is_empty_file(path: &Path) -> bool {
        path.symlink_metadata()
            .is_ok_and(|meta| meta.is_file() && meta.len() == 0)
    }

    /// A fresh repository around the files as they are. The history is new;
    /// a copy on LosOS Repos with the old one reports diverged.
    fn start_over(&self) -> anyhow::Result<()> {
        if self.git_dir.exists() {
            std::fs::remove_dir_all(&self.git_dir)
                .with_context(|| format!("clearing {}", self.git_dir.display()))?;
        }
        git_ok(self.paths, false, &["init", "-q"])?;
        Ok(())
    }

    /// Have the files a merge just wrote on the disk before anything reads
    /// the commit as done: Git syncs its own files, never the work tree.
    pub(super) fn settle_files(&self) {
        let synced = std::fs::File::open(&self.paths.config_dir)
            .and_then(|dir| rustix::fs::syncfs(&dir).map_err(Into::into));
        if let Err(e) = synced {
            tracing::warn!(error = %e, "the configuration was not flushed to the disk");
        }
    }
}
