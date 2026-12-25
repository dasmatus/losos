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
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: i64,
    pub repo_id: i64,
    pub issue_id: i64,
    pub head: String,
    pub since: Option<String>,
    pub reason: Reason,
    pub state: JobState,
    pub files_total: i64,
    pub files_done: i64,
    pub comments: i64,
    pub review_id: Option<i64>,
    pub error: Option<String>,
    pub created: String,
    pub started: Option<String>,
    pub finished: Option<String>,
}
