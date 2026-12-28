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
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(id, sender, sender_name, text), build)]
pub struct CacheEvent {
    /// The Matrix event id: two assistants in one room hear it once each.
    id: String,
    room: String,
    sender: String,
    sender_name: String,
    text: String,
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
            if speakers == Speakers::People && MatrixUser::new(&event.sender).is_assistant() {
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
mod tests;
