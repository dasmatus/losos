//! Accounts and tokens as the API shows them.

use crate::access::Caller;
use crate::records::{Permission, Token, User};
use serde_json::{json, Value};

pub struct AccountViews;

impl AccountViews {
    /// An account as others see it; the address only for the account itself
    /// and the administrator.
    #[must_use]
    pub fn user(user: &User, viewer: &Caller) -> Value {
        let own = viewer.user().is_some_and(|me| me.id() == user.id()) || viewer.is_site_admin();
        json!({
            "id": user.id(),
            "login": user.login(),
            "full_name": user.full_name(),
            "email": if own { user.email().as_str() } else { "" },
            "is_admin": user.is_admin(),
            "is_bot": user.is_bot(),
            "matrix_id": user.matrix_id(),
            "created": user.created(),
        })
    }

    /// Someone a repository is shared with, and what they may do there.
    #[must_use]
    pub fn collaborator(user: &User, permission: Permission, viewer: &Caller) -> Value {
        let mut doc = Self::user(user, viewer);
        doc["permission"] = json!(permission);
        doc
    }

    /// A token in a list, without its value.
    #[must_use]
    pub fn token(token: &Token) -> Value {
        json!({
            "id": token.id(),
            "name": token.name(),
            "scopes": token.scopes(),
            "last_eight": token.last_eight(),
            "created": token.created(),
            "last_used": token.last_used(),
        })
    }

    /// A token just made, with its `value`, which is shown this once.
    #[must_use]
    pub fn minted(token: &Token, value: &str) -> Value {
        let mut doc = Self::token(token);
        doc["token"] = json!(value);
        doc
    }
}

#[cfg(test)]
mod tests;
