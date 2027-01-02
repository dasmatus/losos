//! What a person's call for an import sends.

use super::{About, Address, Source, Token, Trouble};
use crate::access::Refusal;
use crate::records::Visibility;
use crate::repos::AskedVisibility;
use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

/// For one repository, or to see what an address names.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct NewImport {
    address: String,
    token: Option<String>,
    name: Option<String>,
    visibility: Option<String>,
}

impl NewImport {
    /// # Errors
    /// 422 for what is no address.
    pub fn address(&self) -> Result<Address, Refusal> {
        Address::parse(&self.address)
            .ok_or_else(|| Refusal::bad("The address is one like https://gitlab.com/owner/name."))
    }

    /// The token, if one was given.
    #[must_use]
    pub fn token(&self) -> Option<String> {
        let token = self.token.as_deref().map(str::trim)?;
        (!token.is_empty()).then(|| token.to_owned())
    }

    /// # Errors
    /// 422 for a token that cannot be one of the site's.
    pub fn check_token(source: &Source, token: Option<&str>) -> Result<(), Refusal> {
        match token {
            Some(token) if !Token::fits(source, token) => Err(Refusal::bad(format!(
                "That is not a token of {}.",
                super::Site::called(source.host())
            ))),
            _ => Ok(()),
        }
    }

    /// What it is to be called here, unless as there.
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

    /// What the person is told when `site` did not show the repository.
    #[must_use]
    pub fn refused(site: &str, trouble: Trouble) -> Refusal {
        Refusal::bad(match trouble {
            Trouble::Missing => format!(
                "{site} has nothing at that address. A private repository needs a token that may read it."
            ),
            Trouble::Token | Trouble::Closed => format!("{site} did not accept the token."),
            Trouble::Limit | Trouble::Busy => {
                format!("{site} takes no more questions for now. With a token it takes more.")
            }
            _ => format!("{site} did not answer. Try again in a while."),
        })
    }
}

/// For several repositories of one person or group.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct NewImports {
    #[serde(flatten)]
    from: NewImport,
    /// Their names here.
    names: Vec<String>,
}

impl NewImports {
    #[must_use]
    pub const fn from(&self) -> &NewImport {
        &self.from
    }

    #[must_use]
    pub fn wants(&self, name: &str) -> bool {
        self.names.iter().any(|one| one == name)
    }

    /// What one of them may be read by: nothing private there is open here.
    #[must_use]
    pub fn open_to(asked: Visibility, about: &About) -> Visibility {
        if about.private() {
            Visibility::Private
        } else {
            asked
        }
    }

    /// The name each gets here: its own, or with the groups it is in where
    /// two of one profile are called the same.
    #[must_use]
    pub fn names(profile: &Source, all: &[About]) -> Vec<String> {
        let mut taken = BTreeSet::new();
        let name = |about: &About| {
            let source = about.source();
            let own = source.name();
            if taken.insert(own.to_ascii_lowercase()) {
                return own.to_owned();
            }
            let within = source
                .path()
                .strip_prefix(profile.path().as_str())
                .unwrap_or(source.path());
            let long = within.trim_matches('/').replace(['/', '~', '+'], "-");
            taken.insert(long.to_ascii_lowercase());
            long
        };
        all.iter().map(name).collect()
    }
}

#[cfg(test)]
mod tests;
