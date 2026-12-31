//! Reading the files and folders of a commit.

use super::Git;
use losos_forge_core::git::TreeEntry;
use losos_forge_core::paths::CommitId;
use std::path::Path;
use std::process::Stdio;

impl Git {
    /// The entries of the directory `path` ("" for the top) in `commit`,
    /// folders first; or the one entry when `path` is a file.
    pub(crate) fn ls_tree(
        &self,
        repo: &Path,
        commit: &str,
        path: &str,
    ) -> anyhow::Result<Vec<TreeEntry>> {
        let spec = TreeEntry::spec(commit, path);
        // Is it a folder? Asking for the type first keeps a file's path
        // from being listed as a folder of one.
        let (code, kind, _) = self.run_status(repo, &["cat-file", "-t", &spec])?;
        if code != 0 {
            return Ok(Vec::new());
        }
        if kind.trim() == "tree" {
            let out = self.run(repo, &TreeEntry::list_args(&spec))?;
            return Ok(TreeEntry::parse_list(&out, path));
        }
        if path.is_empty() {
            return Ok(Vec::new());
        }
        let mut entries = self.ls_tree(repo, commit, TreeEntry::folder(path))?;
        entries.retain(|entry| *entry.path() == path);
        Ok(entries)
    }

    /// Every file of a commit, folders walked: `(path, blob id, size)`.
    pub(crate) fn files(
        &self,
        repo: &Path,
        commit: &str,
    ) -> anyhow::Result<Vec<(String, String, i64)>> {
        let out = self.run(repo, &TreeEntry::files_args(commit))?;
        Ok(TreeEntry::parse_files(&out))
    }

    /// The files of a commit that match one of `patterns`, as a `.tar.gz`.
    pub(crate) fn archive(
        &self,
        repo: &Path,
        commit: &str,
        patterns: &[String],
    ) -> anyhow::Result<Vec<u8>> {
        let mut args = vec!["archive", "--format=tar.gz", commit, "--"];
        args.extend(patterns.iter().map(String::as_str));
        let out = self.at(repo, &args).stdin(Stdio::null()).output()?;
        // Asked for its error alone: what it printed is no text.
        if !out.status.success() {
            Self::printed("archive", &out)?;
        }
        Ok(out.stdout)
    }

    /// The first `max` bytes of a blob, and its whole size.
    pub(crate) fn blob(
        &self,
        repo: &Path,
        oid: &str,
        max: usize,
    ) -> anyhow::Result<(Vec<u8>, usize)> {
        if !CommitId::is_full(oid) {
            anyhow::bail!("not an object id");
        }
        let out = self
            .at(repo, &["cat-file", "blob", oid])
            .stdin(Stdio::null())
            .output()?;
        if !out.status.success() {
            anyhow::bail!("git cat-file failed");
        }
        let size = out.stdout.len();
        let mut bytes = out.stdout;
        bytes.truncate(max);
        Ok((bytes, size))
    }
}
