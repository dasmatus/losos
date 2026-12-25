//! Taking a Windows sign-in away: out of Samba's password file, its share
//! out of the configuration, and its open connections closed. It runs before
//! anything is written for the people who stay, so a full disk or a missing
//! cloud folder cannot keep a disabled account signed in.

use super::files::File;
use super::Windows;
use anyhow::Context;
use losos_windows_core::{Closing, Ready};
use std::path::Path;

impl Windows {
    /// Keep Samba to the people in `ready` and their passwords now. A share
    /// that could not be closed stays in `closing` for the next try.
    ///
    /// # Errors
    /// When an old password or an open connection could not be taken away.
    pub(super) fn revoke(&self, ready: &[Ready<'_>], closing: &mut Closing) -> anyhow::Result<()> {
        let passwords = self.dir.join("smbpasswd");
        let gone = Self::narrow(&passwords, File::Private, |text| {
            closing.passwords(text, ready)
        });
        let shares = self.dir.join("shares.conf");
        let kept = Self::narrow(&shares, File::Public, |text| closing.shares(text, ready));
        if !closing.is_done() {
            let smbd = self.smbd();
            smbd.reload();
            closing.close(|share| smbd.close(share));
            if !closing.is_done() {
                tracing::warn!(shares = ?closing, "restarting smbd to close shares");
                anyhow::ensure!(
                    super::smbd::Smbd::restart(),
                    "smbd still serves shares that were taken away"
                );
                closing.clear();
            }
        }
        gone.and(kept)
            .context("a Windows sign-in could not be taken away")
    }

    /// Rewrite the file at `path` to what `keep` leaves of it. A file that
    /// cannot be read or rewritten is removed: closed to everyone.
    fn narrow(path: &Path, file: File, keep: impl FnOnce(&str) -> String) -> anyhow::Result<()> {
        let outcome = match std::fs::read_to_string(path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => Err(error.into()),
            Ok(text) => file.replace(path, keep(&text).as_bytes()),
        };
        if let Err(error) = outcome {
            tracing::error!(?error, path = %path.display(), "removing what Samba reads");
            std::fs::remove_file(path)?;
        }
        Ok(())
    }
}
