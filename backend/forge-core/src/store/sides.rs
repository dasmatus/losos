//! Which sides each repository of one owner has on disk.

use super::Direction;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The repositories of one owner's folder, by the side found.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Sides {
    gits: BTreeSet<String>,
    stores: BTreeSet<String>,
}

impl Sides {
    /// Take in one name of the folder; what is neither side is passed over.
    pub fn add(&mut self, name: &str) {
        if let Some(base) = name.strip_suffix(".git") {
            self.gits.insert(base.to_string());
        } else if let Some(base) = name.strip_suffix(".speedrun") {
            self.stores.insert(base.to_string());
        }
    }

    /// How each repository's sides are made to agree, by the name of its
    /// `.git`: one that is there is imported, a store without one exported.
    #[must_use]
    pub fn plan(&self) -> Vec<(String, Direction)> {
        self.gits
            .union(&self.stores)
            .map(|base| {
                let direction = if self.gits.contains(base) {
                    Direction::Import
                } else {
                    Direction::Export
                };
                (format!("{base}.git"), direction)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
