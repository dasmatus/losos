//! Everyone's mail address: their sign-in name at the box's mail domain.
//!
//! Nobody types one. lososd writes it when it adds a person, and writes it
//! again at every start, so a renamed box or a new `losos.mail.domain`
//! moves everyone along. LosOS Mail names its mailboxes the same way.

use std::sync::PoisonError;

use super::People;

/// The part of every address after the `@`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailDomain(String);

impl MailDomain {
    /// `$LOSOS_PEOPLE_DOMAIN`, which `modules/identity.nix` sets on every
    /// box, or the same default made from the host's name.
    #[must_use]
    pub fn from_env() -> MailDomain {
        let set = std::env::var("LOSOS_PEOPLE_DOMAIN").unwrap_or_default();
        if !set.trim().is_empty() {
            return MailDomain::new(&set);
        }
        let host = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
        MailDomain::new(&format!("{}.home.arpa", host.trim()))
    }

    #[must_use]
    pub fn new(domain: &str) -> MailDomain {
        MailDomain(domain.trim().to_ascii_lowercase())
    }

    /// The address of the person who signs in as `name`.
    #[must_use]
    pub fn address(&self, name: &str) -> String {
        format!("{name}@{}", self.0)
    }
}

impl People {
    /// Give everyone who signed up on this box their address at `domain`,
    /// and say whether anything changed. A vouched person keeps the one
    /// their home box gave them.
    /// # Errors
    /// When the people file cannot be read or written.
    pub fn give_addresses(&self, domain: &MailDomain) -> anyhow::Result<bool> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doc = self.read()?;
        let mut changed = false;
        for (name, record) in &mut doc.users {
            let address = domain.address(name);
            if record.vouched_sequence == 0 && record.email != address {
                record.email = address;
                changed = true;
            }
        }
        if changed {
            self.write(&doc)?;
        }
        Ok(changed)
    }
}
