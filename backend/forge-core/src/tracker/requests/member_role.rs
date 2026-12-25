//! What a member of a project may do in it.

use crate::access::Refusal;
use crate::records::Permission;
use alloc::string::String;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct MemberRole {
    pub role: String,
}

impl MemberRole {
    /// # Errors
    /// When it is not one of the three.
    pub fn permission(&self) -> Result<Permission, Refusal> {
        Permission::parse(&self.role).ok_or_else(|| Refusal::bad("A role is read, write or admin."))
    }
}

#[cfg(test)]
mod tests;
