//! The box an admin signs in through: their account there, and which secret
//! the box had when they linked it. A box that lost its place to another
//! machine has another secret, so the link ends with it.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_people_core::hex::Hex;
use serde::{Deserialize, Serialize};

use super::Admins;
use crate::refusal::Refusal;

/// An admin's account on a box.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Home {
    id: String,
    account: String,
    /// SHA-256 of the box's secret.
    secret: String,
}

impl Home {
    fn new(id: &str, account: &str, secret: &str) -> Self {
        Self {
            id: id.to_string(),
            account: account.to_string(),
            secret: Hex::sha256(secret.trim()),
        }
    }

    pub(super) fn id(&self) -> &str {
        &self.id
    }
}

impl Admins {
    /// From now on the person `account` of the box `id` is the admin `name`.
    ///
    /// # Errors
    /// There is no such admin, or that person is another one already.
    pub fn link(
        &mut self,
        name: &str,
        id: &str,
        account: &str,
        secret: &str,
    ) -> Result<(), Refusal> {
        let home = Home::new(id, account, secret);
        let other = self.at_home(id, account, secret);
        if other.is_some_and(|other| other != name) {
            return Err(Refusal::Rule(
                "another admin is linked to that account".to_string(),
            ));
        }
        let admin = self.admins.get_mut(name);
        admin.ok_or_else(|| Self::unknown(name))?.home = Some(home);
        Ok(())
    }

    /// `name` signs in with their password and code only.
    ///
    /// # Errors
    /// There is no such admin.
    pub fn unlink(&mut self, name: &str) -> Result<(), Refusal> {
        let admin = self.admins.get_mut(name);
        admin.ok_or_else(|| Self::unknown(name))?.home = None;
        Ok(())
    }

    /// The admin that the person `account` of the box `id` is.
    #[must_use]
    pub fn at_home(&self, id: &str, account: &str, secret: &str) -> Option<&str> {
        let home = Home::new(id, account, secret);
        let found = self
            .admins
            .iter()
            .find(|(_, admin)| admin.home.as_ref() == Some(&home))?;
        Some(found.0)
    }

    /// The boxes that an admin is linked to, each once.
    #[must_use]
    pub fn homes(&self) -> Vec<&str> {
        let linked = self.admins.values().filter_map(|admin| admin.home.as_ref());
        let mut ids: Vec<&str> = linked.map(Home::id).collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
}

#[cfg(test)]
mod tests;
