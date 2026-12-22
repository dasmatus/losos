//! Which calls ring outside chat, and under what names.

use serde_json::{json, Value};

use super::super::super::admit::UserId;
use super::super::super::rings::Sign;
use super::super::{Rooms, Synapse};
use crate::chat::{ChatError, Homeserver, Reply};

/// One room as the homeserver tells of it.
struct Room {
    people: Value,
    levels: Value,
    create: Value,
}

impl Homeserver for Room {
    fn call(&self, _: &str, path: &str, _: &str, _: Option<&Value>) -> Result<Reply, ChatError> {
        let body = match path.rsplit('/').next() {
            Some("joined_members") => json!({ "joined": self.people }),
            Some("m.room.power_levels") => self.levels.clone(),
            Some("m.room.create?format=event") => self.create.clone(),
            Some("m.room.name") => json!({ "name": "Kitchen" }),
            other => panic!("asked for {other:?}"),
        };
        Ok(Reply {
            status: 200,
            headers: Vec::new(),
            body,
        })
    }
}

impl Room {
    fn of_three() -> Self {
        Room {
            people: json!({ "@eva:b": { "display_name": "Eva" }, "@jan:b": {}, "@ota:b": {} }),
            levels: json!({ "users": { "@eva:b": 100 }, "users_default": 0 }),
            create: json!({ "sender": "@jan:b", "content": { "room_version": "11" } }),
        }
    }

    fn sign(self, caller: &str) -> Option<Sign> {
        let synapse = Synapse {
            homeserver: Box::new(self),
        };
        let caller = UserId::parse(caller).unwrap();
        synapse.sign("!r:b", &caller, "token").unwrap()
    }
}

fn sign(caller: &str, room: Option<&str>) -> Sign {
    Sign {
        caller_name: caller.into(),
        room_name: room.map(str::to_owned),
    }
}

#[test]
fn a_chat_of_two_rings_and_needs_no_room_name() {
    let two = |eva: Value| Room {
        people: json!({ "@eva:b": eva, "@jan:b": {} }),
        ..Room::of_three()
    };
    let named = two(json!({ "display_name": "Eva Nováková" }));
    assert_eq!(named.sign("@eva:b"), Some(sign("Eva Nováková", None)));
    let bare = two(json!({ "display_name": null }));
    assert_eq!(bare.sign("@eva:b"), Some(sign("eva", None)));
}

#[test]
fn a_larger_room_rings_for_those_who_may_notify_it() {
    assert_eq!(
        Room::of_three().sign("@eva:b"),
        Some(sign("Eva", Some("Kitchen")))
    );
    assert_eq!(Room::of_three().sign("@ota:b"), None);
    let mut open = Room::of_three();
    open.levels = json!({ "notifications": { "room": 0 } });
    assert_eq!(open.sign("@ota:b"), Some(sign("ota", Some("Kitchen"))));
}

#[test]
fn a_creator_above_the_levels_may_notify() {
    assert_eq!(
        Room::of_three().sign("@jan:b"),
        None,
        "version 11 lists them"
    );
    let mut newer = Room::of_three();
    newer.create = json!({ "sender": "@jan:b", "content": { "room_version": "12" } });
    assert_eq!(newer.sign("@jan:b"), Some(sign("jan", Some("Kitchen"))));
    let mut shared = Room::of_three();
    shared.create = json!({
        "sender": "@eva:b",
        "content": { "room_version": "12", "additional_creators": ["@ota:b"] },
    });
    assert_eq!(shared.sign("@ota:b"), Some(sign("ota", Some("Kitchen"))));
}
