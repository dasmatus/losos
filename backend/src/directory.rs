//! The people list for LosOS Desktop computers joined to this box
//! (`POST /api/devices/directory`, `GET /api/directory/people`).
//!
//! A company's computers log their people in with LosOS Login and keep each
//! account as a homed record, so a laptop logs in offline. Someone the
//! company removes or disables here would then still log in on a computer
//! until their next login that reaches the box. A joined computer therefore
//! reads the people list on a timer and locks the accounts that are gone.
//!
//! It reads it with a token of its own (`losos-people-core`'s
//! [`DirectoryToken`]), made by an administrator when the computer joins and
//! sent as `Authorization: Bearer`, which nginx passes on without asking
//! LosOS Login. The token reads names, display names, e-mail addresses,
//! groups and whether each account is disabled, never a password hash or a
//! second factor. Besides that it asks for the computer's own Mesh CI jobs
//! (`runs-on: [losos-desktop, <computer>]`), which `losos-ci` keeps for it
//! and lososd relays. Only its SHA-256 is kept, in `directory.json` beside
//! `state.json`, so an erase takes it with the rest.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use losos_people_core::computer_name::ComputerName;
use losos_people_core::directory::Joined;
use losos_people_core::directory_token::{DirectoryRoute, DirectoryToken};

use crate::ring_crypto::RingCrypto;

pub use losos_people_core::directory::{Computer, DirectoryError, Record};

/// The route a directory token reads the people list at. Schizo mode's
/// check-in routes (`/api/login-devices/self*`) take the same token, but
/// check it in their own handlers (`http::device_call`) and never pass the
/// gate.
pub const PEOPLE_ROUTE: &str = DirectoryRoute::People.path();
/// Mesh CI's jobs for the computer (`losos_ci_core::workflow::DesktopJob`):
/// asking for one, and reporting on it.
pub const JOBS_CLAIM_ROUTE: &str = DirectoryRoute::JobsClaim.path();
pub const JOBS_REPORT_ROUTE: &str = DirectoryRoute::JobsReport.path();

/// [`DirectoryRoute::allows`].
pub(crate) fn route_allowed(method: &str, path: &str) -> bool {
    DirectoryRoute::allows(method, path)
}

/// [`DirectoryToken::is_one`].
pub(crate) fn is_directory_token(token: &str) -> bool {
    DirectoryToken::is_one(token)
}

/// [`Joined::people`].
pub(crate) fn people(listed: &[crate::people::Listed]) -> serde_json::Value {
    Joined::people(listed)
}

/// The joined computers' file. One lock around every read-modify-write.
pub struct Directory {
    path: PathBuf,
    lock: Mutex<()>,
}

impl Directory {
    pub fn new(path: impl Into<PathBuf>) -> Directory {
        Directory {
            path: path.into(),
            lock: Mutex::new(()),
        }
    }

    /// `directory.json` in lososd's state directory, beside `state.json`.
    pub(crate) fn from_env() -> Directory {
        Directory::new(
            PathBuf::from(
                std::env::var("LOSOS_STATE_DIR").unwrap_or_else(|_| "/var/lib/losos".into()),
            )
            .join("directory.json"),
        )
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn read(&self) -> anyhow::Result<Joined> {
        match std::fs::read(&self.path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Joined::default()),
            Err(e) => Err(anyhow::anyhow!("reading {}: {e}", self.path.display())),
        }
    }

    fn write(&self, joined: &Joined) -> anyhow::Result<()> {
        let bytes = serde_json::to_vec_pretty(joined)?;
        crate::io_backend::atomic_write_secret(&self.path, &bytes)
    }

    /// Every joined computer, oldest first.
    pub(crate) fn list(&self) -> Result<Vec<Computer>, DirectoryError> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(self.read()?.list())
    }

    /// Join `device` and save it ([`Joined::join`]).
    pub(crate) fn join(
        &self,
        device: &str,
        joined_by: Option<&str>,
        now: i64,
    ) -> Result<(String, Computer), DirectoryError> {
        // A bad name is said to be one even while the file does not read.
        let device = ComputerName::check(device).map_err(DirectoryError::Invalid)?;
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut joined = self.read()?;
        let answer = joined.join(&device, joined_by, now, &RingCrypto)?;
        self.write(&joined)?;
        Ok(answer)
    }

    /// Take a computer out: its token stops working at once.
    pub(crate) fn remove(&self, id: &str) -> Result<(), DirectoryError> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut joined = self.read()?;
        joined.remove(id)?;
        Ok(self.write(&joined)?)
    }

    /// The computer `token` belongs to, when it is one of ours. Every
    /// failure is the same `None`.
    pub fn check(&self, token: &str, now: i64) -> Option<Computer> {
        // A misshapen token costs no read.
        DirectoryToken::id(token)?;
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        // Every joined computer is refused until the file reads again; say
        // why, or it looks like a wrong token.
        let mut joined = self
            .read()
            .inspect_err(|e| tracing::warn!("joined computers: {e:#}"))
            .ok()?;
        let (computer, touched) = joined.check(token, now)?;
        if touched {
            // A failed write costs a stale "last used", not the read.
            let _ = self.write(&joined);
        }
        Some(computer)
    }
}

#[cfg(test)]
mod tests;
