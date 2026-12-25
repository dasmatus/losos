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
#[derive(Default, losos_fields::Fields)]
#[fields(get)]
pub struct Samba {
    /// `smbpasswd`, the password file, one line per person.
    passwd: String,
    /// `users.map`, which turns the name a person types into the account
    /// Samba knows them by.
    users: String,
    /// `shares.conf`, one share per person, named after them.
    shares: String,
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
        let (user, nt, uid) = (person.user(), person.nt(), person.uid());
        let name = person.account().name();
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
mod tests;
