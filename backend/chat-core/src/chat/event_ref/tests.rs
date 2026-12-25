use super::EventRef;
use alloc::format;

#[test]
fn a_chat_report_names_its_room_and_event() {
    let named = |room, event| Some(EventRef { room, event });
    assert_eq!(
        EventRef::parse("!abc:mattbox/$ev_1-x"),
        named("!abc:mattbox", "$ev_1-x")
    );
    // Room version 12: the id names no server.
    let hashed = "!Nm-jCFJ2koH0EWUp1O-cQBdALxPqbJYVUnshdvZTtw0";
    assert_eq!(
        EventRef::parse(&format!("{hashed}/$ev")),
        named(hashed, "$ev")
    );
    assert_eq!(EventRef::parse("$ev"), None);
    assert_eq!(EventRef::parse("!abc:mattbox/ev"), None);
    assert_eq!(EventRef::parse("abc/$ev"), None);
    assert_eq!(EventRef::parse("!abc:mattbox/$a/b"), None);
}
