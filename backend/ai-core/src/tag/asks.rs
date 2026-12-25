//! The queue's own moves on the asks in the file: taking one in, the next
//! to run, pausing under memory pressure, stopping and ending.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use losos_states::State as Progress;

use super::job::{Job, Origin};
use super::{Limit, State};

impl State {
    /// Take in an ask, the oldest giving way when the file is full. An id
    /// that is not one of the box's is replaced by `fresh_id`.
    /// # Errors
    /// When an ask of the same id is there already.
    pub fn enqueue(
        &mut self,
        mut job: Job,
        fresh_id: impl FnOnce() -> String,
    ) -> Result<Job, String> {
        if self.jobs().iter().any(|kept| *kept.id() == *job.id()) {
            return Err("already queued".into());
        }
        if !Job::valid_id(job.id()) {
            job.set_id(fresh_id());
        }
        if self.jobs().len() >= Limit::Jobs.count() {
            let over = self.jobs().len() - Limit::Jobs.count();
            self.jobs_mut().drain(..=over);
        }
        self.jobs_mut().push(job.clone());
        Ok(job)
    }

    /// Stop one ask: the caller's own, an administrator's anything.
    /// # Errors
    /// When there is no such ask, or it is another person's.
    pub fn stop(&mut self, who: Option<&str>, admin: bool, id: &str) -> Result<(), String> {
        let job = self
            .jobs_mut()
            .iter_mut()
            .find(|job| *job.id() == id)
            .ok_or_else(|| format!("no such ask: {id}"))?;
        if !admin && Some(job.person().as_str()) != who {
            return Err("not this ask".into());
        }
        job.set_state(Progress::Stopped);
        Ok(())
    }

    /// Whether a page stopped this ask. A finished turn must never
    /// overwrite that.
    #[must_use]
    pub fn is_stopped(&self, id: &str) -> bool {
        self.jobs()
            .iter()
            .find(|job| *job.id() == id)
            .is_some_and(|job| job.state() == Progress::Stopped)
    }

    /// The ask to run now. Under pressure only a person's waiting runs.
    #[must_use]
    pub fn next_ask(&self, constrained: bool) -> Option<&Job> {
        self.jobs().iter().find(|job| {
            if constrained {
                job.state() == Progress::Queued && job.origin() == Origin::Mention
            } else {
                job.state() == Progress::Queued || job.state() == Progress::Paused
            }
        })
    }
}

/// The asks, while the runner changes them.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Asks<'a>(&'a mut Vec<Job>);

impl Asks<'_> {
    fn find(&mut self, id: &str) -> Option<&mut Job> {
        self.0.iter_mut().find(|job| *job.id() == id)
    }

    pub fn running(&mut self, id: &str) {
        if let Some(job) = self.find(id) {
            job.set_state(Progress::Running);
        }
    }

    /// Pause what is queued under pressure, or queue again what was paused
    /// once it passed. The ids of the asks that changed.
    pub fn pause(&mut self, constrained: bool) -> Vec<String> {
        let (from, to) = if constrained {
            (Progress::Queued, Progress::Paused)
        } else {
            (Progress::Paused, Progress::Queued)
        };
        let mut changed = Vec::new();
        for job in self.0.iter_mut().filter(|job| job.state() == from) {
            job.set_state(to);
            changed.push(job.id().clone());
        }
        changed
    }

    /// Keep how a turn ended: its answer, cut to a page's length, or why it
    /// failed.
    pub fn finish(&mut self, id: &str, answer: &str, error: Option<&str>) {
        let Some(job) = self.find(id) else {
            return;
        };
        job.set_state(error.map_or(Progress::Done, |_| Progress::Failed));
        job.set_answer(answer.chars().take(Limit::AnswerChars.count()).collect());
        job.set_error(error.map(String::from));
    }
}

#[cfg(test)]
mod tests;
