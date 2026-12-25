//! Accounts and the tokens their computers sign in with.

use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get,
    set(full_name, email, matrix_id),
    with(is_admin, matrix_id),
    build
)]
pub struct User {
    id: i64,
    login: String,
    full_name: String,
    email: String,
    is_admin: bool,
    created: String,
    /// A program rather than a person (the code reviewer).
    is_bot: bool,
    /// A person from another box, by their chat address
    /// (`@eva:kitchenbox.local`); `None` for the people of this box.
    matrix_id: Option<String>,
}

impl User {
    /// Whether this is a person from another box.
    #[must_use]
    pub fn is_remote(&self) -> bool {
        self.matrix_id.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Token {
    id: i64,
    user_id: i64,
    name: String,
    /// The last eight characters, so the owner can tell two apart.
    last_eight: String,
    scopes: Vec<String>,
    created: String,
    last_used: Option<String>,
}
