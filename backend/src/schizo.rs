//! Schizo mode on disk: the owner's setting, the computers joined to this
//! box's directory (`crate::directory`) and the wipe order, in
//! `/var/lib/losos/schizo.json`, root's only. The rules are
//! [`losos_owner_core::schizo`]'s; here are the file, one lock around every
//! read-modify-write, and the duress code's hash.

// The computers' calls (check in, confirm a wipe, report the duress code)
// are open beyond the LAN (`modules/identity.nix`): one away from the
// office, or one whose connections all go through Tor, still has to hear of
// a wipe. Reporting the duress code needs the code, which the box checks
// against its own hash: a stolen token can read whether schizo mode is on,
// and cannot start a wipe.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::Value;

pub use losos_owner_core::schizo::*;

use crate::setup::Secret;

/// The document and one lock around every read-modify-write.
pub struct Schizo {
    path: PathBuf,
    lock: Mutex<()>,
}

impl Schizo {
    pub fn new(path: impl Into<PathBuf>) -> Schizo {
        Schizo {
            path: path.into(),
            lock: Mutex::new(()),
        }
    }

    /// `$LOSOS_SCHIZO_FILE`, or `/var/lib/losos/schizo.json`.
    pub(crate) fn from_env() -> Schizo {
        let file = std::env::var("LOSOS_SCHIZO_FILE");
        Schizo::new(file.unwrap_or_else(|_| "/var/lib/losos/schizo.json".into()))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn read(&self) -> anyhow::Result<Document> {
        match std::fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| anyhow::anyhow!("reading {}: {e}", self.path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Document::default()),
            Err(e) => Err(anyhow::anyhow!("reading {}: {e}", self.path.display())),
        }
    }

    fn write(&self, doc: &Document) -> anyhow::Result<()> {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("tmp");
        {
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .mode(0o600)
                .open(&tmp)?;
            file.write_all(&serde_json::to_vec_pretty(doc)?)?;
            file.sync_all()?;
        }
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    /// The document as it is now.
    fn look(&self) -> anyhow::Result<Document> {
        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        self.read()
    }

    /// Apply `change` to the document, written back only when it differs.
    fn change<T>(&self, change: impl FnOnce(&mut Document) -> T) -> anyhow::Result<T> {
        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doc = self.read()?;
        let before = doc.clone();
        let out = change(&mut doc);
        if doc != before {
            self.write(&doc)?;
        }
        Ok(out)
    }

    /// Whether schizo mode is on. Read on every market call, and a file
    /// that cannot be read counts as on: the market is the side to fail to.
    pub fn on(&self) -> bool {
        self.look().map_or(true, |doc| doc.is_on())
    }

    /// The setting and the computers, for the owner's pages. Never a hash.
    pub(crate) fn status(&self) -> anyhow::Result<Value> {
        Ok(self.look()?.status())
    }

    /// Turn schizo mode on or off, with the duress code for the full form
    /// ([`Duress::wanted`]), kept as an argon2id hash with the parameters
    /// the people file keeps passwords with.
    pub(crate) fn set(
        &self,
        on: bool,
        full: bool,
        duress: Option<&Secret>,
        is_password: impl FnOnce(&Secret) -> bool,
        now: u64,
    ) -> anyhow::Result<()> {
        let code = duress.map(Secret::expose);
        let wanted = Duress::wanted(on && full, code, || duress.is_some_and(is_password))?;
        let hash = duress
            .filter(|_| wanted.is_some())
            .map(crate::people::hash_password)
            .transpose()?;
        self.change(|doc| doc.set(on, full, hash, now))
    }

    /// What computer `id` is told when it checks in ([`Document::policy`]).
    pub(crate) fn policy(
        &self,
        id: &str,
        name: &str,
        onion: Option<&str>,
        box_onion: Option<&str>,
        now: u64,
    ) -> anyhow::Result<Policy> {
        self.change(|doc| doc.policy(id, name, onion, box_onion, now))
    }

    /// `id` confirms order `wipe` ([`Document::ack`]).
    pub(crate) fn ack(&self, id: &str, wipe: &str, now: u64) -> anyhow::Result<bool> {
        self.change(|doc| doc.ack(id, wipe, now))
    }

    /// `id` reports that `code` was typed at its login
    /// ([`Document::report`]).
    pub(crate) fn report(&self, id: &str, code: &Secret, now: u64) -> anyhow::Result<Reported> {
        let nonce =
            || crate::io_backend::random_bytes::<8>().map(|raw| crate::io_backend::hex(&raw));
        let matches = |hash: &str| crate::people::verify_password(hash, code);
        self.change(|doc| doc.report(id, matches, nonce, now))?
    }

    /// Computers that have checked in and not confirmed the order yet, by
    /// name.
    /// # Errors
    /// When the orders file cannot be read.
    pub fn waiting(&self) -> anyhow::Result<Vec<String>> {
        Ok(self.look()?.waiting())
    }

    /// The box's own Tor address, from the file modules/hidden-lib.nix
    /// lists it in.
    #[must_use]
    pub fn box_onion(addresses: &Path) -> Option<String> {
        Onion::of_box(&std::fs::read(addresses).ok()?)
    }
}

#[cfg(test)]
mod tests;
