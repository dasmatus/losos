use super::Pull;
use serde_json::{json, Value};

fn pull(changes: &[(&str, Value)]) -> Pull {
    let mut pull = json!({
        "number": 12, "title": "Plant earlier", "body": null, "state": "open",
        "user": { "login": "octocat" }, "labels": [{ "name": "garden", "color": "ff0000" }],
        "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-02T00:00:00Z",
        "closed_at": null, "merged_at": null, "merge_commit_sha": "cccc",
        "head": { "ref": "early", "sha": "aaaa", "repo": { "id": 1 } },
        "base": { "ref": "main", "sha": "bbbb", "repo": { "id": 1 } },
    });
    for (path, value) in changes {
        *pull.pointer_mut(path).unwrap() = value.clone();
    }
    serde_json::from_value(pull).unwrap()
}

#[test]
fn an_open_one_keeps_its_branch() {
    let pull = pull(&[]);
    assert!(pull.is_open() && !pull.is_merged() && !pull.draft());
    assert_eq!((pull.head(), pull.base()), ("aaaa", "bbbb"));
    assert_eq!(
        (pull.branch().as_str(), pull.base_branch()),
        ("early", "main")
    );
    assert_eq!(pull.author(), "octocat");
    assert_eq!(pull.body(), "");
    // GitHub names a trial merge here until it is merged.
    assert_eq!(pull.merge_commit(), None);
}

#[test]
fn one_from_a_fork_gets_a_branch_of_its_own() {
    assert_eq!(
        pull(&[("/head/repo", json!({ "id": 2 }))]).branch(),
        "pull/12"
    );
    let gone = pull(&[("/head/repo", Value::Null), ("/user", Value::Null)]);
    assert_eq!(gone.branch(), "pull/12");
    assert_eq!(gone.author(), "ghost");
}

#[test]
fn forgejo_hides_a_deleted_branch_and_says_where_changes_start() {
    let mut raw = json!({
        "number": 4, "title": "x", "state": "closed", "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z",
        "head": { "ref": "refs/pull/4/head", "sha": "aaaa", "repo": { "id": 1 } },
        "base": { "ref": "main", "sha": "now", "repo": { "id": 1 } },
    });
    raw["merge_base"] = json!("then");
    let pull: Pull = serde_json::from_value(raw).unwrap();
    assert_eq!((pull.branch().as_str(), pull.base()), ("pull/4", "then"));
}

#[test]
fn a_merged_one_says_as_what() {
    let merged = pull(&[
        ("/state", json!("closed")),
        ("/merged_at", json!("2026-01-03T00:00:00Z")),
    ]);
    assert!(merged.is_merged() && !merged.is_open());
    assert_eq!(merged.merge_commit(), Some("cccc"));
}
