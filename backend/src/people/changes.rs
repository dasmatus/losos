//! Changes to the people file: `losos-people-core` decides, this reads,
//! writes and tells the Windows shares.

use std::collections::BTreeMap;
use std::sync::PoisonError;

use losos_people_core::display_name::DisplayName;
use losos_people_core::vouch::Vouched;

use super::{hash_password, now, AccountName, Document, NewAccount, People, RingCrypto, Secret};

impl People {
    /// Make one change under the lock. `change` says whether there is
    /// anything to write, and so does the answer.
    pub(super) fn change(
        &self,
        change: impl FnOnce(&mut Document) -> anyhow::Result<bool>,
    ) -> anyhow::Result<bool> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doc = self.read()?;
        let changed = change(&mut doc)?;
        if changed {
            self.write(&doc)?;
        }
        Ok(changed)
    }

    /// Take `name` out of the file ([`Document::remove`]). Their accounts in
    /// LosOS Cloud and LosOS Repos, and the files in them, stay where they
    /// are.
    pub(crate) fn remove(&self, name: &str, by: Option<&str>) -> anyhow::Result<()> {
        self.change(|doc| Ok(doc.remove(name, by, now()).map(|()| true)?))
            .map(drop)
    }

    /// [`Document::set_access`].
    pub(crate) fn set_access(
        &self,
        name: &str,
        groups: &[String],
        by: Option<&str>,
    ) -> anyhow::Result<()> {
        self.change(|doc| Ok(doc.set_access(name, groups, by).map(|()| true)?))
            .map(drop)
    }

    /// Disable or enable `name`'s account: LosOS Login, which reads the
    /// file on every request, stops letting them in at once.
    pub(crate) fn set_disabled(
        &self,
        name: &str,
        disabled: bool,
        by: Option<&str>,
    ) -> anyhow::Result<()> {
        self.change(|doc| Ok(doc.set_disabled(name, disabled, by, now())?))
            .map(drop)
    }

    /// Add `name` with `groups`. Refuses a name already taken.
    /// # Errors
    /// When the name is taken or the file cannot be written.
    pub fn add(
        &self,
        name: &str,
        display_name: &str,
        email: &str,
        secret: &Secret,
        groups: &[&str],
    ) -> anyhow::Result<()> {
        let name = AccountName::check(name).map_err(|e| anyhow::anyhow!(e))?;
        let hash = hash_password(secret)?;
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doc = self.read()?;
        doc.add(
            &NewAccount::build()
                .name(name)
                .display_name(display_name)
                .email(email)
                .hash(&hash)
                .groups(groups)
                .done(),
        )?;
        self.write(&doc)?;
        self.learn_windows(&doc, name, secret);
        Ok(())
    }

    /// Apply a checked assertion: make the account with a password nobody
    /// knows, or update its groups and sequence ([`Document::vouch`]).
    pub(crate) fn vouch(
        &self,
        name: &str,
        display_name: &str,
        email: &str,
        groups: &[String],
        sequence: u64,
        by: Option<&str>,
    ) -> anyhow::Result<()> {
        let vouched = Vouched::checked(name, display_name, email, groups, sequence, by)?;
        self.change(|doc| doc.vouch(vouched, &RingCrypto).map(|()| true))
            .map(drop)
    }

    /// Put `name` in `group` if they are not in it yet. Writes nothing when
    /// they are, so calling it on every start costs a read.
    pub(crate) fn ensure_group(&self, name: &str, group: &str) -> anyhow::Result<()> {
        self.change(|doc| doc.ensure_group(name, group)).map(drop)
    }

    /// Put each person in exactly the marks `marks` names for them (none
    /// for a person it leaves out). Writes only when something changes, and
    /// says whether it did.
    pub(crate) fn set_marks(
        &self,
        marks: &BTreeMap<String, Vec<&'static str>>,
    ) -> anyhow::Result<bool> {
        self.change(|doc| Ok(doc.set_marks(marks)))
    }

    /// The name a person shows, from their own account.
    pub(crate) fn set_display_name(&self, name: &str, display_name: &str) -> anyhow::Result<()> {
        let shown = DisplayName::checked(display_name)?;
        self.change(|doc| Ok(doc.set_display_name(name, shown).map(|()| true)?))
            .map(drop)
    }

    /// Replace `name`'s password.
    /// # Errors
    /// When the person is unknown or the file cannot be written.
    pub fn set_password(&self, name: &str, secret: &Secret) -> anyhow::Result<()> {
        let hash = hash_password(secret)?;
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doc = self.read()?;
        doc.set_password(name, hash)?;
        self.write(&doc)?;
        self.learn_windows(&doc, name, secret);
        Ok(())
    }
}
