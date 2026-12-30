//! Files of the configuration that a power cut left empty on the disk while
//! `.git` stayed whole: Git syncs its own files, never the work tree. Nix
//! reads an empty module as "syntax error, unexpected end of file".

use super::super::{git, git_ok, git_ref, Paths, UPSTREAM_REF};
use crate::config_repo::Identity;
use std::path::Path;

/// What Git calls a file with nothing in it.
enum Blob {
    Empty,
}

impl Blob {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Empty => "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391",
        }
    }

    fn is_empty(sha: &str) -> bool {
        sha == Self::Empty.as_str()
    }
}

/// One emptied file, and the object that holds what was in it.
struct Lost {
    mode: String,
    blob: String,
    file: String,
}

/// The emptied files whose contents the repository still has.
pub(super) struct LostFiles<'a> {
    paths: &'a Paths,
    lost: Vec<Lost>,
}

impl<'a> LostFiles<'a> {
    /// Every tracked file that is empty on the disk and should not be.
    pub(super) fn find(paths: &'a Paths) -> anyhow::Result<Self> {
        let staged = git_ok(paths, false, &["ls-files", "-s", "-z"])?;
        let mut lost = Vec::new();
        // `<mode> <object> <stage>\t<path>`
        for entry in staged.split('\0') {
            let Some((meta, file)) = entry.split_once('\t') else {
                continue;
            };
            let mut meta = meta.split(' ');
            let (Some(mode), Some(staged)) = (meta.next(), meta.next()) else {
                continue;
            };
            if !Self::is_empty_file(&paths.config_dir.join(file)) {
                continue;
            }
            let blob = if Blob::is_empty(staged) {
                Self::before_the_box_emptied_it(paths, file)?
            } else {
                Some(staged.to_string())
            };
            lost.extend(blob.map(|blob| Lost {
                mode: mode.to_string(),
                blob,
                file: file.to_string(),
            }));
        }
        Ok(Self { paths, lost })
    }

    /// The contents of a file that was committed empty, when lososd made
    /// that commit: it stages what is on the disk and never empties a file.
    /// One the published tree has empty, or a clone emptied, stays empty.
    fn before_the_box_emptied_it(paths: &Paths, file: &str) -> anyhow::Result<Option<String>> {
        let published = git_ref(paths, &format!("{UPSTREAM_REF}:{file}"))?;
        if published.as_deref().is_some_and(Blob::is_empty) {
            return Ok(None);
        }
        let last = git_ok(paths, false, &["log", "-1", "--format=%H %ce", "--", file])?;
        let Some((commit, by)) = last.split_once(' ') else {
            return Ok(None);
        };
        if by != Identity::CommitterEmail.as_str() {
            return Ok(None);
        }
        let before = git_ref(paths, &format!("{commit}^:{file}"))?;
        Ok(before.filter(|blob| !Blob::is_empty(blob)))
    }

    /// Put the contents back; whether any file had lost them. One whose
    /// object is lost too stays as it is.
    pub(super) fn put_back(self) -> anyhow::Result<bool> {
        let found = !self.lost.is_empty();
        for Lost { mode, blob, file } in self.lost {
            tracing::warn!(%file, "a file of the configuration was empty; putting it back");
            if !git(self.paths, false, &["cat-file", "-e", &blob])?
                .status
                .success()
            {
                continue;
            }
            let entry = format!("{mode},{blob},{file}");
            git_ok(self.paths, false, &["update-index", "--cacheinfo", &entry])?;
            git_ok(
                self.paths,
                false,
                &["checkout-index", "-f", "-u", "--", &file],
            )?;
        }
        Ok(found)
    }

    fn is_empty_file(path: &Path) -> bool {
        path.symlink_metadata()
            .is_ok_and(|meta| meta.is_file() && meta.len() == 0)
    }
}
