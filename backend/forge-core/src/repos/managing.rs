//! What only a repository's administrators may do to it.

use crate::access::Refusal;
use crate::records::Permission;
use alloc::format;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Managing {
    Change,
    Delete,
    AddPeople,
    RemovePeople,
}

impl Managing {
    fn words(self) -> &'static str {
        match self {
            Managing::Change => "change it",
            Managing::Delete => "delete it",
            Managing::AddPeople => "add people",
            Managing::RemovePeople => "remove people",
        }
    }

    /// Whether `permission` is enough.
    ///
    /// # Errors
    /// 403 for less than an administrator's.
    pub fn by(self, permission: Permission) -> Result<(), Refusal> {
        if permission < Permission::Admin {
            return Err(Refusal::forbidden(format!(
                "Only the repository's administrators may {}.",
                self.words()
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
