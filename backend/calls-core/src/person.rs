//! Who is asking: the person LosOS Login signed in, as their Matrix id.
//!
//! nginx hands the SFU the person's name. Their id on this box is
//! `@<name>:<server>`, the id lososd signs chat in with.

use alloc::format;
use alloc::string::String;

use crate::ids::UserId;
use crate::refusal::Refusal;

pub trait Resolve: Send + Sync {
    /// The Matrix id of the person nginx named, if it named one.
    /// # Errors
    /// A refusal when nginx named no one, or no person of this box.
    fn resolve(&self, remote_user: Option<&str>) -> Result<UserId, Refusal>;
}

/// People of this box's homeserver, as LosOS Login names them.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Login {
    server_name: String,
}

impl Resolve for Login {
    fn resolve(&self, remote_user: Option<&str>) -> Result<UserId, Refusal> {
        let name = remote_user
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .ok_or(Refusal::Unauthenticated)?;
        if name.contains(':') || name.contains('@') {
            return Err(Refusal::Unauthenticated);
        }
        UserId::parse(&format!("@{name}:{}", self.server_name))
            .map_err(|_| Refusal::Unauthenticated)
    }
}

#[cfg(test)]
mod tests;
