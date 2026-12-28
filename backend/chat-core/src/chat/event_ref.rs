//! Which message a chat report is about.

use crate::room_id::RoomId;

/// A chat report's `ref`: `<room ID>/<event ID>`. Room IDs and event IDs
/// never hold a slash, so the first one splits them.
#[derive(losos_fields::Fields, Debug, Clone, Copy, PartialEq, Eq)]
#[fields(copy)]
pub struct EventRef<'a> {
    room: &'a str,
    event: &'a str,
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
mod tests;
