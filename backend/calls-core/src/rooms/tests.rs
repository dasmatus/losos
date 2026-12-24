//! What the homeserver's answers mean for a call.

use serde_json::json;

use super::*;

/// Eva reading an answer.
struct Eva;

impl Eva {
    fn id() -> UserId {
        UserId::parse("@eva:b").unwrap()
    }

    fn members(status: u16, body: &Value) -> Result<BTreeSet<UserId>, Refusal> {
        Answer { status, body }.members(&Self::id())
    }

    fn whoami(status: u16, body: &Value) -> Result<(), Refusal> {
        Answer { status, body }.is_from(&Self::id())
    }
}

#[test]
fn a_token_is_short_and_printable() {
    assert!(Answer::token_ok("syt_eva"));
    assert!(Answer::token_ok(&"x".repeat(512)));
    for bad in ["", "a b", "a\r\nb", "ä", &"x".repeat(513)] {
        assert!(!Answer::token_ok(bad), "{bad:?}");
    }
}

#[test]
fn a_token_is_only_its_owners() {
    assert_eq!(Eva::whoami(200, &json!({ "user_id": "@eva:b" })), Ok(()));
    let refused = Err(Refusal::Unauthenticated);
    assert_eq!(Eva::whoami(200, &json!({ "user_id": "@jan:b" })), refused);
    assert_eq!(Eva::whoami(401, &json!({ "user_id": "@eva:b" })), refused);
    assert_eq!(Eva::whoami(200, &json!({})), refused);
}

#[test]
fn a_room_names_its_members_to_a_member() {
    let both = json!({ "joined": { "@eva:b": {}, "@jan:b": {}, "nonsense": {} } });
    assert_eq!(Eva::members(200, &both).unwrap().len(), 2);
    let others = json!({ "joined": { "@jan:b": {} } });
    assert_eq!(Eva::members(200, &others), Err(Refusal::NotInRoom));
    for (status, why) in [
        (403, Refusal::NotInRoom),
        (404, Refusal::NotInRoom),
        (500, Refusal::HomeserverDown),
    ] {
        assert_eq!(Eva::members(status, &both), Err(why));
    }
}
