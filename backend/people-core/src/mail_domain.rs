//! Everyone's mail address: their sign-in name at the box's mail domain.
//! Nobody types one. LosOS Mail names its mailboxes the same way.

use alloc::format;
use alloc::string::String;

use crate::document::Document;

/// The part of every address after the `@`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailDomain(String);

impl MailDomain {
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

impl Document {
    /// Give everyone who signed up on this box their address at `domain`,
    /// and say whether anything changed. A vouched person keeps the one
    /// their home box gave them.
    pub fn give_addresses(&mut self, domain: &MailDomain) -> bool {
        let mut changed = false;
        for (name, record) in self.users_mut() {
            let address = domain.address(name);
            if record.vouched_sequence() == 0 && *record.email() != address {
                record.set_email(address);
                changed = true;
            }
        }
        changed
    }
}
