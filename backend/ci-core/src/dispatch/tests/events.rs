//! Events, as they come and as a run keeps them.

use crate::dispatch::{Incoming, StoredEvent};
use crate::workflow::Event;
use serde_json::{json, Value};

/// A push of a tag, as LosOS Repos sends it.
fn push() -> Value {
    json!({
        "kind": "push", "owner": "matus", "repo": "site", "private": true,
        "ref": "refs/tags/v1", "before": "0".repeat(40), "after": "b".repeat(40),
        "pusher": "eva",
    })
}

/// The push with `key` set to `value`.
fn push_with(key: &str, value: Value) -> Option<Incoming> {
    let mut body = push();
    body[key] = value;
    Incoming::read(&body)
}

#[test]
fn a_push_is_read_and_kept() {
    let incoming = Incoming::read(&push()).unwrap();
    assert!(incoming.private());
    assert_eq!(incoming.event().git_ref(), "refs/tags/v1");
    assert_eq!(incoming.event().actor(), "eva");
    let kept = StoredEvent::write(incoming.event());
    assert_eq!(StoredEvent::read(&kept).as_ref(), Some(incoming.event()));
    assert!(!StoredEvent::is_pull_request(&kept));
}

#[test]
fn a_repository_is_private_unless_it_says_not() {
    assert!(!push_with("private", json!(false)).unwrap().private());
    assert!(push_with("private", Value::Null).unwrap().private());
    assert!(push_with("private", json!("no")).unwrap().private());
}

#[test]
fn only_pushes_of_a_commit_start_runs() {
    let pull = json!({
        "kind": "pull_request", "action": "opened", "owner": "matus", "repo": "site",
        "number": 3, "headSha": "b".repeat(40),
    });
    assert!(
        Incoming::read(&pull).is_none(),
        "checks are speedrun's, not Mesh CI's"
    );
    for (what, after) in [
        ("a deleted branch", "0".repeat(40)),
        ("a short id", "b".repeat(39)),
        ("no hex", "g".repeat(40)),
    ] {
        assert!(push_with("after", json!(after)).is_none(), "{what}");
    }
    assert!(push_with("owner", json!("")).is_none());
    assert!(push_with("repo", Value::Null).is_none());
    // The Run button does not come this way.
    assert!(push_with("kind", json!("workflow_dispatch")).is_none());
    assert!(Incoming::read(&json!({})).is_none());
}

#[test]
fn the_run_button_s_event_is_kept_and_a_rerun_is_the_presser_s() {
    let event = Event::Dispatch {
        r#ref: "refs/heads/main".into(),
        sha: "c".repeat(40),
        actor: "matus".into(),
    };
    let kept = StoredEvent::write(&event);
    assert_eq!(kept["kind"], "workflow_dispatch");
    assert_eq!(StoredEvent::read(&kept).as_ref(), Some(&event));
    let again = StoredEvent::again(event, "eva");
    assert_eq!(
        (again.actor(), again.git_ref()),
        ("eva", "refs/heads/main".into())
    );
    let pushed = Incoming::read(&push()).unwrap().into_event();
    assert_eq!(StoredEvent::again(pushed.clone(), "matus"), pushed);
}

#[test]
fn an_old_pull_request_is_known_and_not_read() {
    let old = json!({ "kind": "pull_request", "number": 3 });
    assert!(StoredEvent::is_pull_request(&old));
    assert_eq!(StoredEvent::read(&old), None);
    assert_eq!(StoredEvent::read(&Value::Null), None);
}
