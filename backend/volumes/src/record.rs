//! What every copy of a volume knows about it.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::block::Size;

/// A volume: its name in the whole mesh, its size and where its copies are.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Record {
    pub name: String,
    /// Random, so a volume made again under an old name is another volume.
    pub id: String,
    pub blocks: u64,
    /// The boxes that hold a copy, by hivemind name, sorted.
    pub boxes: Vec<String>,
}

impl Record {
    /// How many copies are a majority: any two majorities share a box.
    #[must_use]
    pub fn majority(&self) -> usize {
        self.boxes.len() / 2 + 1
    }

    /// The volume's size in bytes.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.blocks.saturating_mul(Size::Block as u64)
    }

    /// Whether `name` may name a volume, and so a file: Docker's own rule,
    /// letters, digits, `_`, `.` and `-`, starting with a letter or digit.
    /// An account's 128 fit with its own name before them.
    #[must_use]
    pub fn valid_name(name: &str) -> bool {
        let first = name.chars().next();
        first.is_some_and(|letter| letter.is_ascii_alphanumeric())
            && name.len() <= 160
            && name
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || "_.-".contains(letter))
    }

    /// Whether `id` may be a volume's id: it names a file too.
    #[must_use]
    pub fn valid_id(id: &str) -> bool {
        let plain = id.chars().all(|letter| letter.is_ascii_alphanumeric());
        plain && (1..=64).contains(&id.len())
    }

    /// Whether a record from another box is one this box can keep. Each box
    /// is named once: they vote, and a majority of them decides a delete.
    #[must_use]
    pub fn valid(&self) -> bool {
        Self::valid_name(&self.name)
            && Self::valid_id(&self.id)
            && self.blocks > 0
            && (1..=5).contains(&self.boxes.len())
            && self.boxes.iter().collect::<BTreeSet<_>>().len() == self.boxes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::Record;

    #[test]
    fn a_name_never_leaves_its_folder() {
        for good in ["db", "app_data", "a.b-c"] {
            assert!(Record::valid_name(good), "{good}");
        }
        for bad in ["", "..", ".hidden", "a/b", "-x", "a b"] {
            assert!(!Record::valid_name(bad) && !Record::valid_id(bad), "{bad}");
        }
    }

    #[test]
    fn a_box_votes_once() {
        let on = |boxes: &[&str]| Record {
            name: "db".into(),
            id: "1".into(),
            blocks: 1,
            boxes: boxes.iter().map(|name| (*name).to_string()).collect(),
        };
        assert!(on(&["alpha", "beta", "gamma"]).valid());
        for bad in [
            &["alpha", "gamma", "gamma"][..],
            &[],
            &["a", "b", "c", "d", "e", "f"],
        ] {
            assert!(!on(bad).valid(), "{bad:?}");
        }
    }
}
