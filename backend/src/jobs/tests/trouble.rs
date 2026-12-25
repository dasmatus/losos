//! Jobs when something around them fails: Docker's answer or the disk.

use losos_jobs::{Outcome, State};

use super::{ask, jobs, Fake, Trouble};

impl Trouble {
    /// Put a folder where the lock goes, so that no record can be written.
    fn on_the_disk(dir: &std::path::Path) {
        std::fs::remove_file(dir.join("jobs.lock")).unwrap();
        std::fs::create_dir(dir.join("jobs.lock")).unwrap();
    }
}

#[test]
fn a_job_whose_answer_got_lost_is_kept_and_stops() {
    let (_dir, jobs) = jobs(Fake {
        trouble: Trouble::Mute,
        ..Fake::default()
    });
    let job = jobs.start("ada", "loft", ask(), 100).unwrap();
    assert_eq!(jobs.engine().running(), [job.id().as_str()]);
    jobs.stop(job.id(), 101).unwrap();
    assert_eq!(jobs.engine().running(), [""; 0]);
}

#[test]
fn a_job_docker_cannot_tell_about_stays_until_it_can() {
    let (_dir, mut jobs) = jobs(Fake {
        trouble: Trouble::Away,
        ..Fake::default()
    });
    assert!(jobs.start("ada", "loft", ask(), 100).is_err());
    let known = jobs.store().all().unwrap();
    assert_eq!(known.len(), 1);
    jobs.engine_mut().trouble = Trouble::Nothing;
    *jobs.engine().state.lock().unwrap() = Some(State::Running);
    jobs.pass(105).unwrap();
    jobs.pass(170).unwrap();
    let ended = jobs.store().all().unwrap().remove(0);
    assert_eq!(ended.outcome(), Some(Outcome::TimedOut));
    assert_eq!(jobs.engine().running(), [""; 0]);
}

#[test]
fn a_disk_that_takes_nothing_keeps_no_job_running() {
    let (dir, jobs) = jobs(Fake::default());
    let stopped = jobs.start("ada", "loft", ask(), 100).unwrap();
    let late = jobs.start("ada", "loft", ask(), 100).unwrap();
    // Something is in the way of both writes, which stops root as well.
    std::fs::write(dir.path().join("job-logs"), "").unwrap();
    Trouble::on_the_disk(dir.path());
    *jobs.engine().state.lock().unwrap() = Some(State::Running);

    assert!(jobs.stop(stopped.id(), 101).is_err());
    assert_eq!(jobs.engine().running(), [late.id().as_str()]);
    jobs.pass(120).unwrap();
    assert_eq!(jobs.engine().running(), [late.id().as_str()]);
    jobs.pass(161).unwrap();
    assert_eq!(jobs.engine().running(), [""; 0]);
}

#[test]
fn a_full_disk_leaves_a_job_its_time_from_the_start_it_kept() {
    let (dir, jobs) = jobs(Fake::default());
    let job = jobs.start("ada", "loft", ask(), 100).unwrap();
    *jobs.engine().state.lock().unwrap() = Some(State::Running);
    jobs.pass(150).unwrap();
    Trouble::on_the_disk(dir.path());
    jobs.pass(165).unwrap();
    assert_eq!(jobs.engine().running(), [job.id().as_str()]);
    jobs.pass(210).unwrap();
    assert_eq!(jobs.engine().running(), [""; 0]);
}

#[test]
fn output_kept_before_a_record_failed_is_not_erased() {
    let (dir, jobs) = jobs(Fake::default());
    let job = jobs.start("ada", "loft", ask(), 100).unwrap();
    Trouble::on_the_disk(dir.path());
    assert!(jobs.stop(job.id(), 101).is_err());
    let kept = jobs.store().log_of(job.id());
    assert_eq!(kept, "hello\n");
    std::fs::remove_dir(dir.path().join("jobs.lock")).unwrap();
    jobs.pass(200).unwrap();
    assert!(jobs.store().all().unwrap()[0].outcome().is_some());
    assert_eq!(jobs.store().log_of(job.id()), kept);
}
