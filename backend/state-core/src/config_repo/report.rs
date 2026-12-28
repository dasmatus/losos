//! What the History pane reads.

use alloc::string::String;
use losos_states::State;
use serde::{Deserialize, Serialize};

/// The branch head of the configuration repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, take(sha), new)]
pub struct Head {
    /// The commit.
    sha: String,
    /// The branch it is the head of.
    branch: String,
}

/// One line of `git log`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct LogEntry {
    /// The commit.
    sha: String,
    /// RFC 3339, the committer date.
    when: String,
    /// The commit message's first line.
    subject: String,
}

/// The outcome of the last sync, kept beside `state.json` so the pane can
/// show it between runs and after a daemon restart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, losos_fields::Fields)]
#[fields(
    get(state, detail, synced_at),
    set(detail, remote_head),
    edit(state, detail),
    with(state, detail),
    take(detail)
)]
#[serde(rename_all = "camelCase")]
pub struct SyncReport {
    /// `ok`, `off`, `pending`, `waiting`, `kept`, `holding`, `refused`,
    /// `diverged`, `unavailable` or `error`.
    state: State,
    /// One sentence for the owner.
    detail: String,
    /// When the sync ran, RFC 3339.
    #[serde(default)]
    synced_at: Option<String>,
    /// The remote branch head the last sync saw, when it saw one.
    #[serde(default)]
    remote_head: Option<String>,
}

impl SyncReport {
    /// A report of a sync that ran at `when`, RFC 3339, and saw no remote
    /// head.
    pub fn new(state: State, detail: impl Into<String>, when: impl Into<String>) -> Self {
        SyncReport {
            state,
            detail: detail.into(),
            synced_at: Some(when.into()),
            remote_head: None,
        }
    }
}
