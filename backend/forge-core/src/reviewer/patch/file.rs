//! The files of a whole `git diff`.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::FileKind;

/// One file of a whole `git diff`.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, set(head))]
pub struct File {
    /// The path in the head; `None` for a deleted file.
    path: Option<String>,
    /// Git said "Binary files ... differ".
    binary: bool,
    /// Its text from the first `@@` on.
    patch: String,
    /// The whole file in the head, when the caller read it.
    head: Option<String>,
}

impl File {
    /// Cut `git diff --no-color` output into its files.
    #[must_use]
    pub fn all(diff: &str) -> Vec<File> {
        let mut out: Vec<File> = Vec::new();
        let mut in_hunks = false;
        for raw in diff.lines() {
            if raw.starts_with("diff --git ") {
                out.push(File {
                    path: None,
                    binary: false,
                    patch: String::new(),
                    head: None,
                });
                in_hunks = false;
                continue;
            }
            let Some(file) = out.last_mut() else {
                continue;
            };
            if !in_hunks {
                if let Some(path) = raw.strip_prefix("+++ ") {
                    file.path = path.strip_prefix("b/").map(str::to_string);
                } else if raw.starts_with("Binary files ") {
                    file.binary = true;
                } else if raw.starts_with("@@ ") {
                    in_hunks = true;
                }
            }
            if in_hunks {
                file.patch.push_str(raw);
                file.patch.push('\n');
            }
        }
        out
    }

    /// The path to read the whole file at, for the languages whose checks
    /// look past the diff's context (a React effect's opening line).
    #[must_use]
    pub fn wants_head(&self) -> Option<&str> {
        self.path
            .as_deref()
            .filter(|path| FileKind::language(path).contains("Script"))
    }
}
