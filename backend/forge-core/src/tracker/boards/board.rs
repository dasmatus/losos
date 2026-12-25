//! A board and what its people could do on it.

use crate::records::Permission;
use crate::tracker::LabelColor;
use alloc::string::String;

/// A board as the cloud kept it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(id, title, owner, repo, archived), build)]
pub struct Board {
    id: i64,
    title: String,
    color: Option<String>,
    owner: String,
    /// `owner/name` when it is a repository's board.
    repo: Option<String>,
    archived: bool,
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
mod tests;
