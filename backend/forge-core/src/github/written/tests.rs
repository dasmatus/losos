use super::Written;
use crate::records::Side;
use alloc::vec::Vec;
use serde_json::json;

#[test]
fn comments_on_one_line_are_a_conversation() {
    let one = |id: i64, position: i64, old: i64| {
        json!({ "id": id, "pull_request_url": "https://x.org/a/b/pulls/4", "pull_request_review_id": 9,
                "path": "README.md", "body": "Why?", "user": { "login": "eva" }, "position": position,
                "original_position": old, "commit_id": "aaaa", "created_at": "2026-01-01T02:00:00+02:00" })
    };
    let all = json!([one(7, 3, 0), one(5, 3, 0), one(6, 0, 3)]);
    let all: Vec<Written> = serde_json::from_value(all).unwrap();
    let lines = Written::lines(all);
    let read: Vec<_> = lines
        .iter()
        .map(|line| (line.id(), line.in_reply_to_id(), line.side(), line.line()))
        .collect();
    assert_eq!(
        read,
        [
            (5, None, Side::New, 3),
            (6, None, Side::Old, 3),
            (7, Some(5), Side::New, 3),
        ]
    );
    assert_eq!(lines[0].number(), Some(4));
    assert_eq!(lines[0].created_at(), "2026-01-01T00:00:00Z");
}
