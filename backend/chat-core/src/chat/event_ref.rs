//! Which message a chat report is about.

use crate::room_id::RoomId;

/// A chat report's `ref`: `<room ID>/<event ID>`. Room IDs and event IDs
/// never hold a slash, so the first one splits them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventRef<'a> {
    pub room: &'a str,
    pub event: &'a str,
}

impl<'a> EventRef<'a> {
    /// The reference read, or `None` when it names no message.
    #[must_use]
    pub fn parse(reference: &'a str) -> Option<Self> {
        let (room, event) = reference.split_once('/')?;
        let named = RoomId::parse(room).is_some() && event.starts_with('$');
        (named && !event.contains('/')).then_some(Self { room, event })
    }
}

#[cfg(test)]
mod tests {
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
}
