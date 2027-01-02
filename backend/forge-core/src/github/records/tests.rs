use super::{Entry, Line, Said};
use crate::github::Reviewed;
use crate::import::{Listed, Site};
use crate::records::{ReviewState, Side};
use alloc::string::ToString;
use serde_json::json;

#[test]
fn issues_and_pull_requests_come_in_one_list() {
    let one = |number: i64| {
        json!({
            "number": number, "title": "Slugs", "body": "Everywhere.", "user": { "login": "eva" },
            "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z", "closed_at": null,
        })
    };
    let mut pull = one(2);
    pull["pull_request"] = json!({ "url": "x" });
    let page = json!([one(1), pull, { "odd": true }]).to_string();
    let listed: Listed<Entry> = Listed::read(Site::Github, page.as_bytes()).unwrap();
    assert!(!listed.more());
    let entries = listed.into_entries();
    assert_eq!(entries.len(), 2, "what cannot be read is left out");
    assert!(!entries[0].is_pull() && entries[1].is_pull());
    assert_eq!(entries[0].author(), "eva");
}

#[test]
fn a_comment_knows_what_it_is_on() {
    let said: Said = serde_json::from_value(json!({
        "issue_url": "https://api.github.com/repos/a/b/issues/7", "body": "Yes.", "user": null,
        "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z",
    }))
    .unwrap();
    assert_eq!((said.number(), said.body()), (Some(7), "Yes."));
    // Forgejo says it in one of two fields.
    let said: Said = serde_json::from_value(json!({
        "issue_url": "", "pull_request_url": "https://codeberg.org/a/b/pulls/8", "body": "Yes.",
        "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z",
    }))
    .unwrap();
    assert_eq!(said.number(), Some(8));
}

#[test]
fn a_line_comment_stands_where_it_was_written() {
    let mut line = json!({
        "id": 5, "pull_request_url": "https://api.github.com/repos/a/b/pulls/7",
        "pull_request_review_id": 9, "path": "README.md", "body": "Why?", "user": { "login": "eva" },
        "side": "LEFT", "line": null, "original_line": 4, "original_commit_id": "aaaa",
        "created_at": "2026-01-01T00:00:00Z",
    });
    let read: Line = serde_json::from_value(line.clone()).unwrap();
    assert_eq!(
        (read.number(), read.line(), read.commit()),
        (Some(7), 4, "aaaa")
    );
    assert_eq!(read.side(), Side::Old);
    line["original_line"] = json!(null);
    line["side"] = json!(null);
    let read: Line = serde_json::from_value(line).unwrap();
    assert_eq!((read.line(), read.side()), (1, Side::New));
}

#[test]
fn only_a_sent_verdict_counts() {
    let review = |state: &str| -> Reviewed {
        serde_json::from_value(json!({ "id": 9, "state": state })).unwrap()
    };
    let changes = Some(ReviewState::ChangesRequested);
    assert_eq!(review("CHANGES_REQUESTED").state(), changes);
    assert_eq!(review("APPROVED").state(), Some(ReviewState::Approved));
    assert_eq!(review("REQUEST_CHANGES").state(), changes, "Forgejo's");
    assert_eq!(review("PENDING").state(), None);
    assert_eq!(review("DISMISSED").state(), None);
}
