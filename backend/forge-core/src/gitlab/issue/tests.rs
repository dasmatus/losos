use super::Issue;
use serde_json::json;

#[test]
fn an_issue_becomes_one_of_ours() {
    let mut issue = json!({
        "iid": 7, "title": "Slugs", "description": null, "state": "closed", "author": { "username": "eva" },
        "labels": [{ "name": "pest", "color": "#ff0000", "description": null }], "user_notes_count": 2,
        "created_at": "2026-01-01T00:00:00.123Z", "updated_at": "2026-01-02T00:00:00.000Z", "closed_at": null,
    });
    let read =
        |issue: &serde_json::Value| -> Issue { serde_json::from_value(issue.clone()).unwrap() };
    let entry = read(&issue).entry();
    assert_eq!((entry.number(), entry.author()), (7, "eva"));
    assert_eq!(entry.created_at(), "2026-01-01T00:00:00Z");
    // GitLab forgot when it closed the old ones.
    assert_eq!(entry.closed_at().as_deref(), Some("2026-01-02T00:00:00Z"));
    assert_eq!(entry.labels()[0].color(), "ff0000");
    issue["state"] = json!("opened");
    assert_eq!(*read(&issue).entry().closed_at(), None);
    issue["confidential"] = json!(true);
    assert!(read(&issue).confidential());
}
