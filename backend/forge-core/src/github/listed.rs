//! One page of a list.

use super::Page;
use alloc::vec::Vec;
use serde::de::DeserializeOwned;

/// The entries of one page that this version can read, and whether another
/// page may follow. An entry it cannot read is left out, the rest stay.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get)]
pub struct Listed<T> {
    entries: Vec<T>,
    more: bool,
}

impl<T: DeserializeOwned> Listed<T> {
    /// `None` when `body` is no list.
    #[must_use]
    pub fn read(body: &[u8]) -> Option<Listed<T>> {
        let all: Vec<serde_json::Value> = serde_json::from_slice(body).ok()?;
        Some(Listed {
            more: all.len() >= Page::length(),
            entries: all
                .into_iter()
                .filter_map(|one| serde_json::from_value(one).ok())
                .collect(),
        })
    }
}

impl<T> Listed<T> {
    #[must_use]
    pub fn into_entries(self) -> Vec<T> {
        self.entries
    }
}
