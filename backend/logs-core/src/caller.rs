//! Who is asking for the log, and whether they may read it.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use losos_page::nav::Me;
use losos_people_core::group::Group;

use crate::key::SpareKey;

/// Who is asking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Caller {
    /// Whoever holds the spare key.
    Spare,
    /// The person nginx names, with their groups separated by commas.
    Person {
        name: String,
        groups: String,
    },
    Nobody,
}

impl Caller {
    /// Who sent a request whose headers `header` reads. The spare key comes
    /// first; a person is believed only when LosOS Login names them
    /// (`identity`), and `kept` is the box's own key.
    pub fn read<'a>(
        header: impl Fn(&str) -> &'a str,
        identity: bool,
        kept: Option<&SpareKey>,
    ) -> Self {
        let given = SpareKey::bearer(header("authorization"));
        if given.is_some_and(|given| kept.is_some_and(|kept| kept.opens(given))) {
            return Self::Spare;
        }
        let name = header("remote-user");
        if identity && !name.is_empty() {
            return Self::Person {
                name: name.to_owned(),
                groups: header("remote-groups").to_owned(),
            };
        }
        Self::Nobody
    }

    /// Whether LosOS Login's groups make them an administrator. The spare
    /// key does so by itself.
    #[must_use]
    pub fn admin_by_groups(&self) -> bool {
        match self {
            Self::Spare => true,
            Self::Person { groups, .. } => {
                let groups: Vec<&str> = groups.split(',').map(str::trim).collect();
                Group::Admins.is_in(&groups)
            }
            Self::Nobody => false,
        }
    }

    /// The headers lososd needs to know the same person. `address` is where
    /// they came from, as nginx says.
    #[must_use]
    pub fn headers(&self, address: &str, kept: Option<&SpareKey>) -> Vec<(&'static str, String)> {
        let mut headers = vec![("X-Real-IP", address.to_owned())];
        match (self, kept) {
            (Self::Spare, Some(key)) => {
                headers.push(("Authorization", format!("Bearer {}", key.as_str())));
            }
            (Self::Person { name, groups }, _) => {
                headers.push(("Remote-User", name.clone()));
                headers.push(("Remote-Groups", groups.clone()));
            }
            (Self::Spare | Self::Nobody, _) => {}
        }
        headers
    }

    /// What the page says of them when lososd says nothing.
    #[must_use]
    pub fn me(&self) -> Me {
        let name = match self {
            Self::Person { name, .. } => Some(name.clone()),
            Self::Spare | Self::Nobody => None,
        };
        Me {
            name,
            admin: self.admin_by_groups(),
            spare_key: *self == Self::Spare,
            ..Me::default()
        }
    }
}

#[cfg(test)]
mod tests;
