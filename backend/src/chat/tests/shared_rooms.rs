//! The rooms two people are both in, against a homeserver that knows two.

use super::*;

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
        known.find(|(end, _)| path.ends_with(end)).map(|(_, v)| v)
    }

    fn answer(path: &str) -> Option<Value> {
        if path.ends_with("/joined_rooms") {
            return None;
        }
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
}

impl Homeserver for Two {
    fn call(
        &self,
        method: &str,
        path: &str,
        token: &str,
        _: Option<&Value>,
    ) -> Result<Reply, ChatError> {
        assert_eq!((method, token), ("GET", AS));
        let as_eva = path.ends_with("user_id=%40eva%3Amattbox.local");
        let route = path.split('?').next().unwrap().replace("%21", "!");
        if route.ends_with("/joined_rooms") {
            let mut rooms = vec!["!lobby", "!pair", "!family"];
            rooms.push(if as_eva { "!hers" } else { "!his" });
            return Ok(fake::FakeState::ok(json!({ "joined_rooms": rooms })));
        }
        assert!(!as_eva, "everything else is asked as the viewer: {path}");
        assert!(!path.contains("%21his") && !path.contains("%21hers"));
        Ok(Self::answer(&route).map_or_else(
            || fake::FakeState::no(404, "M_NOT_FOUND"),
            fake::FakeState::ok,
        ))
    }
}

#[test]
fn two_people_see_the_rooms_both_are_in_direct_ones_first() {
    let rig = rig();
    let config = rig.chat.inner().unwrap().config.clone();
    let chat = Chat::new(config, Box::new(Two), Box::new(rig.gate.clone()));
    let rooms = chat.shared_rooms("matus", "eva").unwrap();
    let seen: Vec<_> = rooms
        .iter()
        .map(|r| (r.id.as_str(), r.name.as_deref(), r.direct, r.at))
        .collect();
    assert_eq!(
        seen,
        [
            ("!pair", None, true, None),
            ("!lobby", Some("Lobby"), false, Some(1_700)),
        ]
    );
    rig.hs.state.lock().unwrap().down = true;
    assert!(rig.chat.shared_rooms("matus", "eva").is_err());
}
