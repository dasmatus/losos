//! A board and what its people could do on it.

use crate::records::Permission;
use crate::tracker::LabelColor;
use alloc::string::String;

/// A board as the cloud kept it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    pub id: i64,
    pub title: String,
    pub color: Option<String>,
    pub owner: String,
    /// `owner/name` when it is a repository's board.
    pub repo: Option<String>,
    pub archived: bool,
}

impl Board {
    /// The project's colour, none when the board had none.
    #[must_use]
    pub fn project_color(&self) -> String {
        self.color.as_deref().map_or_default(LabelColor::hashed)
    }

    /// What a member may do in the project: managers run it, editors
    /// write, the rest read.
    #[must_use]
    pub fn role(can_edit: bool, can_manage: bool) -> Permission {
        if can_manage {
            Permission::Admin
        } else if can_edit {
            Permission::Write
        } else {
            Permission::Read
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn members_keep_what_they_could_do() {
        assert_eq!(Board::role(true, true), Permission::Admin);
        assert_eq!(Board::role(false, true), Permission::Admin);
        assert_eq!(Board::role(true, false), Permission::Write);
        assert_eq!(Board::role(false, false), Permission::Read);
    }
}
