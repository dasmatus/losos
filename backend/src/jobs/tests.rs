use std::sync::{Mutex, PoisonError};

use losos_jobs::{Ask, Logs, Outcome, Record, Seen, State};

mod trouble;

use super::{JobBox, JobEngine, JobError, Jobs, Store};

/// What is wrong with the Swarm.
#[derive(Default, PartialEq, Eq)]
enum Trouble {
    #[default]
    Nothing,
    /// This box manages none.
    Alone,
    Refuses,
    /// Docker takes the job, and its answer never comes.
    Mute,
    /// The same, and then it answers no question either.
    Away,
}

/// A Swarm in memory.
#[derive(Default)]
struct Fake {
    services: Mutex<Vec<String>>,
    state: Mutex<Option<State>>,
    trouble: Trouble,
}

impl Fake {
    fn running(&self) -> Vec<String> {
        let services = self.services.lock().unwrap_or_else(PoisonError::into_inner);
        services.clone()
    }
}

impl JobEngine for Fake {
    fn boxes(&self) -> anyhow::Result<Option<Vec<JobBox>>> {
        let one = JobBox::build()
            .node("loft".into())
            .name("loft".into())
            .ready(true)
            .vcpus(4)
            .memory_mib(4096)
            .done();
        Ok((self.trouble != Trouble::Alone).then(|| vec![one]))
    }

    fn start(&self, job: &Record) -> anyhow::Result<()> {
        anyhow::ensure!(self.trouble != Trouble::Refuses, "no");
        self.services.lock().unwrap().push(job.id().clone());
        anyhow::ensure!(
            !matches!(self.trouble, Trouble::Mute | Trouble::Away),
            "the connection closed"
        );
        Ok(())
    }

    fn names(&self) -> anyhow::Result<Vec<String>> {
        anyhow::ensure!(self.trouble != Trouble::Away, "nobody answers");
        Ok(self.running())
    }

    fn look(&self, _id: &str) -> anyhow::Result<Seen> {
        Ok(Seen::build()
            .state(self.state.lock().unwrap().unwrap_or(State::Queued))
            .exit_code(None)
            .why(None)
            .done())
    }

    fn logs(&self, id: &str) -> anyhow::Result<Logs> {
        let there = self.running().iter().any(|one| one == id);
        Ok(Logs::new(if there { "hello\n" } else { "" }.into(), false))
    }

    fn remove(&self, id: &str) -> anyhow::Result<()> {
        self.services.lock().unwrap().retain(|one| one != id);
        Ok(())
    }
}

fn jobs(engine: Fake) -> (tempfile::TempDir, Jobs<Fake>) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().into());
    (dir, Jobs::new(engine, store))
}

fn ask() -> Ask {
    Ask::build()
        .image("alpine".into())
        .vcpu(1)
        .memory_mib(64)
        .max_seconds(60)
        .command(Vec::new())
        .done()
}

#[test]
fn a_job_runs_to_its_end_and_keeps_what_it_wrote() {
    let (_dir, jobs) = jobs(Fake::default());
    let job = jobs.start("ada", "loft", ask(), 100).unwrap();
    assert_eq!(jobs.engine().running(), [job.id().as_str()]);

    *jobs.engine().state.lock().unwrap() = Some(State::Running);
    jobs.pass(105).unwrap();
    assert_eq!(jobs.store().all().unwrap()[0].started_at(), Some(105));

    *jobs.engine().state.lock().unwrap() = Some(State::Done);
    jobs.pass(110).unwrap();
    assert_eq!(jobs.engine().running(), [""; 0]);
    let (ended, text) = jobs.logs(job.id()).unwrap();
    assert_eq!(
        (ended.outcome(), text.as_str()),
        (Some(Outcome::Done), "hello\n")
    );
}

#[test]
fn a_job_over_its_time_or_stopped_loses_its_service() {
    let (_dir, jobs) = jobs(Fake::default());
    *jobs.engine().state.lock().unwrap() = Some(State::Running);
    let long = jobs.start("ada", "loft", ask(), 100).unwrap();
    jobs.pass(101).unwrap();
    jobs.pass(161).unwrap();
    let (late, _) = jobs.logs(long.id()).unwrap();
    assert_eq!(late.outcome(), Some(Outcome::TimedOut));

    let job = jobs.start("ada", "loft", ask(), 200).unwrap();
    let stopped = jobs.stop(job.id(), 201).unwrap();
    assert_eq!(stopped.outcome(), Some(Outcome::Stopped));
    assert_eq!(jobs.engine().running(), [""; 0]);
}

#[test]
fn a_job_whose_service_is_gone_was_interrupted() {
    let (_dir, jobs) = jobs(Fake::default());
    let job = jobs.start("ada", "loft", ask(), 100).unwrap();
    jobs.engine().services.lock().unwrap().clear();
    jobs.pass(110).unwrap();
    assert_eq!(jobs.store().all().unwrap()[0].outcome(), None);
    jobs.pass(161).unwrap();
    let (gone, _) = jobs.logs(job.id()).unwrap();
    assert_eq!(gone.outcome(), Some(Outcome::Interrupted));
}

#[test]
fn an_ended_job_that_kept_its_service_loses_it_and_others_keep_theirs() {
    let (_dir, jobs) = jobs(Fake::default());
    let job = jobs.start("ada", "loft", ask(), 100).unwrap();
    jobs.stop(job.id(), 101).unwrap();
    let left = vec![job.id().clone(), "job-of-another-manager".into()];
    *jobs.engine().services.lock().unwrap() = left;
    jobs.pass(110).unwrap();
    assert_eq!(jobs.engine().running(), ["job-of-another-manager"]);
}

#[test]
fn a_job_that_cannot_start_leaves_no_record() {
    let (_dir, refusing) = jobs(Fake {
        trouble: Trouble::Refuses,
        ..Fake::default()
    });
    let refused = refusing.start("ada", "loft", ask(), 100);
    assert!(matches!(refused, Err(JobError::Failed(_))));
    let elsewhere = refusing.start("ada", "attic", ask(), 100);
    assert!(matches!(elsewhere, Err(JobError::NoSuchBox)));
    let big = ask().with_vcpu(65);
    let big = refusing.start("ada", "loft", big, 100);
    assert!(matches!(big, Err(JobError::Refused(_))));
    assert_eq!(refusing.store().all().unwrap(), Vec::new());

    let (_dir, alone) = jobs(Fake {
        trouble: Trouble::Alone,
        ..Fake::default()
    });
    let none = alone.start("ada", "loft", ask(), 100);
    assert!(matches!(none, Err(JobError::NoSwarm)));
}
