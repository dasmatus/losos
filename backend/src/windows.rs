//! Each person's LosOS Cloud files as a Windows network share, signed in to
//! with their LosOS name and password (`modules/windows.nix`). The hashes,
//! the shares and who may have one are `losos_windows_core`; this is the
//! part that keeps them in files and tells Samba.

mod files;
mod folder;
mod revoke;
mod smbd;
#[cfg(test)]
mod tests;

use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

pub use losos_windows_core::{Account, Status};
use losos_windows_core::{Closing, Groups, Learned, Ready, Samba};

use self::files::File;
use self::folder::Home;
use crate::people::{MARKS, OWNER};
use crate::setup::Secret;

/// The files Samba reads, written from the people file. Samba signs people
/// in with NTLM, which needs the NT hash of the password and cannot use the
/// argon2id one, so that is made whenever a password passes through lososd
/// in the clear ([`crate::people::People`] calls [`Windows::learn`]).
pub struct Windows {
    dir: PathBuf,
    userdb: PathBuf,
    cloud: PathBuf,
    smbcontrol: Option<PathBuf>,
    /// Shares taken away whose open connections still have to be closed.
    /// Its lock is held around every write here.
    closing: Mutex<Closing>,
}

impl Windows {
    /// From `LOSOS_WINDOWS_DIR` (`modules/windows.nix`); `None` while the
    /// share is off, so no password is ever turned into an NT hash then.
    pub fn from_env() -> Option<Windows> {
        let dir = std::env::var_os("LOSOS_WINDOWS_DIR").filter(|dir| !dir.is_empty())?;
        let var = |name: &str, otherwise: &str| {
            std::env::var_os(name)
                .filter(|value| !value.is_empty())
                .map_or_else(|| PathBuf::from(otherwise), PathBuf::from)
        };
        Some(Windows::new(
            PathBuf::from(dir),
            var("LOSOS_WINDOWS_USERDB", "/run/userdb"),
            var("LOSOS_CLOUD_ROOT", "/var/lib/losos-cloud"),
            std::env::var_os("LOSOS_WINDOWS_SMBCONTROL").map(PathBuf::from),
        ))
    }

    #[must_use]
    pub fn new(
        dir: PathBuf,
        userdb: PathBuf,
        cloud: PathBuf,
        smbcontrol: Option<PathBuf>,
    ) -> Windows {
        Windows {
            dir,
            userdb,
            cloud,
            smbcontrol,
            closing: Mutex::default(),
        }
    }

    fn held(&self) -> MutexGuard<'_, Closing> {
        self.closing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn groups() -> Groups<'static> {
        Groups {
            owner: OWNER,
            marks: &MARKS,
        }
    }

    fn learned_file(&self) -> PathBuf {
        self.dir.join("learned.json")
    }

    fn read_learned(&self) -> Learned {
        let bytes = std::fs::read(self.learned_file());
        bytes.map_or_else(|_| Learned::default(), |bytes| Learned::read(&bytes))
    }

    fn write_learned(&self, bytes: &[u8]) -> anyhow::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        File::Private.write(&self.learned_file(), bytes)
    }

    /// Where `account` stands.
    pub(crate) fn status(&self, account: &Account) -> Status {
        let _guard = self.held();
        let groups = Self::groups();
        Status {
            ready: groups.may_use(account) && self.read_learned().knows(account),
            held: groups.held(account),
            share: Account::share_name(&account.name),
        }
    }

    /// `secret` is `account`'s password now: make its NT hash, unless the
    /// one kept is already for that password. Then [`Windows::sync`].
    pub fn learn(&self, account: &Account, secret: &Secret, everyone: &[Account]) {
        {
            let _guard = self.held();
            let mut learned = self.read_learned();
            if !learned.learn(account, secret.expose()) {
                return;
            }
            if let Err(why) = self.write_learned(&learned.to_bytes().unwrap_or_default()) {
                tracing::error!(error = ?why, "the Windows sign-in could not be kept");
                return;
            }
        }
        if let Err(why) = self.sync(everyone) {
            tracing::error!(error = ?why, "an old Windows sign-in is still open");
        }
    }

    /// Write what Samba reads from `everyone`. What a person no longer may
    /// have goes first, so nothing that fails later can leave it open.
    ///
    /// # Errors
    /// When Samba could not be kept from an access that was taken away.
    pub fn sync(&self, everyone: &[Account]) -> anyhow::Result<()> {
        let mut closing = self.held();
        let mut learned = self.read_learned();
        let forgot = learned.revoke(everyone);
        let ready = Ready::among(everyone, &learned, Self::groups());
        self.revoke(&ready, &mut closing)?;
        if let Err(why) = self.provide(&ready, forgot.then_some(&learned)) {
            tracing::error!(error = ?why, "the Windows shares could not be written");
        }
        Ok(())
    }

    /// Write what the people in `ready` need, and `learned` when it changed.
    fn provide(&self, ready: &[Ready<'_>], learned: Option<&Learned>) -> anyhow::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        if let Some(learned) = learned {
            self.write_learned(&learned.to_bytes()?)?;
        }

        // The cloud's own user, who owns its store and every file in it.
        let store = std::fs::metadata(&self.cloud)?;
        for person in ready {
            Home::of(&self.cloud, person.login).ensure(store.uid(), store.gid())?;
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        let samba = Samba::of(ready, now, |person| {
            let home = Home::of(&self.cloud, person.login);
            home.files().display().to_string()
        });
        let mut changed = false;
        changed |= File::Private.replace(&self.dir.join("smbpasswd"), samba.passwd.as_bytes())?;
        changed |= File::Public.replace(&self.dir.join("users.map"), samba.users.as_bytes())?;
        changed |= File::Public.replace(&self.dir.join("shares.conf"), samba.shares.as_bytes())?;
        changed |= self.write_userdb(ready)?;
        if changed {
            self.smbd().reload();
        }
        Ok(())
    }
}
