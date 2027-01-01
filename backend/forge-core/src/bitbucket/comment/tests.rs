use super::Comment;
use alloc::vec::Vec;
use serde_json::{json, Value};

#[test]
fn an_answer_follows_its_conversation() {
    let one = |id: i64, more: Value| {
        let mut all = json!({ "id": id, "content": { "raw": "Why?" }, "user": { "nickname": "eva" },
            "created_on": "2026-01-01T00:00:00+00:00", "updated_on": "2026-01-01T00:00:00+00:00" });
        all.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        all
    };
    let all = json!([
        one(1, json!({})),
        one(2, json!({ "parent": { "id": 1 } })),
        one(
            3,
            json!({ "inline": { "path": "a.md", "from": null, "to": 4 } })
        ),
        one(4, json!({ "parent": { "id": 3 } })),
        one(5, json!({ "parent": { "id": 4 } })),
        one(6, json!({ "deleted": true })),
        one(7, json!({ "pending": true })),
    ]);
    let all: Vec<Comment> = serde_json::from_value(all).unwrap();
    let (said, lines) = Comment::split(all, 9, "aaaa");
    assert_eq!((said.len(), said[0].number()), (2, Some(9)));
    let read: Vec<_> = lines
        .iter()
        .map(|line| (line.id(), line.in_reply_to_id(), line.line()))
        .collect();
    assert_eq!(read, [(3, None, 4), (4, Some(3), 4), (5, Some(3), 4)]);
}
