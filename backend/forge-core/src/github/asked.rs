//! What a person's call for an import sends.

use super::{Source, Trouble};
use crate::access::Refusal;
use crate::records::Visibility;
use crate::repos::AskedVisibility;
use alloc::borrow::ToOwned;
use alloc::string::String;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct NewImport {
    address: String,
    token: Option<String>,
    name: Option<String>,
    visibility: Option<String>,
}

impl NewImport {
    /// # Errors
    /// 422 for an address that is no repository on GitHub.
    pub fn source(&self) -> Result<Source, Refusal> {
        Source::parse(&self.address)
            .ok_or_else(|| Refusal::bad("The address is one like https://github.com/owner/name."))
    }

    /// The token, if one was given.
    ///
    /// # Errors
    /// 422 for what cannot be one of GitHub's.
    pub fn token(&self) -> Result<Option<String>, Refusal> {
        match self.token.as_deref().map(str::trim) {
            None | Some("") => Ok(None),
            Some(token) if Source::takes_token(token) => Ok(Some(token.to_owned())),
            Some(_) => Err(Refusal::bad("That is not a GitHub token.")),
        }
    }

    /// What it is to be called here, unless as on GitHub.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
    }

    /// # Errors
    /// 422 for a word that is no visibility.
    pub fn visibility(&self, private_by_default: bool) -> Result<Visibility, Refusal> {
        let asked = AskedVisibility::read(self.visibility.as_deref(), None)?;
        Ok(asked.unwrap_or(Visibility::from_private(private_by_default)))
    }

    /// What the person is told when GitHub did not show the repository.
    #[must_use]
    pub fn refused(trouble: Trouble) -> Refusal {
        Refusal::bad(match trouble {
            Trouble::Missing => {
                "GitHub has no such repository. A private one needs a token that may read it."
            }
            Trouble::Token => "GitHub did not accept the token.",
            Trouble::Limit => {
                "GitHub takes no more questions without a token for now. Give one, or try again in an hour."
            }
            _ => "The box could not reach GitHub.",
        })
    }
}

#[cfg(test)]
mod tests;
