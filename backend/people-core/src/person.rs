//! A signed-in person, as every part of the box sees them.

use alloc::string::String;
use alloc::vec::Vec;

use serde::Serialize;

use crate::group::Group;

/// Who is asking: their sign-in name, the name they show, their groups.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, edit(groups), take(name), build)]
pub struct Person {
    name: String,
    display_name: String,
    groups: Vec<String>,
}

impl Person {
    /// Whether they are an administrator.
    #[must_use]
    pub fn is_admin(&self) -> bool {
        Group::Admins.is_in(&self.groups)
    }
}

/// One person as the Users pane lists them: never the password hash.
#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get, take(name, display_name, email), build)]
#[serde(rename_all = "camelCase")]
pub struct Listed {
    name: String,
    display_name: String,
    email: String,
    groups: Vec<String>,
    disabled: bool,
}
