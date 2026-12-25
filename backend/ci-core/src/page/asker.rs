//! Who is asking, and what they may do in a repository.

use alloc::borrow::ToOwned;
use alloc::string::String;

use super::Denied;
use crate::edge::RepoInfo;

/// Whoever lososd's `ci` plugin says is asking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asker {
    name: String,
    admin: bool,
}

impl Asker {
    /// The person in a request whose headers `header` reads. The plugin
    /// sets both headers, and an administrator with the spare key has no
    /// name.
    pub fn read<'a>(header: impl Fn(&str) -> &'a str) -> Self {
        Self {
            name: header("x-losos-person").trim().to_owned(),
            admin: header("x-losos-admin").trim() == "1",
        }
    }

    #[must_use]
    pub fn admin(&self) -> bool {
        self.admin
    }

    /// Whom LosOS Repos is asked about; nobody for an administrator, who
    /// needs no leave.
    #[must_use]
    pub fn account(&self) -> &str {
        if self.admin {
            ""
        } else {
            &self.name
        }
    }

    /// Their name for a run's history, `nameless` when they have none.
    #[must_use]
    pub fn named<'a>(&'a self, nameless: &'a str) -> &'a str {
        if self.name.is_empty() {
            nameless
        } else {
            &self.name
        }
    }

    /// What they may do in the repository `info` is about, as LosOS Repos
    /// said it for [`Self::account`]. No answer allows nothing.
    #[must_use]
    pub fn rights(&self, info: Option<&RepoInfo>) -> Rights {
        let may = |allowed: fn(&RepoInfo) -> bool| self.admin || info.is_some_and(allowed);
        Rights {
            read: may(RepoInfo::can_read),
            write: may(RepoInfo::can_write),
        }
    }
}

/// What someone may do in a repository: read, and start or stop runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rights {
    read: bool,
    write: bool,
}

impl Rights {
    #[must_use]
    pub fn can_read(self) -> bool {
        self.read
    }

    #[must_use]
    pub fn can_write(self) -> bool {
        self.write
    }

    /// # Errors
    /// `hidden`, for someone who may not know that it exists.
    pub fn to_read(self, hidden: Denied) -> Result<(), Denied> {
        self.read.then_some(()).ok_or(hidden)
    }

    /// # Errors
    /// `hidden`, or `read_only` for someone who may read it.
    pub fn to_change(self, hidden: Denied, read_only: Denied) -> Result<(), Denied> {
        self.to_read(hidden)?;
        self.write.then_some(()).ok_or(read_only)
    }
}

#[cfg(test)]
mod tests;
