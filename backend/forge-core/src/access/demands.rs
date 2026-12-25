//! What a route asks of its caller before it answers.

use super::{Caller, Refusal};
use crate::records::User;
use alloc::format;

impl Caller {
    /// A person, signed in or with a token.
    ///
    /// # Errors
    /// 401 for anyone else, the administrator's token included.
    pub fn need_person(&self) -> Result<&User, Refusal> {
        self.user()
            .ok_or_else(|| Refusal::sign_in("Sign in, or send a token."))
    }

    /// The box's administrator.
    ///
    /// # Errors
    /// 403 for anyone else.
    pub fn need_admin(&self) -> Result<(), Refusal> {
        if self.is_site_admin() {
            Ok(())
        } else {
            Err(Refusal::forbidden(
                "Only the box's administrator may do this.",
            ))
        }
    }

    /// No token, or one that lets them read or write `family`.
    ///
    /// # Errors
    /// 403, naming what the token does not allow.
    pub fn need_scope(&self, family: &str, write: bool) -> Result<(), Refusal> {
        if self.allows(family, write) {
            Ok(())
        } else {
            Err(Refusal::forbidden(format!(
                "The token does not allow {} {family}.",
                if write { "writing" } else { "reading" }
            )))
        }
    }

    /// Someone, on a box whose owner lets nobody look around
    /// (`require_sign_in`).
    ///
    /// # Errors
    /// 401 for nobody on such a box.
    pub fn may_look(&self, require_sign_in: bool) -> Result<(), Refusal> {
        if require_sign_in && self.is_nobody() {
            Err(Refusal::sign_in("Sign in to use LosOS Repos."))
        } else {
            Ok(())
        }
    }

    /// Sign-in rather than a token: a token cannot mint a token, only a
    /// person signed in through LosOS Login (or lososd for them) can.
    ///
    /// # Errors
    /// 403 for a token.
    pub fn need_sign_in(&self) -> Result<(), Refusal> {
        if self.scopes().is_some() {
            Err(Refusal::forbidden(
                "Make tokens on the LosOS Repos page, signed in.",
            ))
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests;
