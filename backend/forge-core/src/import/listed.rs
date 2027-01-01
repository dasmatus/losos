//! One page of a list.

use super::Site;
use crate::github::Page;
use alloc::vec::Vec;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// The entries of one page that this version can read, and whether another
/// page may follow. An entry it cannot read is left out, the rest stay.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(more))]
pub struct Listed<T> {
    entries: Vec<T>,
    more: bool,
}

impl<T: DeserializeOwned> Listed<T> {
    /// `None` when `body` is no list.
    #[must_use]
    pub fn read(site: Site, body: &[u8]) -> Option<Listed<T>> {
        let mut body: Value = serde_json::from_slice(body).ok()?;
        let all: Vec<Value> = if site == Site::Bitbucket {
            serde_json::from_value(body.get_mut("values")?.take()).ok()?
        } else {
            serde_json::from_value(core::mem::take(&mut body)).ok()?
        };
        Some(Listed {
            more: match site {
                Site::Bitbucket => body.get("next").is_some(),
                // Its operator says how long a page may be.
                Site::Forgejo => !all.is_empty(),
                _ => all.len() >= Page::length(),
            },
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

#[cfg(test)]
mod tests;
