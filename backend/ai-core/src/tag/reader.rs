//! Who a search or an ask reads for, and which of the box's data is theirs
//! to read. The unified search and every ask cut their hits by it before
//! the areas grade what is left, so a person never reads past their own
//! rights through LosOS Tag.

use alloc::collections::BTreeSet;
use alloc::string::String;

use super::{Area, TagName, Visibility};

/// The person a search runs for, with what LosOS Cloud, LosOS Repos and
/// LosOS Chat would show them themselves.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reader {
    /// Their LosOS Login name, or `admin` for the spare key.
    pub name: String,
    /// An administrator reads every repository, as `/api/repos/text` does.
    pub admin: bool,
    /// The owner, whose LosOS Cloud files the cloud index holds.
    pub owner: bool,
    /// The rooms they have joined; a room's messages read only for these.
    pub rooms: BTreeSet<String>,
}

impl Reader {
    /// The spare key: the box's own owner, with no rooms of its own.
    #[must_use]
    pub fn spare() -> Self {
        Reader {
            name: "admin".into(),
            admin: true,
            owner: true,
            rooms: BTreeSet::new(),
        }
    }

    /// Whether the owner's LosOS Cloud files read for them.
    #[must_use]
    pub fn reads_cloud(&self) -> bool {
        self.owner
    }

    /// Whether a repository of `owner` reads for them: their own, or any
    /// for an administrator.
    #[must_use]
    pub fn reads_repo(&self, owner: &str) -> bool {
        self.admin || owner == self.name
    }

    /// Whether a room's messages read for them: only a room they joined.
    #[must_use]
    pub fn reads_room(&self, room: &str) -> bool {
        self.rooms.contains(room)
    }

    /// Whether an area's grade lets them in at all: a private area reads
    /// only for its own person, whatever clearance a tag was given.
    #[must_use]
    pub fn reads_area(&self, area: Option<&Area>) -> bool {
        area.is_none_or(|area| {
            area.level != Visibility::Private
                || area.owner == self.name
                || area.owner == TagName::Everyone.text()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eva() -> Reader {
        Reader {
            name: "eva".into(),
            rooms: BTreeSet::from(["!garden:b".into()]),
            ..Reader::default()
        }
    }

    fn private_of(owner: &str) -> Area {
        Area {
            kind: "git".into(),
            owner: owner.into(),
            reference: "x/y".into(),
            level: Visibility::Private,
        }
    }

    #[test]
    fn a_person_reads_no_cloud_and_only_their_own_repositories() {
        assert!(!eva().reads_cloud());
        assert!(eva().reads_repo("eva"));
        assert!(!eva().reads_repo("matus"));
        assert!(Reader::spare().reads_cloud());
        assert!(Reader::spare().reads_repo("matus"));
    }

    #[test]
    fn a_room_reads_only_for_its_members() {
        assert!(eva().reads_room("!garden:b"));
        assert!(!eva().reads_room("!owners:b"));
        assert!(!Reader::spare().reads_room("!garden:b"));
    }

    #[test]
    fn a_private_area_reads_only_for_its_own_person() {
        assert!(eva().reads_area(None));
        assert!(eva().reads_area(Some(&private_of("eva"))));
        assert!(eva().reads_area(Some(&private_of("everyone"))));
        assert!(!eva().reads_area(Some(&private_of("matus"))));
        let internal = Area {
            level: Visibility::Internal,
            ..private_of("matus")
        };
        assert!(eva().reads_area(Some(&internal)));
    }
}
