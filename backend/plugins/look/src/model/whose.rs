//! Whose look it is: the box's or one person's.

use super::{is_person_name, Invalid};
use alloc::string::{String, ToString};

/// Whose background a call reads and changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Whose {
    /// The box's own: the spare key's, and anyone's who is not a person.
    Box,
    /// A person's. `owner` is membership of `losos-owner`, which is who
    /// inherits the box's own background.
    Person { name: String, owner: bool },
}

impl Whose {
    /// The group the claim puts the first person in (`backend/src/people.rs`).
    #[must_use]
    pub fn owner_group() -> &'static str {
        "losos-owner"
    }

    /// From the caller the host names. A person whose name is not one the
    /// people file could hold is refused rather than written as a path.
    ///
    /// # Errors
    /// Why it was refused, or why the store failed.
    pub fn of(principal: &losos_plugin::Principal) -> Result<Whose, Invalid> {
        match principal {
            losos_plugin::Principal::Person(p) => {
                if !is_person_name(&p.name) {
                    return Err(Invalid::new("that is not a sign-in name".to_string()));
                }
                Ok(Whose::Person {
                    name: p.name.clone(),
                    owner: p.groups.iter().any(|g| g == Self::owner_group()),
                })
            }
            _ => Ok(Whose::Box),
        }
    }

    pub(super) fn name(&self) -> Option<&str> {
        match self {
            Whose::Box => None,
            Whose::Person { name, .. } => Some(name),
        }
    }

    /// Whether this is the person called `name`.
    #[must_use]
    pub fn name_is(&self, name: &str) -> bool {
        self.name() == Some(name)
    }
}
