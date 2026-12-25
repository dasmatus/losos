//! The book of calls, with a `Duration` as its moment.

use std::format;
use std::string::String;
use std::time::Duration;

use super::*;

mod guests;
mod joining;
mod lasting;
mod roles;
mod starting;

/// The people, calls and rooms of the tests.
struct Sample;

impl Sample {
    fn user(id: &str) -> UserId {
        UserId::parse(id).unwrap()
    }

    fn call(n: u8) -> CallId {
        CallId::new(format!("{n:032x}"))
    }

    fn home() -> &'static str {
        "!abc:mattbox.home.arpa"
    }

    fn room(n: u8) -> String {
        format!("!room{n}:b")
    }

    /// The room's members, as the homeserver would name them.
    fn people(users: &[&str]) -> BTreeSet<UserId> {
        users.iter().map(|id| Self::user(id)).collect()
    }

    fn book(server_name: &str) -> Calls<Duration> {
        Calls::new(server_name, |room| room.starts_with('!'))
    }

    fn now() -> Duration {
        Duration::from_hours(1)
    }
}

impl Calls<Duration> {
    fn len(&self) -> usize {
        self.held.len()
    }

    fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// The call `pid` is in.
    fn call_of(&self, pid: ParticipantId) -> Option<(&CallId, &Call<Duration>)> {
        self.held
            .iter()
            .find(|(_, call)| call.members().contains_key(&pid))
    }
}
