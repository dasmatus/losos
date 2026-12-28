use super::super::fixtures::Garden;
use super::*;
use losos_states::State as Progress;

#[test]
fn a_finished_ask_waits_for_its_page_and_a_running_one_stays() {
    let mut finished = Finished::default();
    let mut jobs: Vec<Job> = [1, 2]
        .map(|seed| Garden::ask(seed, "tag-losos-tag", "hi"))
        .into();
    jobs[0].set_state(Progress::Done);
    jobs[1].set_state(Progress::Running);
    let hour = Duration::from_hours(1);
    let first = finished.sweep(&mut jobs, hour, false);
    assert_eq!(first.started_waiting, 1);
    let later = hour + Sweep::Idle.time();
    assert_eq!(finished.sweep(&mut jobs, later, false).started_waiting, 0);
    assert_eq!(jobs.len(), 2);
    // Under pressure it waits only the compressed time.
    let swept = finished.sweep(&mut jobs, later, true);
    assert_eq!(swept.reason, SweepReason::MemoryPressure);
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].state(), Progress::Running);
    assert!(finished.since.is_empty());
}
