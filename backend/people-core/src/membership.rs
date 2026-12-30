//! Who has an account: adding, removing, disabling, new passwords.

use alloc::string::{String, ToString};

use crate::document::Document;
use crate::record::Record;
use crate::refused::Refused;

/// An account to make. Its name went through
/// [`crate::account_name::AccountName::check`].
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct NewAccount<'a> {
    name: &'a str,
    display_name: &'a str,
    email: &'a str,
    /// The hash of their password, not the password.
    hash: &'a str,
    groups: &'a [&'a str],
}

impl Document {
    /// Add an account. Refuses a name already taken.
    ///
    /// # Errors
    /// When the name is taken.
    pub fn add(&mut self, new: &NewAccount<'_>) -> Result<(), Refused> {
        if self.users().contains_key(new.name) {
            return Err(Refused::Taken(new.name.to_string()));
        }
        let record = Record::build()
            .disabled(false)
            .displayname(Self::shown_name(new.name, new.display_name))
            .password(new.hash.to_string())
            .email(new.email.to_string())
            .groups(new.groups.iter().map(ToString::to_string).collect())
            .vouched_sequence(0)
            .sign_ins_from(self.take_over(new.name))
            .shared(None)
            .done();
        self.users_mut().insert(new.name.to_string(), record);
        Ok(())
    }

    /// What a person shows: `display_name`, or their sign-in name.
    pub(crate) fn shown_name(name: &str, display_name: &str) -> String {
        match display_name.trim() {
            "" => name.to_string(),
            given => given.to_string(),
        }
    }

    /// Take `name` out. `by` is the person asking, if a person is: nobody
    /// removes themselves, the owner, or the last administrator.
    ///
    /// # Errors
    /// When the removal is refused.
    pub fn remove(&mut self, name: &str, by: Option<&str>, now: u64) -> Result<(), Refused> {
        self.within_reach(name, by)?;
        self.give_up(name, now);
        self.still_has_admin()
    }

    /// Disable or enable `name`'s account, and say whether that changed
    /// anything. Same refusals as [`Document::remove`].
    ///
    /// # Errors
    /// When the change is refused.
    pub fn set_disabled(
        &mut self,
        name: &str,
        disabled: bool,
        by: Option<&str>,
        now: u64,
    ) -> Result<bool, Refused> {
        let record = self.within_reach(name, by)?;
        if !disabled && record.held_by_gateway() {
            return Err(Refused::ByGateway(name.to_string()));
        }
        if record.disabled() == disabled {
            return Ok(false);
        }
        record.set_disabled(disabled, now);
        self.still_has_admin()?;
        Ok(true)
    }

    /// Put `hash` in place of `name`'s password.
    ///
    /// # Errors
    /// When nobody has that name.
    pub fn set_password(&mut self, name: &str, hash: String) -> Result<(), Refused> {
        self.known(name)?.set_password(hash);
        Ok(())
    }

    /// Take `name` out, noting when, for whoever gets the name next.
    pub(crate) fn give_up(&mut self, name: &str, now: u64) {
        if let Some(record) = self.users_mut().remove(name) {
            let ended = Record::from_now(record.sign_ins_from(), now);
            self.removed_mut().insert(name.to_string(), ended);
        }
    }

    /// What a new account called `name` starts with: the end of the
    /// sign-ins of the account that had the name before, if one did.
    pub(crate) fn take_over(&mut self, name: &str) -> Option<u64> {
        self.removed_mut().remove(name)
    }
}
