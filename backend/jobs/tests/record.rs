//! What the Swarm's answers do to a job's record.

use losos_jobs::{Ask, Logs, Next, Outcome, Record, Seen, State};
use serde_json::json;

struct Case;

impl Case {
    fn record() -> Record {
        let ask = Ask::build()
            .image("busybox".into())
            .vcpu(2)
            .memory_mib(512)
            .max_seconds(7200)
            .command(vec![])
            .done();
        Record::new("job-1".into(), "ada".into(), "box-7".into(), ask, 100)
    }

    fn seen(state: &str, exit: Option<i64>) -> Seen {
        let mut task = json!({ "Status": { "State": state }, "DesiredState": "complete" });
        if let Some(code) = exit {
            task["Status"]["ContainerStatus"] = json!({ "ExitCode": code });
        }
        Seen::read(&json!([task]))
    }

    fn frame(stream: u8, text: &str) -> Vec<u8> {
        let length = u32::try_from(text.len()).expect("short").to_be_bytes();
        let mut raw = vec![stream, 0, 0, 0];
        raw.extend_from_slice(&length);
        raw.extend_from_slice(text.as_bytes());
        raw
    }
}

#[test]
fn a_job_waits_runs_and_ends() {
    let mut job = Case::record();
    assert_eq!(job.look(&Case::seen("pending", None), 110), Next::Wait);
    assert_eq!(job.state(), State::Queued);
    assert_eq!(job.look(&Case::seen("running", None), 200), Next::Wait);
    assert_eq!(job.state(), State::Running);
    let end = job.look(&Case::seen("complete", Some(0)), 3900);
    assert_eq!(end, Next::End(Outcome::Done));
    assert_eq!((job.state(), job.exit_code()), (State::Done, Some(0)));
    assert_eq!(job.used_vcpu_hours(9_999_999), 3);
    assert_eq!(job.look(&Case::seen("failed", Some(1)), 4000), Next::Wait);
}

#[test]
fn a_failed_job_keeps_its_exit_code() {
    let mut job = Case::record();
    let end = job.look(&Case::seen("failed", Some(3)), 200);
    assert_eq!(end, Next::End(Outcome::Failed));
    assert_eq!(job.exit_code(), Some(3));
    assert_eq!(job.used_vcpu_hours(200), 1);
}

#[test]
fn an_image_that_never_started_costs_nothing() {
    let mut job = Case::record();
    let end = job.look(&Case::seen("rejected", None), 200);
    assert_eq!(end, Next::End(Outcome::Failed));
    assert_eq!(job.used_vcpu_hours(200), 0);
}

#[test]
fn the_time_limit_counts_from_the_start_not_the_request() {
    let mut job = Case::record();
    job.look(&Case::seen("running", None), 50_000);
    assert_eq!(job.look(&Case::seen("running", None), 57_199), Next::Wait);
    let end = job.look(&Case::seen("running", None), 57_200);
    assert_eq!(end, Next::End(Outcome::TimedOut));
    assert_eq!(job.used_vcpu_hours(0), 4);
}

#[test]
fn a_job_no_box_takes_in_a_day_is_given_up_for_free() {
    let mut job = Case::record();
    let end = job.look(&Case::seen("pending", None), 100 + 86_400);
    assert_eq!(end, Next::End(Outcome::Expired));
    assert_eq!(job.used_vcpu_hours(100_000), 0);
}

#[test]
fn a_job_swarm_took_off_its_box_is_interrupted_not_started_again() {
    let mut job = Case::record();
    job.look(&Case::seen("running", None), 200);
    let tasks = json!([
        { "Status": { "State": "pending" }, "DesiredState": "complete" },
        { "Status": { "State": "shutdown" }, "DesiredState": "shutdown" }
    ]);
    let end = job.look(&Seen::read(&tasks), 300);
    assert_eq!(end, Next::End(Outcome::Interrupted));
}

#[test]
fn a_closed_window_interrupts_a_job_and_charges_no_begun_hour() {
    let mut job = Case::record();
    job.look(&Case::seen("running", None), 200);
    let tasks = json!([{
        "Status": {
            "State": "rejected",
            "Message": "task rejected by constraint enforcer",
            "Err": "assigned node no longer meets constraints",
            "ContainerStatus": { "ContainerID": "a85b", "PID": 1371, "ExitCode": 0 }
        },
        "DesiredState": "shutdown"
    }]);
    let end = job.look(&Seen::read(&tasks), 200 + 5399);
    assert_eq!(end, Next::End(Outcome::Interrupted));
    assert_eq!(job.used_vcpu_hours(0), 2);
}

#[test]
fn an_owner_stops_a_job_once() {
    let mut job = Case::record();
    assert!(job.stop(150));
    assert!(!job.stop(160));
    assert_eq!(job.outcome(), Some(Outcome::Stopped));
    assert_eq!(job.used_vcpu_hours(150), 0);
}

#[test]
fn a_record_reads_back_as_it_was_written() {
    let mut job = Case::record();
    job.look(&Case::seen("running", None), 200);
    let text = serde_json::to_string(&job).expect("text");
    let back: Record = serde_json::from_str(&text).expect("a record");
    assert_eq!(back, job);
}

#[test]
fn logs_are_unframed_in_order() {
    let mut raw = Case::frame(1, "out\n");
    raw.extend(Case::frame(2, "err \u{1b}[31mred\n"));
    let logs = Logs::read(&raw, 1000);
    assert_eq!(
        (logs.text().as_str(), logs.cut()),
        ("out\nerr [31mred\n", false)
    );
}

#[test]
fn logs_keep_their_end_on_a_character_boundary() {
    let logs = Logs::read(&Case::frame(1, "aaaaé!"), 2);
    assert_eq!((logs.text().as_str(), logs.cut()), ("!", true));
    let short = Logs::read(&Case::frame(1, "whole")[..10], 100);
    assert_eq!(*short.text(), "wh");
}
