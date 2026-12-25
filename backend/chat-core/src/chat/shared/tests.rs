//! The rooms two people are both in, against a homeserver that knows two.

use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{json, Value};

use super::super::{ChatError, Homeserver, Reply, Service};

/// Matus and Eva share the lobby and a direct chat; Matus has a room of his
/// own and a space besides.
struct Two;

impl Two {
    fn state(path: &str) -> Option<Value> {
        let known = [
            ("!lobby/state/m.room.name", json!({ "name": "Lobby" })),
            ("!family/state/m.room.create", json!({ "type": "m.space" })),
            ("!lobby/state/m.room.create", json!({})),
            ("!pair/state/m.room.create", json!({})),
        ];
        let mut known = known.into_iter();
        known
            .find(|(end, _)| path.ends_with(end))
            .map(|(_, body)| body)
    }

    fn answer(path: &str) -> Option<Value> {
        if path.ends_with("/account_data/m.direct") {
            return Some(json!({ "@eva:mattbox.local": ["!pair"] }));
        }
        if path.ends_with("!lobby/messages") {
            return Some(json!({ "chunk": [{ "origin_server_ts": 1_700 }] }));
        }
        if path.ends_with("/messages") {
            return Some(json!({ "chunk": [] }));
        }
        Self::state(path)
    }

    fn reply(body: Option<Value>) -> Reply {
        Reply::build()
            .status(if body.is_some() { 200 } else { 404 })
            .headers(vec![])
            .body(body.unwrap_or(json!({ "errcode": "M_NOT_FOUND" })))
            .done()
    }
}

impl Homeserver for Two {
    fn call(
        &self,
        method: &str,
        path: &str,
        token: &str,
        _: Option<&Value>,
    ) -> Result<Reply, ChatError> {
        assert_eq!((method, token), ("GET", "as-token"));
        let as_eva = path.ends_with("user_id=%40eva%3Amattbox.local");
        let route = path.split('?').next().unwrap().replace("%21", "!");
        if route.ends_with("/joined_rooms") {
            let mut rooms = vec!["!lobby", "!pair", "!family"];
            rooms.push(if as_eva { "!hers" } else { "!his" });
            return Ok(Self::reply(Some(json!({ "joined_rooms": rooms }))));
        }
        assert!(!as_eva, "everything else is asked as the viewer: {path}");
        assert!(!path.contains("%21his") && !path.contains("%21hers"));
        Ok(Self::reply(Self::answer(&route)))
    }
}

#[test]
fn two_people_see_the_rooms_both_are_in_direct_ones_first() {
    let service = Service::new(&Two, "mattbox.local", "as-token".to_string());
    let rooms = service.shared_rooms("matus", "eva").unwrap();
    let seen: Vec<_> = rooms
        .iter()
        .map(|room| (room.id.as_str(), room.name.as_deref(), room.direct, room.at))
        .collect();
    assert_eq!(
        seen,
        [
            ("!pair", None, true, None),
            ("!lobby", Some("Lobby"), false, Some(1_700)),
        ]
    );
}
