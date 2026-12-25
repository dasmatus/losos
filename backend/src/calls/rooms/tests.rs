use super::*;
use serde_json::{json, Value};

/// A homeserver with one room, `!r:b`, that Eva and Jan joined.
struct Home;

impl Homeserver for Home {
    fn call(
        &self,
        _: &str,
        path: &str,
        token: &str,
        _: Option<&Value>,
    ) -> Result<Reply, ChatError> {
        let user = match token {
            "eva-token" => "@eva:b",
            "jan-token" => "@jan:b",
            "mallory-token" => "@mallory:b",
            "down" => return Err(ChatError::NotUp),
            _ => return Ok(reply(401, json!({ "errcode": "M_UNKNOWN_TOKEN" }))),
        };
        if path == "/_matrix/client/v3/account/whoami" {
            return Ok(reply(200, json!({ "user_id": user })));
        }
        assert_eq!(path, "/_matrix/client/v3/rooms/%21r%3Ab/joined_members");
        if user == "@mallory:b" {
            return Ok(reply(403, json!({ "errcode": "M_FORBIDDEN" })));
        }
        Ok(reply(
            200,
            json!({ "joined": { "@eva:b": {}, "@jan:b": {} } }),
        ))
    }
}

fn reply(status: u16, body: Value) -> Reply {
    Reply::build()
        .status(status)
        .headers(Vec::new())
        .body(body)
        .done()
}

fn synapse() -> Synapse {
    Synapse {
        homeserver: Box::new(Home),
    }
}

fn user(s: &str) -> UserId {
    UserId::parse(s).unwrap()
}

#[test]
fn a_member_gets_the_rooms_members() {
    let members = synapse()
        .joined("!r:b", &user("@eva:b"), "eva-token")
        .unwrap();
    assert_eq!(members, BTreeSet::from([user("@eva:b"), user("@jan:b")]));
}

#[test]
fn someone_outside_the_room_is_refused() {
    let asked = synapse().joined("!r:b", &user("@mallory:b"), "mallory-token");
    assert_eq!(asked, Err(Refusal::NotInRoom));
}

#[test]
fn a_token_must_be_the_signed_in_persons() {
    let s = synapse();
    // Mallory signed in, holding Eva's token: not her token.
    assert_eq!(
        s.joined("!r:b", &user("@mallory:b"), "eva-token"),
        Err(Refusal::Unauthenticated)
    );
    assert_eq!(
        s.joined("!r:b", &user("@eva:b"), "nobody"),
        Err(Refusal::Unauthenticated)
    );
    assert_eq!(
        s.joined("!r:b", &user("@eva:b"), ""),
        Err(Refusal::Unauthenticated)
    );
    assert_eq!(
        s.joined("!r:b", &user("@eva:b"), "a\r\nb"),
        Err(Refusal::Unauthenticated)
    );
}

#[test]
fn a_quiet_homeserver_lets_nobody_in() {
    assert_eq!(
        synapse().joined("!r:b", &user("@eva:b"), "down"),
        Err(Refusal::HomeserverDown)
    );
}
