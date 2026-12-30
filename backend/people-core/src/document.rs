//! The people file's contents and what is read from it. Changes are in
//! [`crate::membership`], [`crate::access`], [`crate::vouch`] and
//! [`crate::display_name`].

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::group::Group;
use crate::password::Secret;
use crate::password_hash::PasswordHash;
use crate::person::{Listed, Person};
use crate::record::Record;
use crate::refused::Refused;

/// Everyone who may sign in, by sign-in name.
#[derive(Debug, Default, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(users, shared), edit)]
pub struct Document {
    #[serde(default)]
    users: BTreeMap<String, Record>,
    /// When a removed name was given up, so an account made under it later
    /// does not take over its sign-ins.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    removed: BTreeMap<String, u64>,
    /// What this box last took over from the edge gateway it joined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shared: Option<TakenOver>,
}

/// Which gateway, and the digest of the set it sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct TakenOver {
    gateway: String,
    digest: String,
    /// The custom roles that came with it, by id.
    #[serde(default)]
    roles: Vec<String>,
}

impl Document {
    /// Whether anyone enabled is an administrator.
    #[must_use]
    pub fn has_admin(&self) -> bool {
        self.users
            .values()
            .any(|record| !record.disabled() && record.is_in(Group::Admins))
    }

    /// Everyone, by name.
    #[must_use]
    pub fn list(&self) -> Vec<Listed> {
        self.users
            .iter()
            .map(|(name, record)| record.listed(name))
            .collect()
    }

    /// The record of `name`, unless they are unknown or disabled.
    #[must_use]
    pub fn enabled(&self, name: &str) -> Option<&Record> {
        self.users.get(name).filter(|record| !record.disabled())
    }

    /// The person signed in as `name`, unless they are unknown or disabled.
    #[must_use]
    pub fn person(&self, name: &str) -> Option<Person> {
        self.enabled(name).map(|record| record.person(name))
    }

    /// The person called `name`, unless what was made for them at `made`
    /// (Unix time) ended since.
    #[must_use]
    pub fn holding(&self, name: &str, made: u64) -> Option<Person> {
        self.enabled(name)
            .filter(|record| record.sign_ins_from().is_none_or(|from| made >= from))
            .map(|record| record.person(name))
    }

    /// Whether `secret` is the password of `name`.
    #[must_use]
    pub fn password_is(&self, name: &str, secret: &Secret) -> bool {
        self.enabled(name)
            .is_some_and(|record| PasswordHash::matches(record.password(), secret))
    }

    /// The record of `name`, to change it.
    pub(crate) fn known(&mut self, name: &str) -> Result<&mut Record, Refused> {
        self.users
            .get_mut(name)
            .ok_or_else(|| Refused::Unknown(name.to_string()))
    }

    /// The record of `name`, if `by` may take away from their account:
    /// nobody does it to themselves or to the owner.
    pub(crate) fn within_reach(
        &mut self,
        name: &str,
        by: Option<&str>,
    ) -> Result<&mut Record, Refused> {
        let record = self.known(name)?;
        if by == Some(name) {
            return Err(Refused::Yourself);
        }
        if record.is_in(Group::Owner) {
            return Err(Refused::Owner(name.to_string()));
        }
        Ok(record)
    }

    /// Refuse to leave the box with nobody to run it.
    pub(crate) fn still_has_admin(&self) -> Result<(), Refused> {
        if self.has_admin() {
            Ok(())
        } else {
            Err(Refused::LastAdmin)
        }
    }
}
