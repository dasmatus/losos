use super::Status;
use losos_states::State;
use serde_json::json;

#[test]
fn a_job_ends_as_one_of_our_states() {
    for (status, may_fail, state) in [
        ("running", false, State::Pending),
        ("success", false, State::Success),
        ("failed", false, State::Failure),
        ("failed", true, State::Skipped),
        ("canceled", false, State::Cancelled),
        ("manual", false, State::Skipped),
    ] {
        let job = json!({ "name": "test", "status": status, "allow_failure": may_fail, "target_url": "https://x.y/1" });
        let job: Status = serde_json::from_value(job).unwrap();
        let kept = job.kept();
        assert_eq!(*kept.state(), state, "{status}");
        assert_eq!(kept.fault(), None);
    }
}
