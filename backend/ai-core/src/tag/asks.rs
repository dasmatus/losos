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
        if self.jobs.iter().any(|kept| kept.id == job.id) {
            return Err("already queued".into());
        }
        if !Job::valid_id(&job.id) {
            job.id = fresh_id();
        }
        if self.jobs.len() >= Limit::Jobs.count() {
            self.jobs.drain(..=self.jobs.len() - Limit::Jobs.count());
        }
        self.jobs.push(job.clone());
        Ok(job)
    }

    /// Stop one ask: the caller's own, an administrator's anything.
    /// # Errors
    /// When there is no such ask, or it is another person's.
    pub fn stop(&mut self, who: Option<&str>, admin: bool, id: &str) -> Result<(), String> {
        let job = self
            .jobs
            .iter_mut()
            .find(|job| job.id == id)
            .ok_or_else(|| format!("no such ask: {id}"))?;
        if !admin && Some(job.person.as_str()) != who {
            return Err("not this ask".into());
        }
        job.state = Progress::Stopped;
        Ok(())
    }

    /// Whether a page stopped this ask. A finished turn must never
    /// overwrite that.
    #[must_use]
    pub fn is_stopped(&self, id: &str) -> bool {
        self.jobs
            .iter()
            .find(|job| job.id == id)
            .is_some_and(|job| job.state == Progress::Stopped)
    }

    /// The ask to run now. Under pressure only a person's waiting runs.
    #[must_use]
    pub fn next_ask(&self, constrained: bool) -> Option<&Job> {
        self.jobs.iter().find(|job| {
            if constrained {
                job.state == Progress::Queued && job.origin == Origin::Mention
            } else {
                job.state == Progress::Queued || job.state == Progress::Paused
            }
        })
    }
}

/// The asks, while the runner changes them.
pub struct Asks<'a>(pub &'a mut Vec<Job>);

impl Asks<'_> {
    fn find(&mut self, id: &str) -> Option<&mut Job> {
        self.0.iter_mut().find(|job| job.id == id)
    }

    pub fn running(&mut self, id: &str) {
        if let Some(job) = self.find(id) {
            job.state = Progress::Running;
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
        for job in self.0.iter_mut().filter(|job| job.state == from) {
            job.state = to;
            changed.push(job.id.clone());
        }
        changed
    }

    /// Keep how a turn ended: its answer, cut to a page's length, or why it
    /// failed.
    pub fn finish(&mut self, id: &str, answer: &str, error: Option<&str>) {
        let Some(job) = self.find(id) else {
            return;
        };
        job.state = error.map_or(Progress::Done, |_| Progress::Failed);
        job.answer = answer.chars().take(Limit::AnswerChars.count()).collect();
        job.error = error.map(String::from);
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Garden;
    use super::*;
    use alloc::vec;

    fn with_asks(states: &[Progress]) -> State {
        let mut state = State::seeded();
        for (seed, word) in (0..).zip(states) {
            let mut job = Garden::ask(seed, "tag-losos-tag", "hi");
            job.state = *word;
            state.jobs.push(job);
        }
        state
    }

    #[test]
    fn a_full_file_lets_the_oldest_go() {
        let mut state = State::seeded();
        for seed in 0..=128 {
            let job = Garden::ask(seed, "tag-losos-tag", "hi");
            state.enqueue(job, String::new).unwrap();
        }
        assert_eq!(state.jobs.len(), Limit::Jobs.count());
        assert_eq!(state.jobs[0].id, Garden::stamp(1).id);
        let again = Garden::ask(128, "tag-losos-tag", "hi");
        assert_eq!(
            state.enqueue(again, String::new),
            Err("already queued".into())
        );
        let named = Job {
            id: "../etc".into(),
            ..Garden::ask(0, "tag-losos-tag", "hi")
        };
        let kept = state.enqueue(named, || "f".repeat(24)).unwrap();
        assert_eq!(kept.id, "f".repeat(24));
    }

    #[test]
    fn a_paused_suggestion_and_a_running_mention() {
        let mut state = with_asks(&[Progress::Running, Progress::Queued, Progress::Done]);
        let changed = Asks(&mut state.jobs).pause(true);
        assert_eq!(changed, vec![Garden::stamp(1).id]);
        assert_eq!(state.jobs[1].state, Progress::Paused);
        assert_eq!(state.next_ask(true), None);
        assert_eq!(state.next_ask(false), Some(&state.jobs[1]));
        assert_eq!(Asks(&mut state.jobs).pause(false).len(), 1);
        assert_eq!(state.jobs[1].state, Progress::Queued);
        assert_eq!(state.jobs[0].state, Progress::Running);
        assert!(state.next_ask(true).is_some());
        state.jobs[1].origin = Origin::Suggestion;
        assert_eq!(state.next_ask(true), None);
    }

    #[test]
    fn a_person_stops_only_their_own_ask() {
        let mut state = with_asks(&[Progress::Running]);
        let id = state.jobs[0].id.clone();
        assert!(state.stop(Some("jan"), false, &id).is_err());
        assert!(state.stop(None, false, &id).is_err());
        assert!(!state.is_stopped(&id));
        state.stop(Some("eva"), false, &id).unwrap();
        assert!(state.is_stopped(&id));
        assert_eq!(state.stop(None, true, "x"), Err("no such ask: x".into()));
    }

    #[test]
    fn a_turn_ends_done_or_failed() {
        let mut state = with_asks(&[Progress::Running, Progress::Running]);
        let long = "é".repeat(Limit::AnswerChars.count() + 5);
        Asks(&mut state.jobs).finish(&Garden::stamp(0).id, &long, None);
        Asks(&mut state.jobs).finish(&Garden::stamp(1).id, "", Some("no model"));
        assert_eq!(state.jobs[0].state, Progress::Done);
        assert_eq!(
            state.jobs[0].answer.chars().count(),
            Limit::AnswerChars.count()
        );
        assert_eq!(state.jobs[1].state, Progress::Failed);
        assert_eq!(state.jobs[1].error.as_deref(), Some("no model"));
    }
}
