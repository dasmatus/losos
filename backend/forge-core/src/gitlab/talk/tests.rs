use super::Discussion;
use crate::records::Side;
use alloc::vec::Vec;
use serde_json::{json, Value};

fn note(id: i64, more: &Value) -> Value {
    let mut all = json!({
        "id": id, "body": "Why?", "author": { "username": "eva" }, "system": false,
        "created_at": "2026-01-01T00:00:00.000Z", "updated_at": "2026-01-01T00:00:00.000Z",
    });
    all.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    all
}

#[test]
fn a_conversation_on_a_line_stays_there() {
    let place = |old: Value, new: Value| {
        json!({ "position": { "base_sha": "b", "start_sha": "b", "head_sha": "h", "position_type": "text",
                "old_path": "old.md", "new_path": "new.md", "old_line": old, "new_line": new } })
    };
    let all = json!([
        { "id": "a", "notes": [note(1, &json!({})), note(2, &json!({ "system": true }))] },
        { "id": "b", "notes": [note(3, &place(json!(4), json!(5))), note(4, &json!({}))] },
        { "id": "c", "notes": [note(5, &place(json!(4), json!(null)))] },
        { "id": "d", "notes": [note(6, &json!({ "internal": true })), note(7, &json!({ "confidential": true }))] },
    ]);
    let all: Vec<Discussion> = serde_json::from_value(all).unwrap();
    let (said, lines) = Discussion::split(all, 1012);
    assert_eq!(said.len(), 1, "neither GitLab's own nor the members' notes");
    assert_eq!((said[0].number(), said[0].author()), (Some(1012), "eva"));
    let read: Vec<_> = lines
        .iter()
        .map(|line| {
            let place = (line.path().as_str(), line.line(), line.side());
            (line.id(), line.in_reply_to_id(), place)
        })
        .collect();
    assert_eq!(
        read,
        [
            (3, None, ("new.md", 5, Side::New)),
            (4, Some(3), ("new.md", 5, Side::New)),
            (5, None, ("old.md", 4, Side::Old)),
        ]
    );
    assert_eq!((lines[1].commit(), lines[1].number()), ("h", Some(1012)));
}
