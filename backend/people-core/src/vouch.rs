//! People another box vouches for, by a signed assertion.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use anyhow::{anyhow, bail};

use crate::account_name::AccountName;
use crate::document::Document;
use crate::group::Group;
use crate::hex::Hex;
use crate::password::Secret;
use crate::password_hash::PasswordHash;
use crate::random::Random;
use crate::record::Record;
use crate::refused::Refused;

/// What an assertion says about a person, checked against the rules that
/// need no people file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vouched {
    name: String,
    display_name: String,
    email: String,
    groups: Vec<String>,
    sequence: u64,
}

impl Vouched {
    /// Check an assertion; `by` is the person asking, if a person is.
    ///
    /// # Errors
    /// When the name or address is unusable, or the assertion reaches for
    /// the asker, the owner or the administrators.
    pub fn checked(
        name: &str,
        display_name: &str,
        email: &str,
        groups: &[String],
        sequence: u64,
        by: Option<&str>,
    ) -> anyhow::Result<Vouched> {
        let name = AccountName::check(name).map_err(|error| anyhow!(error))?;
        if by == Some(name) {
            return Err(Refused::Yourself.into());
        }
        if !email.contains('@') || email.contains(char::is_whitespace) || email.len() > 254 {
            bail!("the assertion does not carry a usable email address");
        }
        if Group::Owner.is_in(groups) {
            return Err(Refused::Owner(name.to_string()).into());
        }
        if Group::Admins.is_in(groups) {
            bail!("an assertion cannot grant the administrators group");
        }
        Ok(Vouched {
            name: name.to_string(),
            display_name: Document::shown_name(name, display_name),
            email: email.to_string(),
            // Marks are this box's own.
            groups: groups
                .iter()
                .filter(|group| !Group::is_mark(group))
                .cloned()
                .collect(),
            sequence,
        })
    }

    /// The account of a person seen for the first time, with a password
    /// nobody knows.
    fn record(self, sign_ins_from: Option<u64>, random: &impl Random) -> anyhow::Result<Record> {
        let unknown = Secret::new(&Hex::random(random, 64)?);
        Ok(Record::build()
            .disabled(false)
            .displayname(self.display_name)
            .password(PasswordHash::make(&unknown, random)?)
            .email(self.email)
            .groups(self.groups)
            .vouched_sequence(self.sequence)
            .sign_ins_from(sign_ins_from)
            .shared(None)
            .done())
    }
}

impl Document {
    /// Apply a checked assertion: make the account, or update its groups
    /// and sequence. Local marks and other local groups stay.
    ///
    /// # Errors
    /// For the owner, the last administrator and a newer sequence.
    pub fn vouch(&mut self, vouched: Vouched, random: &impl Random) -> anyhow::Result<()> {
        let name = vouched.name.clone();
        if let Some(record) = self.users_mut().get_mut(&name) {
            if record.is_in(Group::Owner) {
                return Err(Refused::Owner(name).into());
            }
            if record.vouched_sequence() > vouched.sequence {
                bail!("a newer assertion has already been applied to {name}");
            }
            record.replace_access(&vouched.groups);
            record.set_displayname(vouched.display_name);
            record.set_email(vouched.email);
            record.set_vouched_sequence(vouched.sequence);
        } else {
            let sign_ins_from = self.take_over(&name);
            let record = vouched.record(sign_ins_from, random)?;
            self.users_mut().insert(name, record);
        }
        Ok(self.still_has_admin()?)
    }
}
