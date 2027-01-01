//! Numbers for merge requests. GitLab counts them apart from issues, so
//! there may be an issue 12 and a merge request 12; here one number means
//! one of them.

use serde::Deserialize;

/// Anything GitLab gives a number.
#[derive(Debug, Clone, Copy, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct Numbered {
    iid: i64,
}

/// What is added to the number of a merge request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Numbers {
    ahead: i64,
}

impl Numbers {
    /// After a project whose newest issue and merge request are these.
    /// Issues keep their numbers. Merge requests keep the digits: with 340
    /// issues, `!12` becomes 1012. Without issues they stay as they are.
    #[must_use]
    pub fn after(last_issue: Option<i64>, last_merge_request: Option<i64>) -> Numbers {
        let (Some(issue), Some(request)) = (last_issue, last_merge_request) else {
            return Numbers::default();
        };
        let mut ahead = 10;
        while ahead <= issue.max(request) {
            ahead *= 10;
        }
        Numbers { ahead }
    }

    #[must_use]
    pub const fn merge_request(self, number: i64) -> i64 {
        self.ahead + number
    }
}

#[cfg(test)]
mod tests;
