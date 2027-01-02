use super::{Detail, MergeRequest};
use crate::gitlab::Numbers;
use serde_json::{json, Value};

fn request(changes: &Value) -> MergeRequest {
    let mut all = json!({
        "iid": 3, "title": "Plant earlier", "description": "Closes #1", "state": "opened",
        "author": { "username": "eva" }, "labels": [], "draft": true, "sha": "aaaa",
        "source_branch": "early", "target_branch": "main", "source_project_id": 5, "target_project_id": 5,
        "merge_commit_sha": null, "squash_commit_sha": null,
        "created_at": "2026-01-01T00:00:00.000Z", "updated_at": "2026-01-04T00:00:00.000Z",
        "merged_at": null, "closed_at": null,
    });
    all.as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());
    serde_json::from_value(all).unwrap()
}

#[test]
fn an_open_one_keeps_its_branch_and_gets_its_number() {
    let pull = request(&json!({})).pull(Numbers::after(Some(4), Some(3)), None);
    assert_eq!((pull.number(), pull.branch().as_str()), (13, "early"));
    assert!(pull.is_open() && pull.draft() && !pull.is_from_a_fork());
    assert_eq!((pull.head(), pull.base_branch()), ("aaaa", "main"));
    let fork = request(&json!({ "source_project_id": 9 })).pull(Numbers::default(), None);
    assert_eq!(fork.branch(), "pull/3");
}

#[test]
fn a_merged_one_says_as_what() {
    let merged = json!({ "state": "merged", "merged_at": "2026-01-03T00:00:00.000Z", "squash_commit_sha": "cccc" });
    let merged = request(&merged);
    assert!(!merged.left_no_commit());
    let pull = merged.pull(Numbers::default(), None);
    assert!(pull.is_merged() && !pull.is_open());
    assert_eq!(pull.merge_commit(), Some("cccc"));
    assert_eq!(pull.closed_at().as_deref(), Some("2026-01-03T00:00:00Z"));

    let forward = request(&json!({ "state": "merged" }));
    assert!(forward.left_no_commit());
    let detail =
        json!({ "diff_refs": { "base_sha": "bbbb", "head_sha": "aaaa", "start_sha": "bbbb" } });
    let detail: Detail = serde_json::from_value(detail).unwrap();
    let pull = forward.pull(Numbers::default(), detail.start());
    assert_eq!(pull.base(), "bbbb");
    assert_eq!(pull.merged_at().as_deref(), Some("2026-01-04T00:00:00Z"));
}
