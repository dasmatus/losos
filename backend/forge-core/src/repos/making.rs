//! Making a repository.

use super::asked_visibility::AskedVisibility;
use crate::access::Refusal;
use crate::git::Signature;
use crate::records::{User, Visibility};
use alloc::format;
use alloc::string::String;
use serde::Deserialize;

/// What a person's call sends.
#[derive(Debug, Clone, Deserialize)]
pub struct NewRepo {
    name: String,
    #[serde(default)]
    description: String,
    private: Option<bool>,
    visibility: Option<String>,
    default_branch: Option<String>,
    #[serde(default)]
    auto_init: bool,
}

impl NewRepo {
    #[must_use]
    pub fn name(&self) -> &str {
        self.name.trim()
    }

    #[must_use]
    pub fn description(&self) -> &str {
        self.description.trim()
    }

    /// Whether it starts with a README.
    #[must_use]
    pub fn auto_init(&self) -> bool {
        self.auto_init
    }

    /// Who may read it: as asked, else as the box makes them.
    ///
    /// # Errors
    /// What [`AskedVisibility::read`] refuses.
    pub fn visibility(&self, private_by_default: bool) -> Result<Visibility, Refusal> {
        let asked = AskedVisibility::read(self.visibility.as_deref(), self.private)?;
        Ok(asked.unwrap_or(Visibility::from_private(private_by_default)))
    }

    #[must_use]
    pub fn branch(&self) -> &str {
        self.default_branch.as_deref().unwrap_or("main")
    }
}

/// What lososd's call sends, for a repository that is to exist.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct EnsureRepo {
    #[serde(default)]
    description: String,
    private: Option<bool>,
    visibility: Option<String>,
    default_branch: Option<String>,
}

impl EnsureRepo {
    #[must_use]
    pub fn description(&self) -> &str {
        self.description.trim()
    }

    /// Who may read it: as asked, else its owner alone.
    ///
    /// # Errors
    /// What [`AskedVisibility::read`] refuses.
    pub fn visibility(&self) -> Result<Visibility, Refusal> {
        let asked = AskedVisibility::read(self.visibility.as_deref(), self.private)?;
        Ok(asked.unwrap_or(Visibility::Private))
    }

    #[must_use]
    pub fn branch(&self) -> &str {
        self.default_branch.as_deref().unwrap_or("main")
    }
}

/// The commit a repository made with a README starts with.
pub struct FirstCommit;

impl FirstCommit {
    #[must_use]
    pub fn readme(name: &str, description: &str) -> String {
        if description.is_empty() {
            format!("# {name}\n")
        } else {
            format!("# {name}\n\n{description}\n")
        }
    }

    /// Who it is by. The login in the address keeps its case, unlike in
    /// [`Signature::of`].
    #[must_use]
    pub fn by(owner: &User) -> Signature {
        let mut signature = Signature::of(owner);
        if owner.email().is_empty() {
            signature.set_email(format!("{}@localhost", owner.login()));
        }
        signature
    }
}

#[cfg(test)]
mod tests;
