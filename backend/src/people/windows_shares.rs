//! What the Windows shares ([`crate::windows`]) are told: who is on the
//! box after every write, and every password seen in the clear.

use super::{Document, People};
use crate::setup::Secret;
use crate::windows::{Account, Status, Windows};
use std::sync::PoisonError;

impl People {
    /// Everyone in the file, as the Windows shares need them.
    pub(super) fn windows_accounts(doc: &Document) -> Vec<Account> {
        doc.users
            .iter()
            .map(|(name, record)| Account {
                name: name.clone(),
                display_name: record.displayname.clone(),
                groups: record.groups.clone(),
                disabled: record.disabled,
                hash: record.password.clone(),
            })
            .collect()
    }

    /// The same file, with the Windows shares kept by `windows`.
    #[must_use]
    pub fn with_windows(mut self, windows: Windows) -> People {
        self.windows = Some(windows);
        self
    }

    /// Turn the Windows shares on, with all they write under `dir`.
    #[cfg(test)]
    pub(crate) fn share_with_windows(&mut self, dir: &std::path::Path) {
        let under = |name: &str| dir.join(name);
        self.windows = Some(crate::windows::Windows::new(
            under("windows"),
            under("userdb"),
            under("cloud"),
            None,
        ));
    }

    /// Whether the Windows shares are on.
    pub(crate) fn windows_on(&self) -> bool {
        self.windows.is_some()
    }

    /// Where `name` stands with Windows, while the shares are on.
    ///
    /// # Errors
    /// When the people file cannot be read.
    pub fn windows_status(&self, name: &str) -> anyhow::Result<Option<Status>> {
        let Some(windows) = &self.windows else {
            return Ok(None);
        };
        let _one = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(Self::windows_accounts(&self.read()?)
            .into_iter()
            .find(|account| account.name == name)
            .map(|account| windows.status(&account)))
    }

    /// Write what Samba reads from the file as it is: once at start, since
    /// its accounts live on /run.
    pub(crate) fn sync_windows(&self) -> anyhow::Result<()> {
        if let Some(windows) = &self.windows {
            let _one = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
            windows.sync(&Self::windows_accounts(&self.read()?))?;
        }
        Ok(())
    }

    /// `secret` is `name`'s password in `doc`: Windows may take it too.
    pub(super) fn learn_windows(&self, doc: &Document, name: &str, secret: &Secret) {
        if let Some(windows) = &self.windows {
            let everyone = Self::windows_accounts(doc);
            if let Some(account) = everyone.iter().find(|account| account.name == name) {
                windows.learn(account, secret, &everyone);
            }
        }
    }

    /// A password checked outside the lock against the hash
    /// [`People::with_hash`] gave ([`crate::cloud_share`]) turned out right.
    pub(crate) fn password_checked(&self, name: &str, secret: &Secret) {
        if self.windows.is_none() {
            return;
        }
        let _one = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        if let Ok(doc) = self.read() {
            self.learn_windows(&doc, name, secret);
        }
    }
}
