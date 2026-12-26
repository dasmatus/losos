//! The names a call rings under, and who may ring a room.

use serde_json::json;

use super::*;

impl UserId {
    fn eva() -> Self {
        UserId::parse("@eva:b").unwrap()
    }
}

#[test]
fn a_caller_without_a_name_goes_by_their_id() {
    for unnamed in [
        json!({}),
        json!({ "display_name": null }),
        json!({ "display_name": " " }),
    ] {
        let members = json!({ "joined": { "@eva:b": unnamed } });
        assert_eq!(Sign::of_two(&members, &UserId::eva()).caller_name, "eva");
    }
    let members = json!({ "joined": { "@eva:b": { "display_name": "Eva" } } });
    let sign = Sign::of_two(&members, &UserId::eva());
    assert_eq!((sign.caller_name.as_str(), &sign.room_name), ("Eva", &None));
    let sign = sign.in_room(&json!({ "name": "Kitchen" }));
    assert_eq!(sign.caller_name, "Eva");
    assert_eq!(sign.room_name.as_deref(), Some("Kitchen"));
}

#[test]
fn three_people_are_a_group() {
    let two = json!({ "joined": { "@eva:b": {}, "@jan:b": {} } });
    let three = json!({ "joined": { "@eva:b": {}, "@jan:b": {}, "@ota:b": {} } });
    assert!(!Sign::is_group(&two));
    assert!(Sign::is_group(&three));
    assert!(!Sign::is_group(&json!({ "errcode": "M_FORBIDDEN" })));
}

#[test]
fn notifying_a_room_takes_its_level() {
    let may = |levels: Value| Sign::may_notify(&levels, &UserId::eva());
    assert!(!may(json!({})));
    assert!(may(json!({ "users": { "@eva:b": 50 } })));
    assert!(!may(
        json!({ "users": { "@eva:b": 49 }, "users_default": 50 })
    ));
    assert!(may(json!({ "users_default": 50 })));
    assert!(may(json!({ "notifications": { "room": 0 } })));
}

#[test]
fn creators_stand_above_the_levels_from_version_12() {
    let made = |sender: &str, version: &str, also: Value| {
        let content = json!({ "room_version": version, "additional_creators": also });
        let create = json!({ "sender": sender, "content": content });
        Sign::made_by(&create, &UserId::eva())
    };
    assert!(!made("@eva:b", "11", json!([])));
    assert!(made("@eva:b", "12", json!([])));
    assert!(!made("@jan:b", "12", json!([])));
    assert!(made("@jan:b", "12", json!(["@eva:b"])));
    assert!(!made("@eva:b", "org.example.12", json!([])));
}
