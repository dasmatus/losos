//! A worktree as the API shows it, and who may forget one.

use crate::records::{Permission, Worktree};
use serde_json::{json, Value};

impl Worktree {
    /// The worktree as JSON; `tip` is the commit its branch is on now.
    #[must_use]
    pub fn json(&self, tip: Option<&str>) -> Value {
        json!({
            "id": self.id,
            "owner": { "login": self.owner },
            "computer": self.computer,
            "name": self.name,
            "branch": self.branch,
            "head": self.head,
            // The branch is gone, or moved on from another checkout.
            "branch_exists": tip.is_some(),
            "behind_branch": tip.is_some_and(|tip| tip != self.head),
            "updated_at": self.updated,
        })
    }

    /// Its owner forgets a worktree, or an administrator of the repository.
    #[must_use]
    pub fn may_be_forgotten_by(&self, login: &str, permission: Permission) -> bool {
        self.owner == login || permission >= Permission::Admin
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worktree() -> Worktree {
        Worktree {
            id: 3,
            repo_id: 1,
            owner: "matus".into(),
            computer: "laptop".into(),
            name: "fix".into(),
            branch: "fix-backup".into(),
            head: "aaa".into(),
            updated: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn a_worktree_says_whether_its_branch_moved_on() {
        let shown = worktree().json(Some("bbb"));
        assert_eq!(shown["owner"]["login"], "matus");
        assert_eq!(shown["branch_exists"], true);
        assert_eq!(shown["behind_branch"], true);
        assert_eq!(worktree().json(Some("aaa"))["behind_branch"], false);
        let gone = worktree().json(None);
        assert_eq!(gone["branch_exists"], false);
        assert_eq!(gone["behind_branch"], false);
    }

    #[test]
    fn its_owner_or_an_administrator_forgets_it() {
        assert!(worktree().may_be_forgotten_by("matus", Permission::Read));
        assert!(worktree().may_be_forgotten_by("jana", Permission::Admin));
        assert!(!worktree().may_be_forgotten_by("jana", Permission::Write));
    }
}
