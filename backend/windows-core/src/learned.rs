//! The NT hashes kept, each beside the argon2id hash the person had when it
//! was made. A password changed anywhere else leaves a hash that is no
//! longer theirs, and it is dropped at the next write.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::{Account, NtHash};

#[derive(Clone, Serialize, Deserialize, PartialEq)]
struct Entry {
    /// The argon2id hash the person had when the NT hash was made.
    argon: String,
    /// Upper-case hex, as Samba writes it.
    nt: String,
}

/// The document of `learned.json`, by the person's name.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(transparent)]
pub struct Learned(BTreeMap<String, Entry>);

impl Learned {
    /// Read the file's bytes. One that cannot be read holds nobody, and each
    /// person is learned again at their next sign-in.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Self {
        serde_json::from_slice(bytes).unwrap_or_default()
    }

    /// The file's bytes.
    ///
    /// # Errors
    /// The document is not JSON, which its type rules out.
    pub fn to_bytes(&self) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec_pretty(self)
    }

    /// Whether the hash kept was made from the password they have now.
    #[must_use]
    pub fn knows(&self, account: &Account) -> bool {
        self.nt(account).is_some()
    }

    /// `password` is theirs now. `false` when the hash kept is already for
    /// the password they have, and nothing changed.
    pub fn learn(&mut self, account: &Account, password: &str) -> bool {
        if self.knows(account) {
            return false;
        }
        let entry = Entry {
            argon: account.hash().clone(),
            nt: NtHash::of(password).hex(),
        };
        self.0.insert(account.name().clone(), entry);
        true
    }

    /// Forget the hashes of people who are gone or changed their password
    /// since: nothing may open a share with an old password. Whether there
    /// was one to forget.
    pub fn revoke(&mut self, everyone: &[Account]) -> bool {
        let before = self.0.len();
        self.0.retain(|name, entry| {
            let mut people = everyone.iter();
            people.any(|account| *account.name() == *name && *account.hash() == entry.argon)
        });
        self.0.len() != before
    }

    /// The NT hash of the password `account` has now, if it is kept.
    pub(crate) fn nt(&self, account: &Account) -> Option<&str> {
        let entry = self.0.get(account.name());
        let entry = entry.filter(|entry| entry.argon == *account.hash());
        entry.map(|entry| entry.nt.as_str())
    }
}
