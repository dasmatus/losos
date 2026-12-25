//! How far the review of a pull request is, as its page reads it.

use serde_json::{json, Value};

use super::{Job, JobState};

/// The latest review of a pull request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PullReview<'a> {
    /// The repository asked for reviews.
    pub enabled: bool,
    /// The box has a code model and LosOS Reviewer is on.
    pub available: bool,
    pub job: Option<&'a Job>,
    /// How many reviews wait before this one.
    pub ahead: i64,
}

impl PullReview<'_> {
    /// One word for where the review is.
    fn state(&self) -> &'static str {
        match (self.job, self.enabled, self.available) {
            (_, _, false) => "unavailable",
            (None, false, _) => "off",
            (None, true, _) => "idle",
            (Some(job), _, _) => match job.state {
                JobState::Queued => "queued",
                JobState::Reviewing => "reviewing",
                JobState::Done => "done",
                JobState::Failed => "failed",
                JobState::Superseded if self.enabled => "idle",
                JobState::Superseded => "off",
            },
        }
    }

    #[must_use]
    pub fn json(&self) -> Value {
        let job = self.job;
        json!({
            "enabled": self.enabled,
            "available": self.available,
            "state": self.state(),
            "reason": job.map(|j| j.reason),
            "head": job.map(|j| j.head.clone()),
            "filesDone": job.map_or(0, |j| j.files_done),
            "filesTotal": job.map_or(0, |j| j.files_total),
            "comments": job.map_or(0, |j| j.comments),
            "ahead": self.ahead,
            "reviewId": job.and_then(|j| j.review_id),
            "error": job.and_then(|j| j.error.clone()),
            "started": job.and_then(|j| j.started.clone()),
            "finished": job.and_then(|j| j.finished.clone()),
        })
    }
}
