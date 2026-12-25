//! Who may use their share now.

use alloc::string::String;
use alloc::vec::Vec;

use crate::{Account, Groups, Learned};

/// The numbers of the accounts made for Samba.
enum Uid {
    /// Below systemd-homed's range (60001 and up), above every account NixOS
    /// makes.
    First,
}

impl Uid {
    fn number(&self) -> u32 {
        match self {
            Self::First => 59000,
        }
    }
}

/// A person whose NT hash was made from the password they have now, and whom
/// a password alone lets in.
pub struct Ready<'people> {
    pub(crate) account: &'people Account,
    /// The Unix account Samba knows them as.
    pub(crate) user: String,
    pub(crate) nt: &'people str,
    /// Its uid and gid, no two people's the same. Samba turns a file owner's
    /// uid into a Windows SID through its password file, so on a shared one
    /// a person was refused their own folder. Files stay the cloud's (`force
    /// user`), whose uid is in no Samba account.
    pub(crate) uid: u32,
    /// Their login in LosOS Cloud, which names their folder there.
    pub login: &'people str,
}

impl<'people> Ready<'people> {
    /// Those of `everyone` who are, in the same order.
    #[must_use]
    pub fn among(
        everyone: &'people [Account],
        learned: &'people Learned,
        groups: Groups<'_>,
    ) -> Vec<Self> {
        everyone
            .iter()
            .filter(|account| groups.may_use(account))
            .filter_map(|account| Some((account, learned.nt(account)?)))
            .zip(Uid::First.number()..)
            .map(|((account, nt), uid)| Self {
                account,
                user: account.user(),
                nt,
                uid,
                login: groups.login(account),
            })
            .collect()
    }
}
