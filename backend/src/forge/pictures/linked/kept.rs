//! The pictures of other sites that were read last.

use crate::forge::pictures::Pictures;
use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// One of them.
struct Seen {
    url: String,
    at: Instant,
    picture: Pictures,
}

/// All of them, oldest first.
#[derive(Default)]
pub(super) struct Kept(Mutex<VecDeque<Seen>>);

impl Kept {
    /// The most bytes that are kept.
    const fn most_bytes() -> usize {
        32 * 1024 * 1024
    }

    const fn longest() -> Duration {
        Duration::from_hours(1)
    }

    fn all(&self) -> MutexGuard<'_, VecDeque<Seen>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn get(&self, url: &str) -> Option<Pictures> {
        let mut seen = self.all();
        seen.retain(|one| one.at.elapsed() < Self::longest());
        let one = seen.iter().find(|one| one.url == url)?;
        Some(one.picture.clone())
    }

    pub(super) fn keep(&self, url: String, picture: &Pictures) {
        let mut seen = self.all();
        seen.retain(|one| one.url != url);
        let mut size = seen
            .iter()
            .map(|one| one.picture.bytes.len())
            .sum::<usize>();
        size += picture.bytes.len();
        while size > Self::most_bytes() {
            let Some(oldest) = seen.pop_front() else {
                return;
            };
            size -= oldest.picture.bytes.len();
        }
        seen.push_back(Seen {
            url,
            at: Instant::now(),
            picture: picture.clone(),
        });
    }
}
