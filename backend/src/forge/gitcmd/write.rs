//! Writing commits and moving branches, without a worktree.

use super::{FileChange, Git, Signature};
use losos_forge_core::git::{Commit, MergeTree, Ref};
use std::path::Path;

impl Git {
    /// The tree a merge of `theirs` into `ours` would have, and the files
    /// it could not merge (`git merge-tree --write-tree`, no worktree).
    pub(crate) fn merge_tree(
        &self,
        repo: &Path,
        ours: &str,
        theirs: &str,
    ) -> anyhow::Result<MergeTree> {
        let (code, out, err) = self.run_status(repo, &MergeTree::args(ours, theirs))?;
        MergeTree::parse(code, &out, &err).map_err(anyhow::Error::msg)
    }

    /// A commit of `tree` on `parents`, written by `who` now.
    pub(crate) fn commit_tree(
        &self,
        repo: &Path,
        tree: &str,
        parents: &[&str],
        message: &str,
        who: &Signature,
    ) -> anyhow::Result<String> {
        Ok(self
            .run_with_input(
                repo,
                &Commit::write_args(tree, parents),
                &who.environment(),
                Commit::message(message).as_bytes(),
            )?
            .trim()
            .to_string())
    }

    /// The tree with no file in it, which a first commit's changes are
    /// against.
    pub(crate) fn empty_tree(&self, repo: &Path) -> anyhow::Result<String> {
        let made = self.run_with_input(repo, &["mktree"], &[], b"")?;
        Ok(made.trim().to_string())
    }

    /// Move `refs/heads/<branch>` from `old` to `new`, refused when the
    /// branch moved in between.
    pub(crate) fn move_branch(
        &self,
        repo: &Path,
        branch: &str,
        new: &str,
        old: &str,
    ) -> anyhow::Result<()> {
        self.run(repo, &Ref::move_args(branch, new, old))
            .map(|_| ())
    }

    pub(crate) fn delete_branch(&self, repo: &Path, branch: &str, old: &str) -> anyhow::Result<()> {
        self.run(repo, &Ref::delete_args(branch, old)).map(|_| ())
    }

    /// Keep `bytes` in the repository, and say under which id.
    pub(super) fn write_blob(&self, repo: &Path, bytes: &[u8]) -> anyhow::Result<String> {
        Ok(self
            .run_with_input(repo, &["hash-object", "-w", "--stdin"], &[], bytes)?
            .trim()
            .to_string())
    }

    /// A commit on `branch` that makes `change`, on top of `parent` (`None`
    /// for a first commit). The branch moves only if it is still at `parent`, so two people
    /// saving at once cannot lose either's words: the second gets an error.
    pub(crate) fn write_file(
        &self,
        repo: &Path,
        branch: &str,
        parent: Option<&str>,
        change: &FileChange<'_>,
        who: &Signature,
    ) -> anyhow::Result<String> {
        // A scratch index of its own, so nothing else's is touched.
        let scratch = tempfile::Builder::new().prefix("index-").tempdir_in(repo)?;
        let index = scratch.path().join("index");
        let index = index.to_string_lossy().into_owned();
        let env = [("GIT_INDEX_FILE", index.as_str())];
        self.run_with_input(repo, &FileChange::read_args(parent), &env, b"")?;
        if let Some(bytes) = change.bytes() {
            let blob = self.write_blob(repo, bytes)?;
            self.run_with_input(repo, &change.stage_args(&blob), &env, b"")?;
        } else {
            self.run_with_input(
                repo,
                &["update-index", "--index-info"],
                &env,
                change.drop_line().as_bytes(),
            )?;
        }
        let tree = self
            .run_with_input(repo, &["write-tree"], &env, b"")?
            .trim()
            .to_string();
        let parents: Vec<&str> = parent.into_iter().collect();
        let commit = self.commit_tree(repo, &tree, &parents, change.message(), who)?;
        self.move_branch(repo, branch, &commit, parent.unwrap_or(""))?;
        Ok(commit)
    }
}
