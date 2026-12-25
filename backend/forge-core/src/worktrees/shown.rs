//! A worktree as the API shows it, and who may forget one.

use crate::records::{Permission, Worktree};
use serde_json::{json, Value};

impl Worktree {
    /// The worktree as JSON; `tip` is the commit its branch is on now.
    #[must_use]
    pub fn json(&self, tip: Option<&str>) -> Value {
        json!({
            "id": self.id(),
            "owner": { "login": self.owner() },
            "computer": self.computer(),
            "name": self.name(),
            "branch": self.branch(),
            "head": self.head(),
            // The branch is gone, or moved on from another checkout.
            "branch_exists": tip.is_some(),
            "behind_branch": tip.is_some_and(|tip| tip != *self.head()),
            "updated_at": self.updated(),
        })
    }

    /// Its owner forgets a worktree, or an administrator of the repository.
    #[must_use]
    pub fn may_be_forgotten_by(&self, login: &str, permission: Permission) -> bool {
        *self.owner() == login || permission >= Permission::Admin
    }
}

#[cfg(test)]
mod tests;
