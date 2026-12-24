//! What the box that sent some jobs is told about them (`/ci/jobs`): where
//! each one is and its log from the offset it asked for, at most
//! [`AnswerRoom::whole`] in one answer.

use std::collections::{HashMap, HashSet};
use std::sync::PoisonError;

use super::{Ci, Job, JobState, JobView};

/// The bytes of logs and outputs one answer may still carry.
struct AnswerRoom(usize);

impl AnswerRoom {
    /// Four full logs. The rest comes with the next question.
    fn whole() -> Self {
        Self(4 * super::MAX_LOG_BYTES)
    }

    /// The part of `log` from `from` that fits, and where it ends.
    fn log(&mut self, log: &str, from: usize) -> (String, usize) {
        let from = log.floor_char_boundary(from);
        let end = log.floor_char_boundary(from.saturating_add(self.0));
        self.0 -= end - from;
        (log[from..end].to_string(), end)
    }

    /// Whether the job's outputs fit too.
    fn outputs(&mut self, job: &Job) -> bool {
        let size = job.outputs.as_ref().map_or(0, |outputs| {
            serde_json::to_vec(outputs).map_or(usize::MAX, |text| text.len())
        });
        let fits = size <= self.0;
        if fits {
            self.0 -= size;
        }
        fits
    }
}

impl JobView {
    /// A job this edge does not know (any more), or not as the asker's.
    fn lost(id: &str) -> Self {
        Self {
            id: id.to_string(),
            state: "lost".into(),
            runner: None,
            exit_code: None,
            outputs: None,
            created_at: 0,
            started_at: None,
            finished_at: None,
            log: String::new(),
            log_len: 0,
        }
    }

    /// `job` with its log from `from`. Nobody asks about a job again once
    /// they read that it is over, so a finished one is `running` until the
    /// end of its log has fitted in an answer.
    fn of(id: &str, job: &Job, from: usize, room: &mut AnswerRoom) -> Self {
        let (log, log_len) = room.log(&job.log, from);
        let whole = !job.state.finished() || (log_len == job.log.len() && room.outputs(job));
        let state = if whole { job.state } else { JobState::Running };
        Self {
            id: id.to_string(),
            state: serde_json::to_value(state)
                .ok()
                .and_then(|name| name.as_str().map(str::to_string))
                .unwrap_or_default(),
            runner: job.runner.clone(),
            exit_code: job.exit_code.filter(|_| whole),
            outputs: job.outputs.clone().filter(|_| whole),
            created_at: job.created_at,
            started_at: job.started_at,
            finished_at: job.finished_at.filter(|_| whole),
            log,
            log_len,
        }
    }
}

/// One box's question being answered; it may ask the next one afterwards.
pub(crate) struct Asking<'a> {
    ci: &'a Ci,
    origin: String,
}

impl Drop for Asking<'_> {
    fn drop(&mut self) {
        self.ci
            .asking
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.origin);
    }
}

impl Ci {
    /// Let `origin` ask about its jobs, unless an answer to it is being made
    /// already.
    pub(crate) fn ask(&self, origin: &str) -> Option<Asking<'_>> {
        let mut asking = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        asking.insert(origin.to_string()).then(|| Asking {
            ci: self,
            origin: origin.to_string(),
        })
    }

    /// The jobs `origin` asks about, each once and with its log from the
    /// offset given.
    pub async fn jobs(&self, origin: &str, wanted: &[(String, usize)]) -> Vec<JobView> {
        let mut jobs = self.jobs.lock().await;
        self.sweep(&mut jobs);
        let jobs: &HashMap<String, Job> = &jobs;
        let mut room = AnswerRoom::whole();
        let mut seen = HashSet::new();
        wanted
            .iter()
            .take(256)
            .filter(|(id, _)| seen.insert(id.as_str()))
            .map(
                |(id, from)| match jobs.get(id).filter(|job| job.origin == origin) {
                    None => JobView::lost(id),
                    Some(job) => JobView::of(id, job, *from, &mut room),
                },
            )
            .collect()
    }
}

#[cfg(test)]
mod tests;
