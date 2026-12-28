//! The message of the commit a merge writes.

use crate::git::Commit;
use crate::records::Issue;
use alloc::format;
use alloc::string::{String, ToString};

/// The pull request merged, and the message asked for, if one was.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get(asked), new)]
pub struct MergeMessage<'a> {
    pull: &'a Issue,
    asked: Option<&'a str>,
}

impl MergeMessage<'_> {
    /// A merge commit's: the one asked for, else GitHub's words.
    #[must_use]
    pub fn merge(&self, head_branch: &str) -> String {
        self.asked.map_or_else(
            || {
                format!(
                    "Merge pull request #{} from {head_branch}\n\n{}",
                    self.pull.number(),
                    self.pull.title()
                )
            },
            ToString::to_string,
        )
    }

    /// The squash commit's: the one asked for, else the title and every
    /// commit's subject, oldest first (`commits` is newest first).
    #[must_use]
    pub fn squash(&self, commits: &[Commit]) -> String {
        let title = format!("{} (#{})", self.pull.title(), self.pull.number());
        match self.asked {
            Some(asked) if asked.trim().is_empty() => title,
            Some(asked) => asked.to_string(),
            None if commits.is_empty() => title,
            None => {
                let mut text = title;
                text.push_str("\n\n");
                for commit in commits.iter().rev() {
                    text.push_str("* ");
                    text.push_str(commit.subject());
                    text.push('\n');
                }
                text
            }
        }
    }
}
