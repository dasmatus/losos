//! A signed-in person, as every part of the box sees them.

use alloc::string::String;
use alloc::vec::Vec;

use serde::Serialize;

use crate::group::Group;

/// Who is asking: their sign-in name, the name they show, their groups.
#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    pub name: String,
    pub display_name: String,
    pub groups: Vec<String>,
}

impl Person {
    /// Whether they are an administrator.
    #[must_use]
    pub fn is_admin(&self) -> bool {
        Group::Admins.is_in(&self.groups)
    }
}

/// One person as the Users pane lists them: never the password hash.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listed {
    pub name: String,
    pub display_name: String,
    pub email: String,
    pub groups: Vec<String>,
    pub disabled: bool,
}
