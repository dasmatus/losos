//! The three files Samba reads.

use alloc::string::String;
use core::fmt::Write as _;

use crate::{Account, Ready};

/// The texts every share has.
enum Text {
    Header,
    /// What every share carries: every file as LosOS Cloud's own user, as
    /// private as the cloud keeps them, and nothing reached through a link.
    /// Per share, not in [global], where it would also make IPC$ (and with
    /// it the share list) see every person as that user.
    Share,
    /// smb.conf includes this file from inside [global], and what follows
    /// the include would land in the last share. Going back to [global]
    /// keeps the rest of the settings global, but a share takes its defaults
    /// when it is read, so each share carries its own above.
    Footer,
}

impl Text {
    fn text(&self) -> &'static str {
        match self {
            Self::Header => "# Written by lososd (backend/src/windows.rs) from the people file.\n",
            Self::Share => {
                "  force user = losos-cloud
  force group = losos-cloud
  create mask = 0600
  force create mode = 0600
  directory mask = 0700
  force directory mode = 0700
  follow symlinks = no
  wide links = no
"
            }
            Self::Footer => "\n[global]\n",
        }
    }
}

/// What Samba reads about the people who are ready.
#[derive(Default)]
pub struct Samba {
    /// `smbpasswd`, the password file, one line per person.
    pub passwd: String,
    /// `users.map`, which turns the name a person types into the account
    /// Samba knows them by.
    pub users: String,
    /// `shares.conf`, one share per person, named after them.
    pub shares: String,
}

impl Samba {
    /// The files for `ready` at `now`, in Unix seconds; `files` gives the
    /// folder of each person's LosOS Cloud files.
    #[must_use]
    pub fn of(ready: &[Ready<'_>], now: u64, files: impl Fn(&Ready<'_>) -> String) -> Self {
        let mut samba = Self::default();
        samba.shares.push_str(Text::Header.text());
        for person in ready {
            samba.add(person, now, &files(person));
        }
        samba.shares.push_str(Text::Footer.text());
        samba
    }

    fn add(&mut self, person: &Ready<'_>, now: u64, files: &str) {
        let Ready { user, uid, nt, .. } = person;
        let name = &person.account.name;
        let _ = writeln!(
            self.passwd,
            "{user}:{uid}:XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX:{nt}:[U          ]:LCT-{now:08X}:"
        );
        let _ = writeln!(self.users, "{user} = {name}");
        let _ = write!(
            self.shares,
            "\n[{}]\n  comment = LosOS Cloud\n  path = {files}\n  valid users = +{user}\n  read only = no\n  server smb encrypt = desired\n{}",
            Account::share_name(name),
            Text::Share.text()
        );
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;
    use alloc::vec;

    use super::*;
    use crate::{Groups, Learned, Records};

    #[test]
    fn samba_and_systemd_read_these_bytes() {
        let account = Account {
            name: "homes".into(),
            display_name: "Ada".into(),
            groups: vec!["owner".into()],
            disabled: false,
            hash: "$argon".into(),
        };
        let mut learned = Learned::default();
        assert!(learned.learn(&account, "password"));
        let everyone = [account];
        let groups = Groups {
            owner: "owner",
            marks: &["mark"],
        };
        let ready = Ready::among(&everyone, &learned, groups);
        let samba = Samba::of(&ready, 0x1234, |person| {
            format!("/cloud/{}/files", person.login)
        });
        assert_eq!(
            samba.passwd,
            "losos-win-homes:59000:XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX:8846F7EAEE8FB117AD06BDD830B7586C:[U          ]:LCT-00001234:\n"
        );
        assert_eq!(samba.users, "losos-win-homes = homes\n");
        assert_eq!(
            samba.shares,
            "# Written by lososd (backend/src/windows.rs) from the people file.\n\n[homes-files]\n  comment = LosOS Cloud\n  path = /cloud/notshared/files\n  valid users = +losos-win-homes\n  read only = no\n  server smb encrypt = desired\n  force user = losos-cloud\n  force group = losos-cloud\n  create mask = 0600\n  force create mode = 0600\n  directory mask = 0700\n  force directory mode = 0700\n  follow symlinks = no\n  wide links = no\n\n[global]\n"
        );
        let records = Records::of(&ready[0]).unwrap();
        assert_eq!(
            records.files[0].1,
            br#"{"userName":"losos-win-homes","uid":59000,"gid":59000,"realName":"Ada","homeDirectory":"/var/empty","shell":"/run/current-system/sw/bin/nologin","disposition":"regular","locked":true}"#
        );
        assert_eq!(
            records.files[1].1,
            br#"{"groupName":"losos-win-homes","gid":59000}"#
        );
    }
}
