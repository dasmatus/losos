//! Asking for a token.

use crate::access::{Refusal, Scopes};
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct NewToken {
    name: String,
    scopes: Vec<String>,
    /// Replace a token of the same name instead of refusing (a computer set
    /// up a second time).
    #[serde(default)]
    replace: bool,
}

impl NewToken {
    #[must_use]
    pub fn replace(&self) -> bool {
        self.replace
    }

    /// The name and the scopes it is kept with.
    ///
    /// # Errors
    /// 422 for a name or a scope no token can have.
    pub fn checked(&self) -> Result<(&str, Vec<String>), Refusal> {
        let name = self.name.trim();
        if name.is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control) {
            return Err(Refusal::bad(
                "A token needs a name of at most 100 characters.",
            ));
        }
        let scopes = Scopes::checked(&self.scopes).map_err(Refusal::bad)?;
        Ok((name, scopes))
    }
}

#[cfg(test)]
mod tests;
