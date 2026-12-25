//! The folders volumes are mounted in, one per account, and which accounts
//! may have volumes here at all.

use std::collections::BTreeSet;
use std::fs::Permissions;
use std::os::unix::fs::{chown, PermissionsExt as _};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use anyhow::Context as _;

use crate::device::Account;
use crate::mounts::Mounts;

/// The accounts this box has a Docker for, by name.
#[derive(Default)]
pub(crate) struct Rooms(Mutex<BTreeSet<String>>);

impl Mounts {
    /// Make the folder of an account's volumes. Only its Docker may enter,
    /// and not change it: a volume's folder swapped for a link would choose
    /// where root mounts the volume.
    /// # Errors
    /// The folder cannot be made or given to the account.
    pub fn admit(&self, account: &Account) -> anyhow::Result<()> {
        let folder = self.root().join(account.name());
        std::fs::create_dir_all(&folder)?;
        let me = rustix::process::geteuid().as_raw();
        chown(&folder, Some(me), Some(account.group()))?;
        std::fs::set_permissions(&folder, Permissions::from_mode(0o710))?;
        let mut rooms = self
            .rooms()
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        rooms.insert(account.name().clone());
        Ok(())
    }

    /// The account was switched off: whatever of it still runs is refused
    /// from now on, and the next [`Mounts::sweep`] unmounts its volumes.
    pub fn dismiss(&self, account: &str) {
        let mut rooms = self
            .rooms()
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        rooms.remove(account);
    }

    pub(crate) fn admitted(&self, account: &str) -> bool {
        let rooms = self
            .rooms()
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        rooms.contains(account)
    }

    /// The empty folder the volume `name` is mounted on, never a link.
    pub(crate) fn make_room(&self, name: &str) -> anyhow::Result<PathBuf> {
        let at = self.folder(name);
        if !std::fs::symlink_metadata(&at).is_ok_and(|there| there.is_dir()) {
            let made = std::fs::create_dir(&at);
            made.with_context(|| format!("no folder at {}", at.display()))?;
        }
        Ok(at)
    }
}
