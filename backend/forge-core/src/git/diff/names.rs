//! `git diff --name-status -z`.

use super::FileDiff;
use alloc::string::ToString;
use alloc::vec::Vec;

impl FileDiff {
    fn status_word(code: &str) -> &'static str {
        match code.chars().next() {
            Some('A') => "added",
            Some('D') => "deleted",
            Some('R') => "renamed",
            Some('C') => "copied",
            Some('T') => "changed",
            _ => "modified",
        }
    }

    /// A status, then one path, or two for a rename or a copy.
    pub(super) fn parse_names(out: &str) -> Vec<FileDiff> {
        let mut fields = out.split('\0').filter(|field| !field.is_empty());
        let mut files = Vec::new();
        while let Some(code) = fields.next() {
            let status = Self::status_word(code);
            let (old_path, path) = if matches!(status, "renamed" | "copied") {
                let old = fields.next().unwrap_or_default().to_string();
                (Some(old), fields.next().unwrap_or_default().to_string())
            } else {
                (None, fields.next().unwrap_or_default().to_string())
            };
            files.push(FileDiff {
                path,
                old_path,
                status,
                additions: 0,
                deletions: 0,
                binary: false,
                patch: None,
                too_large: false,
                same_content: false,
                mode_change: None,
            });
        }
        files
    }
}
