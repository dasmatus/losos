//! The people of every box joined to the gateway: what its admins do to
//! them, and what is refused. A box takes the whole set over
//! (`losos_people_core::shared_take`).

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};

use losos_people_core::account_name::AccountName;
use losos_people_core::display_name::DisplayName;
use losos_people_core::shared::{SharedPeople, SharedPerson};
use losos_sign_in_core::standing::Rules;
use serde::{Deserialize, Serialize};

use crate::refusal::Refusal;

mod page;
mod roles;

/// The set, and who changed it last.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit(set))]
pub struct Roster {
    #[serde(flatten)]
    set: SharedPeople,
    /// The admin behind the last change, for each box's log.
    #[serde(default)]
    by: String,
}

/// A person to add: `groups` as the page asks for them.
#[derive(Debug, losos_fields::Fields)]
#[fields(build)]
pub struct NewPerson<'a> {
    name: &'a str,
    display_name: &'a str,
    groups: &'a [String],
    /// The hash of their password, and when it was set.
    hash: String,
    at: u64,
}

impl Roster {
    /// Whether the gateway never decided anything about people. Its boxes
    /// are then left as they are.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.set == SharedPeople::default()
    }

    /// Note who made the change.
    pub fn signed(&mut self, by: &str) {
        self.by = by.to_string();
    }

    /// Add a person to every box. On a box that has an account by that name
    /// already, that account becomes this one. `sections` are the parts of
    /// the boxes that can be handed out.
    ///
    /// # Errors
    /// The name is taken or not one, or the access is not one to give.
    pub fn add(&mut self, new: NewPerson<'_>, sections: &BTreeSet<String>) -> Result<(), Refusal> {
        let name = AccountName::check(new.name).map_err(Refusal::Rule)?;
        if self.set.people().contains_key(name) {
            return Err(Refusal::Rule(format!("{name} already has an account")));
        }
        let shown = match new.display_name.trim() {
            "" => name.to_string(),
            given => DisplayName::checked(given)
                .map_err(|why| Refusal::Rule(why.to_string()))?
                .as_str()
                .to_string(),
        };
        let person = SharedPerson::build()
            .display_name(shown)
            .groups(self.groups(new.groups, sections)?)
            .password(new.hash)
            .password_at(new.at)
            .suspended(false)
            .factors_reset(0)
            .done();
        self.set.people_mut().insert(name.to_string(), person);
        Ok(())
    }

    /// Take a person off every box but one they own.
    ///
    /// # Errors
    /// Nobody has that name.
    pub fn remove(&mut self, name: &str) -> Result<(), Refusal> {
        let gone = self.set.people_mut().remove(name);
        gone.map(drop).ok_or_else(|| Self::unknown(name))
    }

    /// Give `name` the access in `groups` in place of what they have.
    ///
    /// # Errors
    /// Nobody has that name, or the access is not one to give.
    pub fn access(
        &mut self,
        name: &str,
        groups: &[String],
        sections: &BTreeSet<String>,
    ) -> Result<(), Refusal> {
        let groups = self.groups(groups, sections)?;
        self.known(name)?.set_groups(groups);
        Ok(())
    }

    /// A new password for `name`, later than every one before it.
    ///
    /// # Errors
    /// Nobody has that name.
    pub fn password(&mut self, name: &str, hash: String, now: u64) -> Result<(), Refusal> {
        let person = self.known(name)?;
        let at = now.max(person.password_at() + 1);
        person.set_password(hash);
        person.set_password_at(at);
        Ok(())
    }

    /// Take over a password `name` set on a box `at` that second, when it is
    /// newer. Says whether it was.
    pub fn newer_password(&mut self, name: &str, hash: &str, at: u64) -> bool {
        let Some(person) = self.set.people_mut().get_mut(name) else {
            return false;
        };
        if at <= person.password_at() {
            return false;
        }
        person.set_password(hash.to_string());
        person.set_password_at(at);
        true
    }

    /// Keep `name` out of every box, or let them in again.
    ///
    /// # Errors
    /// Nobody has that name.
    pub fn suspend(&mut self, name: &str, suspended: bool) -> Result<(), Refusal> {
        self.known(name)?.set_suspended(suspended);
        Ok(())
    }

    /// Take the second factors of `name` away on every box, for someone who
    /// lost their phone.
    ///
    /// # Errors
    /// Nobody has that name.
    pub fn reset_factors(&mut self, name: &str, now: u64) -> Result<(), Refusal> {
        let person = self.known(name)?;
        person.set_factors_reset(now.max(person.factors_reset() + 1));
        Ok(())
    }

    /// The rules of LosOS Login for every box: a second factor for everyone,
    /// and how many days a password lasts.
    ///
    /// # Errors
    /// A password would last longer than a box allows.
    pub fn rules(&mut self, two_factor: bool, password_days: u32) -> Result<(), Refusal> {
        let asked = Rules::new(two_factor, password_days);
        asked
            .check()
            .map_err(|why| Refusal::Rule(why.to_string()))?;
        let rules = self.set.rules_mut();
        *rules.two_factor_mut() = Some(two_factor);
        *rules.password_days_mut() = Some(password_days);
        Ok(())
    }

    fn known(&mut self, name: &str) -> Result<&mut SharedPerson, Refusal> {
        let kept = self.set.people_mut().get_mut(name);
        kept.ok_or_else(|| Self::unknown(name))
    }

    fn unknown(name: &str) -> Refusal {
        Refusal::NoPerson(name.to_string())
    }
}

#[cfg(test)]
mod tests;
