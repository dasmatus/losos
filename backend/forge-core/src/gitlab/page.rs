//! The paths of GitLab's API that an import reads.

use crate::import::{Asked, Question, Source};
use alloc::format;
use alloc::string::String;

/// One question about a project. Issues and merge requests go by the
/// numbers people see, `iid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page<'a> {
    /// The newest issue alone.
    LastIssue,
    LastMergeRequest,
    Issues(usize),
    MergeRequests(usize),
    MergeRequest(i64),
    /// What was said on an issue.
    Notes(i64, usize),
    /// What was said on a merge request, and on the lines of its changes.
    Discussions(i64, usize),
    Approvals(i64),
    Statuses(&'a str, usize),
}

impl Asked for Page<'_> {
    fn path(&self, source: &Source) -> String {
        let last = "scope=all&state=all&order_by=created_at&sort=desc&per_page=1";
        let all = "scope=all&state=all&order_by=created_at&sort=asc&with_labels_details=true&per_page=100";
        let rest = match *self {
            Page::LastIssue => format!("issues?{last}"),
            Page::LastMergeRequest => format!("merge_requests?{last}"),
            Page::Issues(page) => format!("issues?{all}&page={page}"),
            Page::MergeRequests(page) => format!("merge_requests?{all}&page={page}"),
            Page::MergeRequest(number) => format!("merge_requests/{number}"),
            Page::Notes(number, page) => {
                format!(
                    "issues/{number}/notes?sort=asc&order_by=created_at&per_page=100&page={page}"
                )
            }
            Page::Discussions(number, page) => {
                format!("merge_requests/{number}/discussions?per_page=100&page={page}")
            }
            Page::Approvals(number) => format!("merge_requests/{number}/approvals"),
            Page::Statuses(commit, page) => {
                format!("repository/commits/{commit}/statuses?per_page=100&page={page}")
            }
        };
        format!("/projects/{}/{rest}", Question::one_part(source.path()))
    }
}

#[cfg(test)]
mod tests;
