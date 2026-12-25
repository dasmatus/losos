//! `git diff --numstat -z`.

use super::FileDiff;
use alloc::vec::Vec;

/// Added and deleted lines of one file, `None` where git prints `-` for a
/// binary one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Counts {
    pub(super) added: Option<i64>,
    pub(super) deleted: Option<i64>,
}

impl Counts {
    /// One entry per file. A rename is `<add>\t<del>\t` then the two paths
    /// as fields of their own.
    pub(super) fn parse(out: &str) -> Vec<Counts> {
        let mut fields = out.split('\0');
        let mut counts = Vec::new();
        while let Some(field) = fields.next() {
            if field.is_empty() {
                continue;
            }
            let mut parts = field.splitn(3, '\t');
            let added = parts.next().and_then(|count| count.parse().ok());
            let deleted = parts.next().and_then(|count| count.parse().ok());
            let rest = parts.next().unwrap_or("");
            if rest.is_empty() {
                // A rename: the two paths follow.
                fields.next();
                fields.next();
            }
            counts.push(Counts { added, deleted });
        }
        counts
    }

    pub(super) fn put(self, file: &mut FileDiff) {
        if let (Some(added), Some(deleted)) = (self.added, self.deleted) {
            file.additions = added;
            file.deletions = deleted;
        } else {
            file.binary = true;
        }
    }
}
