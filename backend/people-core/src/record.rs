//! One person as the people file stores them.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::group::Group;
use crate::person::{Listed, Person};

/// An entry of the people file, under the person's sign-in name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get,
    set(displayname, password, email, groups, vouched_sequence, shared),
    edit(groups),
    build
)]
pub struct Record {
    #[serde(default)]
    disabled: bool,
    displayname: String,
    password: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    groups: Vec<String>,
    /// Sequence of the last signed assertion applied to this account. Zero
    /// for everyone who signed up on this box.
    #[serde(default, rename = "vouchedSequence")]
    vouched_sequence: u64,
    /// Sign-ins from before this second (Unix time) are over, whether or
    /// not they were used since: when the account was last taken away.
    #[serde(
        default,
        rename = "signInsFrom",
        skip_serializing_if = "Option::is_none"
    )]
    sign_ins_from: Option<u64>,
    /// What the edge gateway this box joined last did to the account.
    /// `None` for an account of this box alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shared: Option<SharedMark>,
}

/// An account that comes from the gateway.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, new)]
#[serde(rename_all = "camelCase")]
pub struct SharedMark {
    /// The gateway keeps the person out, whatever this box's moderators say.
    #[serde(default)]
    suspended: bool,
    /// The last time it took their second factors away.
    #[serde(default)]
    factors_reset: u64,
}

impl Record {
    /// Whether the person is in `group`.
    #[must_use]
    pub fn is_in(&self, group: Group) -> bool {
        group.is_in(&self.groups)
    }

    /// The first second a new sign-in counts from, when all until `now` end.
    /// Never earlier than `before`, should the clock have gone back.
    pub(crate) fn from_now(before: Option<u64>, now: u64) -> u64 {
        before.unwrap_or_default().max(now + 1)
    }

    /// Disable or enable the account. Disabling ends its sign-ins, and
    /// enabling it again does not bring them back.
    pub(crate) fn set_disabled(&mut self, disabled: bool, now: u64) {
        self.disabled = disabled;
        if disabled {
            self.sign_ins_from = Some(Self::from_now(self.sign_ins_from, now));
        }
    }

    /// Put the access in `groups` in place of what they have. What is not
    /// access stays ([`Group::outlasts_access`]).
    pub(crate) fn replace_access(&mut self, groups: &[String]) {
        self.groups.retain(|group| Group::outlasts_access(group));
        for group in groups {
            if !self.groups.contains(group) {
                self.groups.push(group.clone());
            }
        }
    }

    /// Whether the gateway keeps the person out.
    pub(crate) fn held_by_gateway(&self) -> bool {
        self.shared.as_ref().is_some_and(SharedMark::suspended)
    }

    /// The person, signed in as `name`.
    #[must_use]
    pub fn person(&self, name: &str) -> Person {
        Person::build()
            .name(name.into())
            .display_name(self.displayname.clone())
            .groups(self.groups.clone())
            .done()
    }

    /// The row of the Users pane for the person called `name`.
    pub(crate) fn listed(&self, name: &str) -> Listed {
        Listed::build()
            .name(name.into())
            .display_name(self.displayname.clone())
            .email(self.email.clone())
            .groups(self.groups.clone())
            .disabled(self.disabled)
            .done()
    }
}
