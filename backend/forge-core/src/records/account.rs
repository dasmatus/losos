//! Accounts and the tokens their computers sign in with.

use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct User {
    pub id: i64,
    pub login: String,
    pub full_name: String,
    pub email: String,
    pub is_admin: bool,
    pub created: String,
    /// A program rather than a person (the code reviewer).
    pub is_bot: bool,
    /// A person from another box, by their chat address
    /// (`@eva:kitchenbox.local`); `None` for the people of this box.
    pub matrix_id: Option<String>,
}

impl User {
    /// Whether this is a person from another box.
    #[must_use]
    pub fn is_remote(&self) -> bool {
        self.matrix_id.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Token {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    /// The last eight characters, so the owner can tell two apart.
    pub last_eight: String,
    pub scopes: Vec<String>,
    pub created: String,
    pub last_used: Option<String>,
}
