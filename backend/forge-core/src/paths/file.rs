//! A folder and a file of a commit, as the pages get them.

use crate::git::TreeEntry;
use alloc::string::String;
use base64::Engine;
use serde_json::{json, Value};

/// One entry of a commit's tree, as git listed it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeRow<'a> {
    pub name: &'a str,
    pub path: &'a str,
    /// `tree`, `blob`, `link` or `commit` (a submodule).
    pub kind: &'a str,
    pub oid: &'a str,
    pub size: Option<i64>,
}

impl<'a> From<&'a TreeEntry> for TreeRow<'a> {
    fn from(entry: &'a TreeEntry) -> TreeRow<'a> {
        TreeRow {
            name: &entry.name,
            path: &entry.path,
            kind: entry.kind,
            oid: &entry.oid,
            size: entry.size,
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
mod tests {
    use super::*;

    fn row(kind: &'static str) -> TreeRow<'static> {
        TreeRow {
            name: "a",
            path: "src/a",
            kind,
            oid: "abc",
            size: Some(3),
        }
    }

    #[test]
    fn one_entry_at_its_own_path_is_a_file() {
        assert!(TreeRow::is_file_at(&[row("blob")], "src/a"));
        assert!(!TreeRow::is_file_at(&[row("tree")], "src/a"));
        assert!(!TreeRow::is_file_at(&[row("blob")], "src"));
        assert!(!TreeRow::is_file_at(&[row("blob"), row("blob")], "src/a"));
        assert!(!TreeRow::is_file_at(&[], ""));
    }

    #[test]
    fn a_folder_lists_what_each_entry_is() {
        let rows = ["tree", "blob", "link", "commit"].map(row);
        let shown = TreeRow::folder(&rows, Some("c1"), "src");
        let kinds: alloc::vec::Vec<_> = (0..4)
            .map(|i| shown["entries"][i]["type"].clone())
            .collect();
        assert_eq!(kinds, ["dir", "file", "symlink", "submodule"]);
        assert_eq!(
            TreeRow::folder(&[], None, ""),
            json!({ "type": "dir", "path": "", "commit": null, "entries": [] })
        );
    }

    #[test]
    fn a_file_is_text_or_a_whole_small_binary() {
        let text = row("blob").file("c1", b"hey", 3);
        assert_eq!(
            (&text["text"], &text["content"]),
            (&json!("hey"), &Value::Null)
        );
        assert_eq!(text["truncated"], false);
        let binary = row("blob").file("c1", &[0, 1], 2);
        assert_eq!(binary["text"], Value::Null);
        assert_eq!(binary["content"], "AAE=");
        let cut = row("link").file("c1", &[0, 1], 9);
        assert_eq!(
            (&cut["type"], &cut["truncated"]),
            (&json!("symlink"), &json!(true))
        );
        assert_eq!(cut["content"], Value::Null);
        assert_eq!(row("blob").file("c1", &[0xff], 1)["binary"], true);
    }
}
