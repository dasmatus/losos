//! Pull requests, with one sample each test changes.

mod asking;
mod merging;
mod pages;
mod reviewing;

use super::Rights;
use crate::records::{Issue, Permission};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// What the tests start from.
struct Sample;

impl Sample {
    /// Eva's open pull request #7 from `beans` into `main`.
    fn pull() -> Issue {
        Issue {
            id: 1,
            repo_id: 1,
            number: 7,
            poster: "eva".to_string(),
            title: "Water the beans".to_string(),
            body: String::new(),
            closed: false,
            is_pull: true,
            head_branch: Some("beans".to_string()),
            base_branch: Some("main".to_string()),
            merged: false,
            merge_commit: None,
            created: "2026-01-01T00:00:00Z".to_string(),
            updated: "2026-01-01T00:00:00Z".to_string(),
            closed_at: None,
            head_sha: None,
            base_sha: None,
            merged_by: None,
            merged_at: None,
            labels: Vec::new(),
            assignees: Vec::new(),
        }
    }

    fn closed() -> Issue {
        Issue {
            closed: true,
            head_sha: Some("aa".to_string()),
            base_sha: Some("bb".to_string()),
            ..Self::pull()
        }
    }

    fn who(login: &str, permission: Permission) -> Rights<'_> {
        Rights { login, permission }
    }
}
