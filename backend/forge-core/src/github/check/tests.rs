use super::{CheckRuns, Marks};
use crate::import::{Address, Site, Source};
use losos_states::State;
use serde_json::json;

#[test]
fn a_run_ends_as_one_of_our_states() {
    for (status, conclusion, state) in [
        ("in_progress", json!(null), State::Pending),
        ("completed", json!("success"), State::Success),
        ("completed", json!("neutral"), State::Success),
        ("completed", json!("skipped"), State::Skipped),
        ("completed", json!("cancelled"), State::Cancelled),
        ("completed", json!("timed_out"), State::Failure),
    ] {
        let run = json!({ "name": "ci", "status": status, "conclusion": conclusion, "details_url": "https://x.y/1" });
        let runs: CheckRuns = serde_json::from_value(json!({ "check_runs": [run] })).unwrap();
        let kept = runs.check_runs()[0].status();
        assert_eq!(*kept.state(), state, "{status} {conclusion}");
        assert_eq!(kept.fault(), None);
    }
}

#[test]
fn statuses_come_over_as_they_are() {
    let marks: Marks = serde_json::from_value(json!({
        "statuses": [{ "context": "review", "state": "error", "description": null, "target_url": null },
                     { "context": "ci", "status": "success", "target_url": "/a/b/actions/runs/1" }],
    }))
    .unwrap();
    let address = Address::new("codeberg.org", "a/b").unwrap();
    let kept = marks.statuses(&Source::new(Site::Forgejo, &address));
    assert_eq!(
        kept[1].target_url(),
        "https://codeberg.org/a/b/actions/runs/1"
    );
    assert_eq!(
        (kept[0].kept_context(), *kept[0].state()),
        ("review", State::Error)
    );
}
