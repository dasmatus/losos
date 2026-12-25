//! The files and folders of a commit.

use super::words::Words;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// One entry of a tree.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, losos_fields::Fields)]
#[fields(get)]
pub struct TreeEntry {
    name: String,
    path: String,
    /// `tree`, `blob`, `link` or `commit` (a submodule).
    kind: &'static str,
    oid: String,
    size: Option<i64>,
}

impl TreeEntry {
    /// What git calls the thing at `path` ("" for the top) in `commit`.
    #[must_use]
    pub fn spec(commit: &str, path: &str) -> String {
        if path.is_empty() {
            format!("{commit}^{{tree}}")
        } else {
            format!("{commit}:{path}")
        }
    }

    /// The folder a file is in, "" for the top.
    #[must_use]
    pub fn folder(path: &str) -> &str {
        path.rsplit_once('/').map_or("", |(folder, _)| folder)
    }

    /// Asks for the entries of one folder, by its [`TreeEntry::spec`].
    #[must_use]
    pub fn list_args(spec: &str) -> Vec<String> {
        Words::of(&["ls-tree", "-z", "--long", spec])
    }

    /// The answer to [`TreeEntry::list_args`] for the folder `prefix`,
    /// folders first.
    #[must_use]
    pub fn parse_list(out: &str, prefix: &str) -> Vec<TreeEntry> {
        let mut entries: Vec<TreeEntry> = out
            .split('\0')
            .filter_map(|record| Self::parse(record, prefix))
            .collect();
        entries.sort_by(|one, other| {
            (one.kind != "tree")
                .cmp(&(other.kind != "tree"))
                .then_with(|| one.name.to_lowercase().cmp(&other.name.to_lowercase()))
        });
        entries
    }

    fn parse(record: &str, prefix: &str) -> Option<TreeEntry> {
        let (meta, name) = record.split_once('\t')?;
        let mut fields = meta.split_whitespace();
        let mode = fields.next()?;
        let kind = fields.next()?;
        let oid = fields.next()?;
        let size = fields.next().and_then(|size| size.parse().ok());
        let kind = match (kind, mode) {
            ("tree", _) => "tree",
            ("commit", _) => "commit",
            ("blob", "120000") => "link",
            _ => "blob",
        };
        Some(TreeEntry {
            name: name.to_string(),
            path: if prefix.is_empty() {
                name.to_string()
            } else {
                format!("{prefix}/{name}")
            },
            kind,
            oid: oid.to_string(),
            size,
        })
    }

    /// Asks for every file of a commit, folders walked.
    #[must_use]
    pub fn files_args(commit: &str) -> Vec<String> {
        Words::of(&["ls-tree", "-r", "-z", "--long", commit])
    }

    /// The answer to [`TreeEntry::files_args`]: `(path, blob id, size)` of
    /// each file, links and submodules left out.
    #[must_use]
    pub fn parse_files(out: &str) -> Vec<(String, String, i64)> {
        out.split('\0')
            .filter_map(|record| {
                let (meta, path) = record.split_once('\t')?;
                let mut fields = meta.split_whitespace();
                let mode = fields.next()?;
                let kind = fields.next()?;
                let oid = fields.next()?;
                let size = fields.next()?.parse().ok()?;
                (kind == "blob" && mode != "120000")
                    .then(|| (path.to_string(), oid.to_string(), size))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
