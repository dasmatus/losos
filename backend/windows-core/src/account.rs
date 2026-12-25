//! A person as the people file has them, and what their groups say about
//! their share.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::Serialize;

/// The names Samba and LosOS Cloud know people by.
enum Known {
    /// In front of a person's name in Samba. It keeps a person called `root`
    /// or `nginx` from naming a real account.
    Prefix,
    /// The owner's login in LosOS Cloud.
    OwnerLogin,
}

impl Known {
    fn text(&self) -> &'static str {
        match self {
            Self::Prefix => "losos-win-",
            Self::OwnerLogin => "notshared",
        }
    }
}

/// One person as the people file has them.
#[derive(Debug, Clone)]
pub struct Account {
    pub name: String,
    pub display_name: String,
    pub groups: Vec<String>,
    pub disabled: bool,
    /// The argon2id hash LosOS Login checks.
    pub hash: String,
}

impl Account {
    /// The Unix account Samba knows them as.
    #[must_use]
    pub fn user(&self) -> String {
        format!("{}{}", Known::Prefix.text(), self.name)
    }

    /// Whether `name` starts like an account [`Account::user`] made.
    #[must_use]
    pub fn is_user(name: &str) -> bool {
        name.starts_with(Known::Prefix.text())
    }

    /// The person's name in `user`, an account of [`Account::user`].
    #[must_use]
    pub(crate) fn name_of(user: &str) -> &str {
        user.strip_prefix(Known::Prefix.text()).unwrap_or(user)
    }

    /// The share's name for the person `name`. smb.conf gives three names a
    /// meaning of its own.
    #[must_use]
    pub fn share_name(name: &str) -> String {
        if matches!(name, "global" | "homes" | "printers") {
            format!("{name}-files")
        } else {
            name.to_string()
        }
    }
}

/// The groups of the people file that decide about a share.
#[derive(Debug, Clone, Copy)]
pub struct Groups<'names> {
    /// The owner of the box is in this one.
    pub owner: &'names str,
    /// Whoever is in one of these signs in with a second step, which NTLM
    /// cannot ask for, or is held to their own account by a rule.
    pub marks: &'names [&'names str],
}

impl Groups<'_> {
    /// Whether a password alone may not open the share for them.
    #[must_use]
    pub fn held(&self, account: &Account) -> bool {
        let mut groups = account.groups.iter();
        groups.any(|group| self.marks.contains(&group.as_str()))
    }

    /// Whether they may have a share at all.
    #[must_use]
    pub fn may_use(&self, account: &Account) -> bool {
        !account.disabled && !self.held(account)
    }

    /// Their login in LosOS Cloud. The owner's files are the `notshared`
    /// account's, as on every other door (`modules/app-sign-in.nix`).
    #[must_use]
    pub fn login<'account>(&self, account: &'account Account) -> &'account str {
        if account.groups.iter().any(|group| group == self.owner) {
            Known::OwnerLogin.text()
        } else {
            &account.name
        }
    }
}

/// What the Account pane shows a person about their Windows sign-in.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// Whether Windows takes their LosOS password now.
    pub ready: bool,
    /// Whether the share stays closed to them however often the box sees
    /// their password: a second step at sign-in, or a hold.
    pub held: bool,
    /// The share's name, under `\\<box>\`.
    pub share: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_smb_conf_keeps_for_itself_get_a_suffix() {
        assert_eq!(Account::share_name("homes"), "homes-files");
        assert_eq!(Account::share_name("global"), "global-files");
        assert_eq!(Account::share_name("eva"), "eva");
    }
}
