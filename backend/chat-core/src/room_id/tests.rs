use alloc::format;

use super::RoomId;

/// The id Synapse gave a room of version 12 in the LosOS Chat VM test.
fn hashed() -> &'static str {
    "!Nm-jCFJ2koH0EWUp1O-cQBdALxPqbJYVUnshdvZTtw0"
}

#[test]
fn both_shapes_of_id_are_taken() {
    let old = RoomId::parse("!abc:mattbox.local").expect("an id with its server");
    assert_eq!(old.server, Some("mattbox.local"));
    let new = RoomId::parse(hashed()).expect("an id without a server");
    assert_eq!(new.server, None);
}

#[test]
fn what_is_not_a_room_id_is_refused() {
    for id in [
        "",
        "!",
        "!abc",
        "#alias:b",
        "abc:b",
        "!a b:c",
        "!a/b:c",
        &hashed()[1..],
        &format!("{}x", hashed()),
    ] {
        assert!(RoomId::parse(id).is_none(), "{id}");
    }
    assert!(RoomId::parse(&format!("!{}:b", "a".repeat(255))).is_none());
}
