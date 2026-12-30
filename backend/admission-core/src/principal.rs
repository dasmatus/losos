//! Who made a call, and what that lets them do.

use alloc::string::{String, ToString};

use losos_people_core::account_name::BoxAccount;
use losos_people_core::directory::Computer;
use losos_people_core::group::Group;
use losos_people_core::person::Person;

/// Who made a call.
#[derive(Debug, Clone)]
pub enum Principal {
    /// The admin token: the claim's reply, the printed spare key, or lososd
    /// replaying a terminal call made with a spare-key token.
    Spare,
    /// Someone LosOS Login signed in, or a terminal call made with their token.
    Person(Person),
    /// The company edge the owner let manage this box, through the box's
    /// own tunnel. It may use the sections `sections.json` lists under
    /// `edge`, and nothing admin.
    Edge,
    /// The LosOS companion in someone's AI tools, as the person who signed
    /// it in: the routes `backend/agents.json` lists as tools, within what
    /// the person may do and let their AI tools do.
    Companion(Person),
    /// A computer's backups, as the person LosOS Login signed them in as:
    /// the one route that makes that person's own credentials.
    Backups(Person),
    /// A LosOS Desktop computer joined to this box, reading the people
    /// list. Nobody.
    Directory(Computer),
}

impl Principal {
    /// The name the audit log has them under.
    #[must_use]
    pub fn audit_name(&self) -> &str {
        match self {
            Self::Spare => "spare-key",
            Self::Person(person) | Self::Companion(person) | Self::Backups(person) => person.name(),
            Self::Edge => "edge",
            Self::Directory(computer) => computer.device(),
        }
    }

    /// Whether they administer the box.
    #[must_use]
    pub fn is_admin(&self) -> bool {
        match self {
            Self::Spare => true,
            // The companion's person is shaped by their grants already.
            Self::Person(person) | Self::Companion(person) => person.is_admin(),
            Self::Edge | Self::Backups(_) | Self::Directory(_) => false,
        }
    }

    /// The person behind the call, when there is one.
    #[must_use]
    pub fn person(&self) -> Option<&Person> {
        match self {
            Self::Spare | Self::Edge | Self::Directory(_) => None,
            Self::Person(person) | Self::Companion(person) | Self::Backups(person) => Some(person),
        }
    }

    /// The LosOS Cloud account a template lands in: the owner's files are
    /// `notshared`'s, everyone else's carry their own name.
    #[must_use]
    pub fn cloud_user(&self) -> String {
        match self.person() {
            Some(person) if !Group::Owner.is_in(person.groups()) => person.name().clone(),
            _ => BoxAccount::NotShared.name().to_string(),
        }
    }
}
