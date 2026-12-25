//! Which repositories a list holds.

use crate::records::{Permission, Repo, Visibility};
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

pub struct Repos;

impl Repos {
    /// A person's own, the ones shared with them, and of `all` the ones the
    /// box shares with everyone on it, each once.
    #[must_use]
    pub fn of_a_person(own: Vec<Repo>, shared: Vec<Repo>, all: Vec<Repo>) -> Vec<Repo> {
        let open = all
            .into_iter()
            .filter(|repo| repo.visibility() != Visibility::Private);
        let mut seen = BTreeSet::new();
        own.into_iter()
            .chain(shared)
            .chain(open)
            .filter(|repo| seen.insert(repo.id()))
            .collect()
    }
}

/// A search over names, owners and descriptions.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RepoSearch {
    #[serde(default, rename = "q")]
    words: String,
    limit: Option<usize>,
}

impl RepoSearch {
    /// Those of `seen` it finds, the last changed first: 50, or as many as
    /// asked for up to 200.
    #[must_use]
    pub fn pick(&self, seen: Vec<(Repo, Permission)>) -> Vec<(Repo, Permission)> {
        let words = self.words.trim().to_lowercase();
        let mut found: Vec<_> = seen
            .into_iter()
            .filter(|(repo, _)| {
                words.is_empty()
                    || repo.name().to_lowercase().contains(&words)
                    || repo.owner().to_lowercase().contains(&words)
                    || repo.description().to_lowercase().contains(&words)
            })
            .collect();
        found.sort_by(|one, other| other.0.updated().cmp(one.0.updated()));
        found.truncate(self.limit.unwrap_or(50).min(200));
        found
    }
}

#[cfg(test)]
mod tests;
