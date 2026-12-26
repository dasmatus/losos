//! How a job on the edge ends without its runner saying so: the runner went
//! quiet, ran past the job's time, or did not stop when it was told to.

use std::collections::HashMap;
use std::time::Duration;

use tokio::time::Instant;

use super::{append, unix_now, Ci, Job, Report, State};
use super::{KEEP_FINISHED, KEEP_QUEUED, LEASE, MAX_ATTEMPTS, MAX_OUTPUTS_BYTES};

impl Report {
    /// Why this report is refused, or `None`.
    pub(super) fn fault(&self) -> Option<&'static str> {
        let state = self.state?;
        let ends = [
            State::Success,
            State::Failure,
            State::Error,
            State::Cancelled,
        ];
        if !ends.contains(&state) {
            return Some("a job ends in success, failure, error or cancelled");
        }
        let outputs = self.outputs.as_ref()?;
        let size = serde_json::to_vec(outputs).map_or(usize::MAX, |text| text.len());
        (size > MAX_OUTPUTS_BYTES).then_some("a job's outputs are at most 64 KiB")
    }
}

impl Job {
    /// What a box needs around a job's own time: it counts the timeout from
    /// the started container, after fetching images and starting services,
    /// and tears them down after it.
    fn around() -> Duration {
        Duration::from_mins(20)
    }

    /// How long a box that was told to stop has to say it did.
    fn stop_grace() -> Duration {
        Duration::from_mins(2)
    }

    /// Whether the box running this job has had all the time it gets, and
    /// what the job comes to then. However often the box reports, the job
    /// ends here.
    pub(super) fn out_of_time(&self, now: Instant) -> Option<(State, &'static str)> {
        if self.state != State::Running {
            return None;
        }
        if self
            .cancel
            .is_some_and(|asked| now.duration_since(asked) > Self::stop_grace())
        {
            return Some((
                State::Cancelled,
                "\n[The job was cancelled, and its box did not say it stopped.]\n",
            ));
        }
        // A box runs even a shorter job for a minute.
        let own = Duration::from_secs(u64::from(self.spec.timeout_secs.max(60)));
        (now.duration_since(self.claimed) > own + Self::around()).then_some((
            State::Error,
            "\n[The job ran past its timeout, and its box did not end it.]\n",
        ))
    }

    /// End the job. Its log is kept from now on.
    pub(super) fn end(&mut self, state: State, now: Instant, note: &str) {
        append(&mut self.log, &mut self.cut, note);
        self.state = state;
        self.touched = now;
        self.finished_at = Some(unix_now());
    }

    /// The box running this job went quiet: another box gets the job, unless
    /// it was cancelled meanwhile or had its last try.
    fn quiet(&mut self, now: Instant) {
        let who = self.runner.clone().unwrap_or_default();
        if self.cancel.is_some() {
            let note = format!("\n[{who} stopped answering; the job was cancelled.]\n");
            self.end(State::Cancelled, now, &note);
        } else if self.attempts < MAX_ATTEMPTS {
            let note = format!("\n[{who} stopped answering; the job goes to another box.]\n");
            append(&mut self.log, &mut self.cut, &note);
            self.state = State::Queued;
        } else {
            let note = format!("\n[{who} stopped answering, and no box finished the job.]\n");
            self.end(State::Error, now, &note);
        }
    }

    /// Move the job on by the clock alone.
    fn tick(&mut self, now: Instant) {
        match self.state {
            State::Running => {
                if let Some((state, note)) = self.out_of_time(now) {
                    self.end(state, now, note);
                } else if now.duration_since(self.touched) > LEASE {
                    self.quiet(now);
                }
            }
            State::Queued if now.duration_since(self.created) > KEEP_QUEUED => {
                self.end(State::Error, now, "[No box took this job in a day.]\n");
            }
            _ => {}
        }
    }
}

impl Ci {
    /// Requeue or end the jobs whose box went quiet or ran out of time, fail
    /// jobs nobody took, forget old ones.
    pub(super) fn sweep(&self, jobs: &mut HashMap<String, Job>) {
        let now = Instant::now();
        let mut requeued = false;
        let mut old = Vec::new();
        for (id, job) in jobs.iter_mut() {
            let before = job.state;
            if before.is_over() {
                if now.duration_since(job.touched) > KEEP_FINISHED {
                    old.push(id.clone());
                }
                continue;
            }
            job.tick(now);
            requeued |= before == State::Running && job.state == State::Queued;
            if job.state.is_over() {
                let _ = std::fs::remove_file(self.archive_path(id));
            }
        }
        for id in old {
            self.forget(jobs, &id);
        }
        if requeued {
            self.wake.notify_waiters();
        }
    }

    /// Drop a finished job and the artifacts nobody took.
    pub(super) fn forget(&self, jobs: &mut HashMap<String, Job>, id: &str) {
        let _ = std::fs::remove_dir_all(self.artifacts_dir(id));
        jobs.remove(id);
    }
}

#[cfg(test)]
mod tests;
