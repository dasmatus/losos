use super::*;
use serde_json::json;

fn member(user: &str, membership: &str) -> Value {
    json!({ "type": "m.room.member", "state_key": user, "content": { "membership": membership } })
}

#[test]
fn a_person_and_one_assistant_are_alone_until_someone_is_invited() {
    let mut rooms = Members::default();
    rooms.seen("!a", &member("@eva:box.local", "join"));
    rooms.seen("!a", &member("@tag-scribe:box.local", "join"));
    let alone = rooms.alone_with("!a", "@eva:box.local");
    assert_eq!(alone.as_deref(), Some("tag-scribe"));
    rooms.seen("!a", &member("@peter:box.local", "invite"));
    assert_eq!(rooms.alone_with("!a", "@eva:box.local"), None);
    rooms.seen("!a", &member("@peter:box.local", "leave"));
    assert!(rooms.alone_with("!a", "@eva:box.local").is_some());
}

#[test]
fn a_room_holds_only_the_assistants_in_it() {
    let mut rooms = Members::default();
    rooms.seen("!a", &member("@tag-scribe:box.local", "invite"));
    assert!(rooms.holds("!a", "tag-scribe"));
    assert!(!rooms.holds("!a", "tag-reviewer"));
    assert!(!rooms.holds("!b", "tag-scribe"));
    rooms.left("!a", "@tag-scribe:box.local");
    assert!(!rooms.holds("!a", "tag-scribe"));
}
