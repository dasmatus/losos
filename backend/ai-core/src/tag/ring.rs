//! What LosOS Tag heard in the rooms its assistants are in: the last few
//! thousand messages, in memory only. An ask reads its own room's last ones
//! from it, and the unified search reads it across rooms.

use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::MatrixUser;

/// The ring's bounds.
#[repr(usize)]
#[derive(Debug, Clone, Copy)]
enum Bound {
    /// Messages kept, the oldest first out.
    Events = 4_000,
    /// Characters kept of one message.
    EventChars = 2_000,
    /// Messages of a room an ask is given.
    TalkEvents = 30,
    /// Characters of a room an ask is given, about 1,000 tokens.
    TalkChars = 4_096,
}

/// One message, a person's or an assistant's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheEvent {
    /// The Matrix event id: two assistants in one room hear it once each.
    pub id: String,
    pub room: String,
    pub sender: String,
    pub sender_name: String,
    pub text: String,
}

/// Whose words of a room are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speakers {
    All,
    /// Everyone but the assistants.
    People,
}

/// The ring. Bodies only, no attachments.
#[derive(Debug, Default)]
pub struct Ring {
    events: VecDeque<CacheEvent>,
}

impl Ring {
    /// Remember one message, once, dropping the oldest when full.
    pub fn remember(&mut self, mut event: CacheEvent) {
        if self.events.iter().rev().any(|known| known.id == event.id) {
            return;
        }
        event.text = event
            .text
            .chars()
            .take(Bound::EventChars as usize)
            .collect();
        if self.events.len() >= Bound::Events as usize {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }

    /// The last messages of one room, newest first.
    pub fn room<'a>(&'a self, room: &'a str, count: usize) -> impl Iterator<Item = &'a CacheEvent> {
        self.events
            .iter()
            .rev()
            .filter(move |event| event.room == room)
            .take(count)
    }

    /// What the room said last, one `name: words` line per message and the
    /// oldest first, as an ask in that room reads it.
    #[must_use]
    pub fn talk(&self, room: &str, speakers: Speakers) -> String {
        let mut left = Bound::TalkChars as usize;
        let mut lines = Vec::new();
        for event in self.room(room, Bound::TalkEvents as usize) {
            if speakers == Speakers::People && MatrixUser(&event.sender).is_assistant() {
                continue;
            }
            let line = format!("{}: {}", event.sender_name, event.text);
            let Some(rest) = left.checked_sub(line.chars().count()) else {
                break;
            };
            left = rest;
            lines.push(line);
        }
        lines.reverse();
        lines.join("\n")
    }

    /// The hits for one query, newest first, as `(room, snippet)` pairs, one
    /// per message whose text holds a term. `mark` cuts the snippet out of
    /// the message, the way the caller marks a search result.
    pub fn find(
        &self,
        terms: &[String],
        most: usize,
        mark: impl Fn(&str) -> Vec<String>,
    ) -> Vec<(String, Vec<String>)> {
        let wanted: Vec<String> = terms.iter().map(|term| term.to_lowercase()).collect();
        self.events
            .iter()
            .rev()
            .filter(|event| {
                let text = event.text.to_lowercase();
                wanted.iter().any(|term| text.contains(term))
            })
            .take(most)
            .map(|event| (event.room.clone(), mark(&event.text)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn said(id: &str, room: &str, name: &str, text: &str) -> CacheEvent {
        CacheEvent {
            id: id.into(),
            room: room.into(),
            sender: format!("@{name}:box.local"),
            sender_name: name.into(),
            text: text.into(),
        }
    }

    #[test]
    fn a_message_two_assistants_hear_is_kept_once() {
        let mut ring = Ring::default();
        ring.remember(said("$1", "!a", "eva", "hello"));
        ring.remember(said("$1", "!a", "eva", "hello"));
        assert_eq!(ring.room("!a", 9).count(), 1);
    }

    #[test]
    fn a_room_is_read_in_the_order_it_was_said_and_alone() {
        let mut ring = Ring::default();
        ring.remember(said("$1", "!a", "eva", "the freeze is on Friday"));
        ring.remember(said("$2", "!b", "eva", "elsewhere"));
        ring.remember(said("$3", "!a", "Scribe", "noted"));
        assert_eq!(
            ring.talk("!a", Speakers::All),
            "eva: the freeze is on Friday\nScribe: noted"
        );
        assert_eq!(ring.talk("!c", Speakers::All), "");
    }

    #[test]
    fn a_long_room_gives_its_newest_messages() {
        let mut ring = Ring::default();
        for number in 0..10 {
            ring.remember(said(&format!("${number}"), "!a", "eva", &"x".repeat(900)));
        }
        ring.remember(said("$last", "!a", "eva", "the newest"));
        let talk = ring.talk("!a", Speakers::All);
        assert!(talk.ends_with("the newest"));
        assert!(talk.chars().count() <= Bound::TalkChars as usize + 10);
    }

    #[test]
    fn a_full_ring_lets_the_oldest_go() {
        let mut ring = Ring::default();
        for number in 0..=Bound::Events as usize {
            ring.remember(said(&format!("${number}"), "!a", "eva", "x"));
        }
        assert_eq!(ring.events.len(), Bound::Events as usize);
        assert_eq!(ring.events[0].id, "$1");
    }

    #[test]
    fn a_search_reads_every_room_in_any_case() {
        let mut ring = Ring::default();
        ring.remember(said("$1", "!a", "eva", "The Ferry is late"));
        ring.remember(said("$2", "!b", "eva", "a ferry"));
        ring.remember(said("$3", "!b", "eva", "a train"));
        let found = ring.find(&["FERRY".into()], 9, |text| vec![text.into()]);
        assert_eq!(
            found,
            [
                ("!b".into(), vec!["a ferry".into()]),
                ("!a".into(), vec!["The Ferry is late".into()]),
            ] as [(String, Vec<String>); 2]
        );
        assert_eq!(ring.find(&["ferry".into()], 1, |_| vec![]).len(), 1);
    }
}
