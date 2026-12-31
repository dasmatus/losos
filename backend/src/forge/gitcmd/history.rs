//! Reading refs, commits, diffs and the lines of files.

use super::{Git, Ref};
use losos_forge_core::git::{Ancestry, Commit, DiffPart, FileDiff, Grep};
use std::path::Path;

impl Git {
    /// Every branch and tag, with what each points at.
    pub(crate) fn refs(&self, path: &Path) -> anyhow::Result<Vec<Ref>> {
        Ok(Ref::parse_list(&self.run(path, &Ref::list_args())?))
    }

    /// The commit a branch (`refs/heads/<branch>`) or an object id names.
    pub(crate) fn commit_of(&self, repo: &Path, rev: &str) -> anyhow::Result<Option<String>> {
        let (code, out, _) = self.run_status(repo, &Commit::resolve_args(rev))?;
        Ok((code == 0).then(|| out.trim().to_string()))
    }

    /// The one commit whose id starts with `start`.
    pub(crate) fn commit_starting(
        &self,
        repo: &Path,
        start: &str,
    ) -> anyhow::Result<Option<String>> {
        let (code, out, _) = self.run_status(repo, &Commit::starting_args(start))?;
        let found = out.trim();
        Ok((code == 0 && found.starts_with(start)).then(|| found.to_string()))
    }

    /// The first parent of `commit`, a whole id: what a merge stands on.
    pub(crate) fn parent_of(&self, repo: &Path, commit: &str) -> anyhow::Result<Option<String>> {
        let Some(args) = Commit::parent_args(commit) else {
            return Ok(None);
        };
        let (code, out, _) = self.run_status(repo, &args)?;
        Ok((code == 0).then(|| out.trim().to_string()))
    }

    /// Every parent of `commit`, a whole id; none for a first commit.
    pub(crate) fn parents_of(&self, repo: &Path, commit: &str) -> anyhow::Result<Vec<String>> {
        let out = self.run(repo, &Commit::parents_args(commit))?;
        Ok(out.lines().map(str::to_string).collect())
    }

    /// The tree of files `commit`, a whole id, holds.
    pub(crate) fn tree_of(&self, repo: &Path, commit: &str) -> anyhow::Result<String> {
        let out = self.run(repo, &Commit::tree_args(commit))?;
        Ok(out.trim().to_string())
    }

    pub(crate) fn merge_base(
        &self,
        repo: &Path,
        one: &str,
        other: &str,
    ) -> anyhow::Result<Option<String>> {
        let (code, out, err) = self.run_status(repo, &Ancestry::base_args(one, other))?;
        Ancestry::parse_base(code, &out, &err).map_err(anyhow::Error::msg)
    }

    /// Whether `old` is `new` or one of its ancestors.
    pub(crate) fn is_ancestor(&self, repo: &Path, old: &str, new: &str) -> anyhow::Result<bool> {
        let (code, _, err) = self.run_status(repo, &Ancestry::is_ancestor_args(old, new))?;
        Ancestry::parse_is_ancestor(code, &err).map_err(anyhow::Error::msg)
    }

    /// Commits newest first: those of `to` that `from` lacks, or with no
    /// `from` all of `to`'s, at most `limit`.
    pub(crate) fn log(
        &self,
        repo: &Path,
        from: Option<&str>,
        to: &str,
        limit: usize,
    ) -> anyhow::Result<Vec<Commit>> {
        let out = self.run(repo, &Commit::log_args(from, to, limit))?;
        Ok(Commit::parse_log(&out))
    }

    /// The commits of `to` that touched `path`, newest first, at most
    /// `limit`; renames followed.
    pub(crate) fn changes(
        &self,
        repo: &Path,
        to: &str,
        path: &str,
        limit: usize,
    ) -> anyhow::Result<Vec<Commit>> {
        let out = self.run(repo, &Commit::path_log_args(to, path, limit))?;
        Ok(Commit::parse_log(&out))
    }

    /// How many commits each side has that the other lacks: (ahead, behind)
    /// of `head` against `base`.
    pub(crate) fn ahead_behind(
        &self,
        repo: &Path,
        base: &str,
        head: &str,
    ) -> anyhow::Result<(i64, i64)> {
        let out = self.run(repo, &Commit::count_args(base, head))?;
        Ok(Commit::parse_counts(&out))
    }

    /// Every file that differs between two commits, with its patch.
    pub(crate) fn diff(&self, repo: &Path, from: &str, to: &str) -> anyhow::Result<Vec<FileDiff>> {
        let names = self.run(repo, &DiffPart::Names.args(from, to))?;
        let counts = self.run(repo, &DiffPart::Counts.args(from, to))?;
        let patch = self.run(repo, &DiffPart::Patch.args(from, to))?;
        Ok(FileDiff::from_git(&names, &counts, &patch))
    }

    /// How many files differ between two commits; a renamed one is one.
    pub(crate) fn changed_count(&self, repo: &Path, from: &str, to: &str) -> anyhow::Result<usize> {
        let names = self.run(repo, &DiffPart::Names.args(from, to))?;
        Ok(FileDiff::from_git(&names, "", "").len())
    }

    /// The files that differ between two commits; a renamed one is there
    /// under both of its names.
    pub(crate) fn changed_paths(
        &self,
        repo: &Path,
        from: &str,
        to: &str,
    ) -> anyhow::Result<Vec<String>> {
        let names = self.run(repo, &DiffPart::Names.args(from, to))?;
        let mut paths = Vec::new();
        for file in FileDiff::from_git(&names, "", "") {
            if file.status() == "renamed" {
                paths.extend(file.old_path().clone());
            }
            paths.push(file.path().clone());
        }
        Ok(paths)
    }

    /// Lines of `commit` holding `needle`, any case, as plain text (no
    /// pattern), in the files `pathspec` names: `(path, line, text)`, at
    /// most `per_file` from each file.
    pub(crate) fn grep(
        &self,
        repo: &Path,
        commit: &str,
        needle: &str,
        pathspec: &str,
        per_file: usize,
    ) -> anyhow::Result<Vec<(String, usize, String)>> {
        let grep = Grep::build()
            .commit(commit)
            .needle(needle)
            .pathspec(pathspec)
            .per_file(per_file)
            .done();
        let (code, out, err) = self.run_status(repo, &grep.args())?;
        grep.parse(code, &out, &err).map_err(anyhow::Error::msg)
    }
}
