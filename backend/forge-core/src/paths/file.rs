//! A folder and a file of a commit, as the pages get them.

use crate::git::TreeEntry;
use alloc::string::String;
use base64::Engine;
use serde_json::{json, Value};

/// One entry of a commit's tree, as git listed it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(oid))]
pub struct TreeRow<'a> {
    name: &'a str,
    path: &'a str,
    /// `tree`, `blob`, `link` or `commit` (a submodule).
    kind: &'a str,
    oid: &'a str,
    size: Option<i64>,
}

impl<'a> From<&'a TreeEntry> for TreeRow<'a> {
    fn from(entry: &'a TreeEntry) -> TreeRow<'a> {
        TreeRow {
            name: entry.name(),
            path: entry.path(),
            kind: entry.kind(),
            oid: entry.oid(),
            size: entry.size(),
        }
    }
}

impl TreeRow<'_> {
    /// The most of one file a page is given, in bytes.
    #[must_use]
    pub fn most_shown() -> usize {
        1024 * 1024
    }

    /// Whether what git listed for `path` is the file at it rather than a
    /// folder's entries.
    #[must_use]
    pub fn is_file_at(rows: &[TreeRow<'_>], path: &str) -> bool {
        !path.is_empty() && matches!(rows, [row] if row.path == path && row.kind != "tree")
    }

    /// The folder at `path`; `commit` is `None` in an empty repository.
    #[must_use]
    pub fn folder(rows: &[TreeRow<'_>], commit: Option<&str>, path: &str) -> Value {
        let entries: Value = rows.iter().map(TreeRow::entry).collect();
        json!({ "type": "dir", "path": path, "commit": commit, "entries": entries })
    }

    fn entry(&self) -> Value {
        let kind = match self.kind {
            "tree" => "dir",
            "blob" => "file",
            "link" => "symlink",
            _ => "submodule",
        };
        json!({
            "name": self.name,
            "path": self.path,
            "type": kind,
            "sha": self.oid,
            "size": self.size,
        })
    }

    fn looks_binary(bytes: &[u8]) -> bool {
        bytes.iter().take(8000).any(|byte| *byte == 0) || core::str::from_utf8(bytes).is_err()
    }

    /// The file itself: `bytes` are its first ones and `size` all of them.
    #[must_use]
    pub fn file(&self, commit: &str, bytes: &[u8], size: usize) -> Value {
        let binary = Self::looks_binary(bytes);
        let truncated = size > bytes.len();
        json!({
            "type": if self.kind == "link" { "symlink" } else { "file" },
            "name": self.name,
            "path": self.path,
            "sha": self.oid,
            "commit": commit,
            "size": size,
            "binary": binary,
            "truncated": truncated,
            "text": if binary { Value::Null } else { json!(String::from_utf8_lossy(bytes)) },
            "content": if binary && !truncated {
                json!(base64::engine::general_purpose::STANDARD.encode(bytes))
            } else {
                Value::Null
            },
        })
    }
}

#[cfg(test)]
mod tests;
