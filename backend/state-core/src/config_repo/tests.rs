use super::*;
use serde_json::{json, Value};

mod changed;
mod follow;
mod repo;

#[test]
fn the_plan_follows_the_heads() {
    assert_eq!(
        SyncPlan::decide(None, None, false, false),
        SyncPlan::Nothing
    );
    assert_eq!(
        SyncPlan::decide(Some("a"), None, false, false),
        SyncPlan::Push
    );
    assert_eq!(
        SyncPlan::decide(Some("a"), Some("a"), false, false),
        SyncPlan::Nothing
    );
    // The remote is behind: its head is in the local history.
    assert_eq!(
        SyncPlan::decide(Some("b"), Some("a"), false, true),
        SyncPlan::Push
    );
    // The remote is ahead: the local head is in its history.
    assert_eq!(
        SyncPlan::decide(Some("a"), Some("b"), true, false),
        SyncPlan::FastForward
    );
    assert_eq!(
        SyncPlan::decide(Some("a"), Some("b"), false, false),
        SyncPlan::Diverged
    );
}

#[test]
fn answers_are_read_by_status() {
    assert_eq!(
        Answer::read(200, r#"{"id": 1}"#),
        Answer::Ok(json!({"id": 1}))
    );
    assert_eq!(Answer::read(201, "not json"), Answer::Ok(Value::Null));
    assert_eq!(
        Answer::read(404, r#"{"message":"user does not exist"}"#),
        Answer::Missing
    );
    assert_eq!(
        Answer::read(
            409,
            r#"{"message":"The repository with the same name already exists."}"#
        ),
        Answer::Exists
    );
    assert_eq!(
        Answer::read(422, r#"{"message":"password is too short"}"#),
        Answer::Refused {
            status: 422,
            message: "password is too short".into()
        }
    );
    assert_eq!(
        Answer::read(500, ""),
        Answer::Refused {
            status: 500,
            message: "LosOS Repos answered 500".into()
        }
    );
}

#[test]
fn a_report_carries_the_time_it_is_given() {
    let report = SyncReport::new(losos_states::State::Ok, "Pushed.", "2026-01-02T03:04:05Z");
    assert_eq!(
        serde_json::to_value(&report).unwrap(),
        json!({
            "state": "ok",
            "detail": "Pushed.",
            "syncedAt": "2026-01-02T03:04:05Z",
            "remoteHead": null,
        })
    );
    // A report from before the times reads too.
    let old: SyncReport = serde_json::from_str(r#"{"state":"ok","detail":"x"}"#).unwrap();
    assert_eq!(*old.synced_at(), None);
}
