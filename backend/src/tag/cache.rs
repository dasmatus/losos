//! What LosOS Tag heard in the rooms its assistants are in: an in-memory
//! ring, never written to disk. An ask reads its own room's last messages
//! from it, and the unified search reads it across rooms.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The ring's bounds.
#[repr(usize)]
#[derive(Clone, Copy)]
pub(crate) enum Bound {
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

impl CacheEvent {
    /// Whether an assistant of LosOS Tag said it.
    fn is_assistants(&self) -> bool {
        self.sender
            .strip_prefix('@')
            .is_some_and(|name| name.starts_with(super::TAG_PREFIX))
    }
}

/// Whose words of a room are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Speakers {
    All,
    /// Everyone but the assistants.
    People,
}

/// The ring. Bodies only, no attachments.
#[derive(Default)]
pub struct Cache {
    inner: Mutex<VecDeque<CacheEvent>>,
}

impl Cache {
    fn events(&self) -> MutexGuard<'_, VecDeque<CacheEvent>> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Remember one message, once, dropping the oldest when full.
    pub fn remember(&self, mut event: CacheEvent) {
        event.text = event
            .text
            .chars()
            .take(Bound::EventChars as usize)
            .collect();
        let mut events = self.events();
        if events.iter().rev().any(|known| known.id == event.id) {
            return;
        }
        if events.len() >= Bound::Events as usize {
            events.pop_front();
        }
        events.push_back(event);
    }

    /// The last messages of one room, newest first.
    pub fn room(&self, room: &str, count: usize) -> Vec<CacheEvent> {
        self.events()
            .iter()
            .rev()
            .filter(|event| event.room == room)
            .take(count)
            .cloned()
            .collect()
    }

    /// What the room said last, one `name: words` line per message and the
    /// oldest first, as an ask in that room reads it.
    pub(crate) fn talk(&self, room: &str, speakers: Speakers) -> String {
        let mut left = Bound::TalkChars as usize;
        let mut lines = Vec::new();
        for event in self.room(room, Bound::TalkEvents as usize) {
            if speakers == Speakers::People && event.is_assistants() {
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

    /// The hits for one query, as `(room, marked_snippet)` pairs, one per
    /// message whose text matched, marked the way
    /// [`crate::textsearch::mark`] marks a search result.
    pub fn find(&self, terms: &[String], max: usize) -> Vec<(String, Vec<String>)> {
        let wanted: Vec<String> = terms.iter().map(|term| term.to_lowercase()).collect();
        self.events()
            .iter()
            .rev()
            .filter(|event| {
                let text = event.text.to_lowercase();
                wanted.iter().any(|term| text.contains(term))
            })
            .take(max)
            .map(|event| {
                (
                    event.room.clone(),
                    crate::textsearch::mark(&event.text, terms, 120),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let cache = Cache::default();
        cache.remember(said("$1", "!a", "eva", "hello"));
        cache.remember(said("$1", "!a", "eva", "hello"));
        assert_eq!(cache.room("!a", 9).len(), 1);
    }

    #[test]
    fn a_room_is_read_in_the_order_it_was_said_and_alone() {
        let cache = Cache::default();
        cache.remember(said("$1", "!a", "eva", "the freeze is on Friday"));
        cache.remember(said("$2", "!b", "eva", "elsewhere"));
        cache.remember(said("$3", "!a", "Scribe", "noted"));
        assert_eq!(
            cache.talk("!a", Speakers::All),
            "eva: the freeze is on Friday\nScribe: noted"
        );
        assert_eq!(cache.talk("!c", Speakers::All), "");
    }

    #[test]
    fn a_long_room_gives_its_newest_messages() {
        let cache = Cache::default();
        for number in 0..10 {
            cache.remember(said(&format!("${number}"), "!a", "eva", &"x".repeat(900)));
        }
        cache.remember(said("$last", "!a", "eva", "the newest"));
        let talk = cache.talk("!a", Speakers::All);
        assert!(talk.ends_with("the newest"));
        assert!(talk.chars().count() <= Bound::TalkChars as usize + 10);
    }
}
