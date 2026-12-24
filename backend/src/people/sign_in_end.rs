//! When a person's sign-ins ended for good. LosOS Login compares it with
//! when a session or a token was made, so disabling or removing an account
//! ends all of them, also the ones nobody used in the meantime.

use super::{Document, People, Person, Record};
use std::sync::PoisonError;

impl Record {
    /// The first second a new sign-in counts from, when all until now end.
    /// Never earlier than `before`, should the clock have gone back.
    fn from_now(before: Option<u64>) -> u64 {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        before.unwrap_or_default().max(now + 1)
    }

    /// Disable or enable the account. Disabling ends its sign-ins, and
    /// enabling it again does not bring them back.
    pub(super) fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled {
            self.sign_ins_from = Some(Self::from_now(self.sign_ins_from));
        }
    }
}

impl Document {
    /// Take `name` out, noting when, for whoever gets the name next.
    pub(super) fn give_up(&mut self, name: &str) {
        if let Some(record) = self.users.remove(name) {
            let ended = Record::from_now(record.sign_ins_from);
            self.removed.insert(name.to_owned(), ended);
        }
    }

    /// What a new account called `name` starts with: the end of the
    /// sign-ins of the account that had the name before, if one did.
    pub(super) fn take_over(&mut self, name: &str) -> Option<u64> {
        self.removed.remove(name)
    }
}

impl People {
    /// The person called `name`, unless they are unknown or disabled, or
    /// what was made for them at `made` (Unix time) ended since.
    ///
    /// # Errors
    /// When the people file cannot be read.
    pub(crate) fn holding(&self, name: &str, made: u64) -> anyhow::Result<Option<Person>> {
        let _one = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(self
            .read()?
            .users
            .get(name)
            .filter(|record| !record.disabled)
            .filter(|record| record.sign_ins_from.is_none_or(|from| made >= from))
            .map(|record| Person {
                name: name.to_owned(),
                display_name: record.displayname.clone(),
                groups: record.groups.clone(),
            }))
    }
}
