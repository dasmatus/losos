//! A caller, and what the records let them do.

use super::{Refusal, Scopes};
use crate::records::{Permission, Repo, Token, User, Visibility};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who {
    Nobody,
    Person(User),
    /// The admin token. lososd uses it to make accounts and repositories.
    Admin,
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, set(scopes))]
pub struct Caller {
    who: Who,
    /// `None` for a person LosOS Login signed in, and for the administrator:
    /// no token limits them. A token's scopes otherwise.
    scopes: Option<Vec<String>>,
}

impl Caller {
    #[must_use]
    pub fn nobody() -> Caller {
        Caller {
            who: Who::Nobody,
            scopes: None,
        }
    }

    #[must_use]
    pub fn person(user: User) -> Caller {
        Caller {
            who: Who::Person(user),
            scopes: None,
        }
    }

    #[must_use]
    pub fn with_token(user: User, token: &Token) -> Caller {
        Caller {
            who: Who::Person(user),
            scopes: Some(token.scopes().clone()),
        }
    }

    #[must_use]
    pub fn admin() -> Caller {
        Caller {
            who: Who::Admin,
            scopes: None,
        }
    }

    #[must_use]
    pub fn user(&self) -> Option<&User> {
        match &self.who {
            Who::Person(user) => Some(user),
            _ => None,
        }
    }

    /// Whether nothing says who this is: no person and no administrator.
    #[must_use]
    pub fn is_nobody(&self) -> bool {
        matches!(self.who, Who::Nobody)
    }

    #[must_use]
    pub fn is_site_admin(&self) -> bool {
        match &self.who {
            Who::Admin => true,
            Who::Person(user) => user.is_admin() && self.allows("admin", true),
            Who::Nobody => false,
        }
    }

    /// Whether the token (if any) lets this caller read or write `family`.
    #[must_use]
    pub fn allows(&self, family: &str, write: bool) -> bool {
        match &self.scopes {
            None => true,
            Some(scopes) => Scopes::allow(scopes, family, write),
        }
    }

    /// The account whose share of `repo` decides what this caller may do
    /// there, for the server to look up. `None` when the share changes
    /// nothing: the owner, an administrator, nobody.
    #[must_use]
    pub fn share_of(&self, repo: &Repo) -> Option<i64> {
        self.user()
            .filter(|user| user.is_remote() || (user.id() != repo.owner_id() && !user.is_admin()))
            .map(User::id)
    }

    /// What this caller may do in `repo`, before the token's scopes. A
    /// public repository reads for anyone, an internal one for every
    /// account on the box; past that it is ownership and `shared`, what
    /// the owner gave the account [`Caller::share_of`] names.
    #[must_use]
    pub fn permission(&self, repo: &Repo, shared: Permission) -> Permission {
        let read_if = |open: bool| {
            if open {
                Permission::Read
            } else {
                Permission::None
            }
        };
        match &self.who {
            Who::Admin => Permission::Admin,
            Who::Nobody => read_if(repo.visibility() == Visibility::Public),
            // A person from another box: what the owner gave them, and
            // public repositories. "Internal" means the people of this box.
            Who::Person(user) if user.is_remote() => {
                shared.max(read_if(repo.visibility() == Visibility::Public))
            }
            Who::Person(user) if user.id() == repo.owner_id() || user.is_admin() => {
                Permission::Admin
            }
            Who::Person(_) => shared.max(read_if(repo.visibility() != Visibility::Private)),
        }
    }

    /// The branches a person from another box may push to in a repository
    /// they may only read: `refs/heads/<their login>/`, where they keep
    /// what their pull requests ask for. `None` for everyone else.
    /// `permission` is what [`Caller::permission`] said.
    #[must_use]
    pub fn own_branches(&self, permission: Permission) -> Option<String> {
        let user = self.user().filter(|user| user.is_remote())?;
        (permission == Permission::Read && self.allows("repository", true))
            .then(|| format!("refs/heads/{}/", user.login()))
    }

    /// What this caller may do with the code (clone, push, settings):
    /// `permission`, with the token's scopes applied.
    #[must_use]
    pub fn repo_access(&self, permission: Permission) -> Permission {
        if permission >= Permission::Write && !self.allows("repository", true) {
            if self.allows("repository", false) {
                Permission::Read
            } else {
                Permission::None
            }
        } else if permission >= Permission::Read && !self.allows("repository", false) {
            Permission::None
        } else {
            permission
        }
    }

    /// The person whose first push may make a repository under `owner`:
    /// only in their own namespace, and only with a token that may push.
    #[must_use]
    pub fn may_make_under(&self, owner: &str) -> Option<&User> {
        self.user().filter(|user| {
            user.login().eq_ignore_ascii_case(owner) && self.allows("repository", true)
        })
    }

    /// The answer about a repository that is not there. Nobody is asked who
    /// they are instead of being told whether it exists.
    #[must_use]
    pub fn finds_nothing(&self) -> Refusal {
        if self.is_nobody() {
            Refusal::sign_in("Sign in to see this repository.")
        } else {
            Refusal::missing("repository")
        }
    }

    /// The answer to a caller whose `access` is less than git needs.
    #[must_use]
    pub fn falls_short(&self, access: Permission) -> Refusal {
        if self.is_nobody() {
            Refusal::sign_in("Sign in to use this repository.")
        } else if access == Permission::None {
            Refusal::missing("repository")
        } else {
            Refusal::forbidden("You may read this repository but not push to it.")
        }
    }
}

#[cfg(test)]
mod tests;
