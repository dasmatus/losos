//! What LosOS Tag heard in the rooms its assistants are in, for every
//! thread of lososd. The ring and what is read from it are
//! `losos_ai_core::tag::ring`'s.

use std::sync::{Mutex, MutexGuard, PoisonError};

pub use losos_ai_core::tag::ring::CacheEvent;
use losos_ai_core::tag::ring::Ring;

/// The ring, never written to disk.
#[derive(Default)]
pub struct Cache {
    inner: Mutex<Ring>,
}

impl Cache {
    pub(super) fn ring(&self) -> MutexGuard<'_, Ring> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Remember one message, once, dropping the oldest when full.
    pub fn remember(&self, event: CacheEvent) {
        self.ring().remember(event);
    }

    /// The last messages of one room, newest first.
    pub fn room(&self, room: &str, count: usize) -> Vec<CacheEvent> {
        self.ring().room(room, count).cloned().collect()
    }

    /// The hits for one query, as `(room, marked_snippet)` pairs, one per
    /// message whose text matched, marked the way
    /// [`crate::textsearch::mark`] marks a search result.
    pub fn find(&self, terms: &[String], max: usize) -> Vec<(String, Vec<String>)> {
        self.ring()
            .find(terms, max, |text| crate::textsearch::mark(text, terms, 120))
    }
}
