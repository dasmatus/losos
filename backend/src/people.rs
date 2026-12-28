//! The people who may sign in to this box, and the groups they are in.
//!
//! LosOS Login (`losos-login`, `modules/login.nix`) signs people in against
//! this file, and this daemon is its only writer: it lives at
//! `$LOSOS_PEOPLE_FILE` (`/var/lib/losos-identity/users.yml`), owned by
//! root and readable by LosOS Login's group. LosOS Login reads it on every
//! sign-in and every request, so a write here takes effect without a
//! restart. The file is JSON, which is YAML too, the shape Authelia's file
//! backend read, so a box moved from Authelia keeps its people.
//!
//! Passwords are argon2id hashes in PHC form with Authelia's default
//! parameters, so the hashes an older box made still check out. The
//! plaintext never reaches a file or an argv.
//!
//! What the file holds and which changes to it are refused is
//! `losos-people-core`'s [`Document`].
//!
//! Groups decide what a person may do in the admin pages
//! (`crate::sections`). LosOS Login hands the groups to nginx too, but
//! lososd reads them from this file on every call, so a person taken out
//! of a group loses the section at once rather than at their next sign-in.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use losos_people_core::account_name::AccountName;
use losos_people_core::document::Document;
use losos_people_core::group::Group;
use losos_people_core::membership::NewAccount;
use losos_people_core::password_hash::PasswordHash;

use crate::login::now;
use crate::ring_crypto::RingCrypto;
use crate::setup::Secret;

pub use losos_people_core::mail_domain::MailDomain;
pub use losos_people_core::person::{Listed, Person};
pub use losos_people_core::record::Record;
pub use losos_people_core::refused::{BadDetails, Refused};

mod addresses;
mod changes;
mod file;
mod safe_path;
mod windows_shares;

/// Where `modules/identity.nix` points LosOS Login.
const DEFAULT_FILE: &str = "/var/lib/losos-identity/users.yml";
/// Directory that may contain the people file.
const PEOPLE_DIR: &str = "/var/lib/losos-identity";
/// The group every first person lands in.
pub const ADMINS: &str = Group::Admins.name();
/// The person who claimed the box. nginx signs them in to LosOS Cloud and
/// LosOS Repos as the account that holds their files and repositories
/// (`modules/app-sign-in.nix`); everyone else arrives under their own name.
pub const OWNER: &str = Group::Owner.name();
/// The group that may read every section and change none.
pub const VIEWERS: &str = Group::Viewers.name();
/// The person has an authenticator app or a passkey, so LosOS Login asks
/// for it at every sign-in (`crate::login`, `modules/identity.nix`).
pub const TWO_FACTOR: &str = Group::TwoFactor.name();
/// A rule of LosOS Login holds the person to their own account
/// (`crate::login`): LosOS Login keeps them out of LosOS Cloud and LosOS
/// Git, and this daemon out of everything but their account.
pub const LOCKED: &str = Group::Locked.name();
/// The marks this daemon keeps in step itself ([`Group::marks`]).
pub const MARKS: [&str; 2] = [TWO_FACTOR, LOCKED];

/// [`AccountName::check`].
pub(crate) fn validate_name(name: &str) -> Result<&str, String> {
    AccountName::check(name)
}

/// [`PasswordHash::make`], with a salt from the system.
pub(crate) fn hash_password(secret: &Secret) -> anyhow::Result<String> {
    PasswordHash::make(secret, &RingCrypto)
}

/// [`PasswordHash::matches`].
pub(crate) fn verify_password(hash: &str, secret: &Secret) -> bool {
    PasswordHash::matches(hash, secret)
}

/// The people file. One lock around every read-modify-write.
#[derive(losos_fields::Fields)]
#[fields(get(headers), set(headers))]
pub struct People {
    path: PathBuf,
    /// Whether nginx asks LosOS Login and passes `Remote-User` on
    /// (`$LOSOS_IDENTITY`, `modules/identity.nix`); else it is ignored.
    headers: bool,
    /// The group LosOS Login runs as, given read access on each write.
    group: Option<String>,
    /// The Windows shares, while they are on: told of every write and of
    /// every password seen in the clear (`crate::windows`).
    windows: Option<crate::windows::Windows>,
    lock: Mutex<()>,
}

impl People {
    pub fn new(path: impl Into<PathBuf>, group: Option<String>) -> People {
        People {
            path: path.into(),
            headers: false,
            group,
            windows: None,
            lock: Mutex::new(()),
        }
    }

    pub fn from_env() -> People {
        let path = std::env::var_os("LOSOS_PEOPLE_FILE")
            .map_or_else(|| PathBuf::from(DEFAULT_FILE), PathBuf::from);
        let group = std::env::var("LOSOS_PEOPLE_GROUP")
            .ok()
            .filter(|g| !g.is_empty());
        let mut people = People::new(Self::sanitize_people_path(path), group);
        people.headers = crate::login::SignIn::from_env().is_some();
        people.windows = crate::windows::Windows::from_env();
        people
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The file as it is now.
    fn look(&self) -> anyhow::Result<Document> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        self.read()
    }

    /// Whether anyone can sign in as an administrator yet.
    /// # Errors
    /// When the people file cannot be read.
    pub fn has_admin(&self) -> anyhow::Result<bool> {
        Ok(self.look()?.has_admin())
    }

    /// Everyone in the file, by name.
    pub(crate) fn list(&self) -> anyhow::Result<Vec<Listed>> {
        Ok(self.look()?.list())
    }

    /// The person signed in as `name`, unless they are unknown or disabled.
    pub(crate) fn get(&self, name: &str) -> anyhow::Result<Option<Person>> {
        Ok(self.look()?.person(name))
    }

    /// The person called `name`, unless they are unknown or disabled, or
    /// what was made for them at `made` (Unix time) ended since.
    ///
    /// # Errors
    /// When the people file cannot be read.
    pub(crate) fn holding(&self, name: &str, made: u64) -> anyhow::Result<Option<Person>> {
        Ok(self.look()?.holding(name, made))
    }

    /// [`People::get`], with the stored hash beside the person, for a
    /// password check outside the lock (`crate::cloud_share`).
    pub(crate) fn with_hash(&self, name: &str) -> anyhow::Result<Option<(Person, String)>> {
        Ok(self
            .look()?
            .enabled(name)
            .map(|record| (record.person(name), record.password().clone())))
    }

    /// What this box already holds for vouched people, for the sequence and
    /// group checks before a new assertion changes anything.
    pub(crate) fn vouched(&self) -> anyhow::Result<BTreeMap<String, crate::vouched::Existing>> {
        Ok(self
            .read()?
            .users()
            .iter()
            .map(|(name, record)| {
                let existing = crate::vouched::Existing::build()
                    .groups(record.groups().clone())
                    .sequence(record.vouched_sequence())
                    .disabled(record.disabled())
                    .done();
                (name.clone(), existing)
            })
            .collect())
    }

    /// Whether `secret` is `name`'s password.
    pub(crate) fn check_password(&self, name: &str, secret: &Secret) -> anyhow::Result<bool> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let doc = self.read()?;
        let ok = doc.password_is(name, secret);
        if ok {
            self.learn_windows(&doc, name, secret);
        }
        Ok(ok)
    }
}

#[cfg(test)]
mod tests;
