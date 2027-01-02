//! The setup code of a gateway with no admin yet: in `setup-code` beside the
//! manage key, where the gateway's screen reads it. The file goes when the
//! first admin is made and comes back when the last one is removed. The rules are in `losos_gateway_core::first_time`.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use losos_gateway_core::first_time::{FirstTime, SetupCode};
use losos_gateway_core::refusal::Refusal;
use miette::{miette, Context, IntoDiagnostic, Result};

use super::staff::System;
use super::unix_now;
use crate::action::Action;
use crate::fsutil;

/// The code, its file and the wrong tries.
pub(super) struct FirstStart {
    file: PathBuf,
    rules: Mutex<FirstTime>,
}

impl FirstStart {
    /// Open the setup with the code of the last start, or a new one, when
    /// there is no admin.
    ///
    /// # Errors
    /// The code cannot be made or written down.
    pub(super) fn load(file: &Path, empty: bool) -> Result<Self> {
        let first = Self {
            file: file.to_path_buf(),
            rules: Mutex::default(),
        };
        if !empty {
            // Left behind by a power cut between the admin and this file.
            let _ = std::fs::remove_file(file);
            return Ok(first);
        }
        let kept = || SetupCode::parse(&std::fs::read_to_string(file).ok()?);
        let code = match Self::from_host().or_else(kept) {
            Some(code) => code,
            None => SetupCode::fresh(&System).map_err(|_| miette!("no random bytes for a code"))?,
        };
        fsutil::atomic_write_sync(file, format!("{}\n", code.shown()).as_bytes(), 0o600)
            .into_diagnostic()
            .wrap_err_with(|| format!("write {}", file.display()))?;
        first.rules().open(code);
        Ok(first)
    }

    /// The code the machine's host chose (`modules/edge-gateway.nix`), for a
    /// VM whose screen nobody sees.
    fn from_host() -> Option<SetupCode> {
        let folder = std::env::var_os("CREDENTIALS_DIRECTORY")?;
        let file = Path::new(&folder).join("losos.edge-setup-code");
        SetupCode::parse(&std::fs::read_to_string(file).ok()?)
    }

    fn rules(&self) -> MutexGuard<'_, FirstTime> {
        self.rules.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn waits(&self) -> bool {
        self.rules().waits()
    }

    pub(super) fn check(&self, typed: &str) -> Result<(), Refusal> {
        self.rules().check(typed, unix_now())
    }

    /// The admins changed: with none left the setup opens again.
    pub(super) async fn follow(&self, empty: bool) {
        if empty == self.waits() {
            return;
        }
        let done = if empty {
            self.reopen().await
        } else {
            self.rules().close();
            tokio::fs::remove_file(&self.file).await
        };
        if let Err(error) = done {
            tracing::error!(target: Action::Serve.target(), "{}: {error}", self.file.display());
        }
    }

    async fn reopen(&self) -> std::io::Result<()> {
        let code = SetupCode::fresh(&System).map_err(|_| std::io::ErrorKind::Other)?;
        let line = format!("{}\n", code.shown());
        fsutil::atomic_write(&self.file, line.as_bytes(), 0o600).await?;
        self.rules().open(code);
        Ok(())
    }
}
