//! Everyone's mail address: their sign-in name at the box's mail domain.
//!
//! Nobody types one. lososd writes it when it adds a person, and writes it
//! again at every start, so a renamed box or a new `losos.mail.domain`
//! moves everyone along. LosOS Mail names its mailboxes the same way.

use super::{MailDomain, People};

impl People {
    /// `$LOSOS_PEOPLE_DOMAIN`, which `modules/identity.nix` sets on every
    /// box, or the same default made from the host's name.
    #[must_use]
    pub fn mail_domain() -> MailDomain {
        let set = std::env::var("LOSOS_PEOPLE_DOMAIN").unwrap_or_default();
        if !set.trim().is_empty() {
            return MailDomain::new(&set);
        }
        let host = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
        MailDomain::new(&format!("{}.home.arpa", host.trim()))
    }

    /// Give everyone who signed up on this box their address at `domain`,
    /// and say whether anything changed. A vouched person keeps the one
    /// their home box gave them.
    /// # Errors
    /// When the people file cannot be read or written.
    pub fn give_addresses(&self, domain: &MailDomain) -> anyhow::Result<bool> {
        self.change(|doc| Ok(doc.give_addresses(domain)))
    }
}
