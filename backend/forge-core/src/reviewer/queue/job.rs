//! One review in the queue.

use alloc::string::String;

use serde::Serialize;

/// Why a review was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Reason {
    /// The pull request was opened or reopened: the whole of it.
    Opened,
    /// New commits: what they changed, when the old head is still in the
    /// branch's history.
    Pushed,
    /// Someone asked the reviewer again: the whole of it.
    Requested,
}

impl Reason {
    /// The word the queue keeps.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Reason::Opened => "opened",
            Reason::Pushed => "pushed",
            Reason::Requested => "requested",
        }
    }

    /// The queue's word read back; one it does not know is `Opened`.
    #[must_use]
    pub fn parse(word: &str) -> Reason {
        match word {
            "pushed" => Reason::Pushed,
            "requested" => Reason::Requested,
            _ => Reason::Opened,
        }
    }
}

/// Where a review is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
    Queued,
    Reviewing,
    Done,
    Failed,
    /// A newer push or a closed pull request made it pointless.
    Superseded,
}

impl JobState {
    /// The queue's word read back; one it does not know is `Queued`.
    #[must_use]
    pub fn parse(word: &str) -> JobState {
        match word {
            "reviewing" => JobState::Reviewing,
            "done" => JobState::Done,
            "failed" => JobState::Failed,
            "superseded" => JobState::Superseded,
            _ => JobState::Queued,
        }
    }
}

/// One review in the queue, with how far it got.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get(
        id,
        repo_id,
        issue_id,
        head,
        since,
        files_total,
        files_done,
        comments,
        review_id,
        error,
        started,
        finished
    ),
    copy(reason, state),
    set(state, started),
    edit(state),
    build
)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    id: i64,
    repo_id: i64,
    issue_id: i64,
    head: String,
    since: Option<String>,
    reason: Reason,
    state: JobState,
    files_total: i64,
    files_done: i64,
    comments: i64,
    review_id: Option<i64>,
    error: Option<String>,
    created: String,
    started: Option<String>,
    finished: Option<String>,
}
