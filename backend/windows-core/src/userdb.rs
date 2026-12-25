//! The Unix account Samba insists every one of its users has, as systemd
//! userdb records. Nothing on the box can sign in as one, and all are gone
//! at the next boot until lososd writes them again.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::json;

use crate::{Account, Ready};

/// One person's records: the account and a group of its own, which is what
/// the share names, as Samba's share list matches a person by group and not
/// by user name.
pub struct Records {
    /// The two files, each with its name and bytes.
    pub files: [(String, Vec<u8>); 2],
    /// The two links, each with its name and target. A lookup by number,
    /// which Samba makes at every sign-in, finds a record only through
    /// `<uid>.user` and `<gid>.group`.
    pub links: [(String, String); 2],
}

impl Records {
    /// The records of one person.
    ///
    /// # Errors
    /// A record is not JSON, which its shape rules out.
    pub fn of(person: &Ready<'_>) -> serde_json::Result<Self> {
        let Ready { user, uid, .. } = person;
        let account = json!({
            "userName": user,
            "uid": uid,
            "gid": uid,
            "realName": person.account.display_name,
            "homeDirectory": "/var/empty",
            "shell": "/run/current-system/sw/bin/nologin",
            "disposition": "regular",
            "locked": true,
        });
        let group = json!({ "groupName": user, "gid": uid });
        let [account_file, group_file] = [format!("{user}.user"), format!("{user}.group")];
        Ok(Self {
            links: [
                (format!("{uid}.user"), account_file.clone()),
                (format!("{uid}.group"), group_file.clone()),
            ],
            files: [
                (account_file, serde_json::to_vec(&account)?),
                (group_file, serde_json::to_vec(&group)?),
            ],
        })
    }
}

/// The names in the userdb folder that stay.
#[derive(Default)]
pub struct Kept(BTreeSet<String>);

impl Kept {
    /// Keep one person's files and links.
    pub fn add(&mut self, records: Records) {
        let Records { files, links } = records;
        self.0.extend(files.map(|(name, _)| name));
        self.0.extend(links.map(|(name, _)| name));
    }

    /// Whether to remove the entry `name`, a link to `target` if it is one:
    /// a record made here for a person who may no longer use their share.
    #[must_use]
    pub fn is_stale(&self, name: &str, target: Option<&str>) -> bool {
        let ours = Account::is_user(name) || target.is_some_and(Account::is_user);
        let record = matches!(name.rsplit_once('.'), Some((_, "user" | "group")));
        ours && record && !self.0.contains(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_records_made_here_are_removed() {
        let mut kept = Kept::default();
        kept.0.insert("losos-win-eva.user".into());
        assert!(!kept.is_stale("losos-win-eva.user", None));
        assert!(kept.is_stale("losos-win-ada.user", None));
        assert!(kept.is_stale("59000.group", Some("losos-win-ada.group")));
        assert!(!kept.is_stale("59000.group", Some("someone.group")));
        assert!(!kept.is_stale("someone.user", None));
        assert!(!kept.is_stale("losos-win-ada.txt", None));
    }
}
