//! Sharing a repository with someone.

use crate::access::Refusal;
use crate::matrix::PersonId;
use crate::records::{Permission, Repo, User};
use alloc::format;
use alloc::string::{String, ToString};
use serde::Deserialize;

/// What the call sends: how much they may do, `write` when left out.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CollaboratorAsk {
    pub permission: Option<String>,
}

impl CollaboratorAsk {
    /// The chat address of a person from another box who has no account
    /// here yet, given as `@eva:kitchenbox.local` or as the login it makes.
    ///
    /// # Errors
    /// 404 when `who` is neither.
    pub fn from_another_box(who: &str) -> Result<String, Refusal> {
        let address = if who.starts_with('@') {
            Some(who.to_string())
        } else {
            who.split_once('@')
                .map(|(local, server)| format!("@{local}:{server}"))
        };
        address
            .filter(|address| PersonId::split(address).is_some())
            .ok_or_else(|| Refusal::missing("account"))
    }

    /// What `who` is to get in `repo`.
    ///
    /// # Errors
    /// 422 for the owner, for a level there is none of, and for a person
    /// from another box who would run the repository.
    pub fn level_for(&self, who: &User, repo: &Repo) -> Result<Permission, Refusal> {
        if who.id == repo.owner_id {
            return Err(Refusal::bad("The owner already has every right."));
        }
        let level = Permission::parse(self.permission.as_deref().unwrap_or("write"))
            .ok_or_else(|| Refusal::bad("permission is read, write or admin"))?;
        if who.is_remote() && level == Permission::Admin {
            return Err(Refusal::bad(
                "A person from another box may read or write here, not run the repository.",
            ));
        }
        Ok(level)
    }
}

#[cfg(test)]
mod tests;
