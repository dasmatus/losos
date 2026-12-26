//! Taking a Windows sign-in away: out of Samba's password file, its share
//! out of the configuration, and its open connections closed. It runs before
//! anything is written for the people who stay, so a full disk or a missing
//! cloud folder cannot keep a disabled account signed in.

use super::{Account, Learned, Windows, ACCOUNT_PREFIX};
use anyhow::Context;
use std::collections::BTreeSet;
use std::path::Path;

impl Windows {
    /// Keep Samba to the people in `ready` and their passwords now. A share
    /// that could not be closed stays in `closing` for the next try.
    ///
    /// # Errors
    /// When an old password or an open connection could not be taken away.
    pub(super) fn revoke(
        &self,
        ready: &[(&Account, &Learned)],
        closing: &mut BTreeSet<String>,
    ) -> anyhow::Result<()> {
        let passwords = self.dir.join("smbpasswd");
        let gone = Self::narrow(&passwords, 0o600, |text| {
            Self::passwords_of(text, ready, closing)
        });
        let shares = self.dir.join("shares.conf");
        let kept = Self::narrow(&shares, 0o644, |text| Self::shares_of(text, ready, closing));
        if !closing.is_empty() {
            let smbd = self.smbd();
            smbd.reload();
            closing.retain(|share| !smbd.close(share));
            if !closing.is_empty() {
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
    fn narrow(path: &Path, mode: u32, keep: impl FnOnce(&str) -> String) -> anyhow::Result<()> {
        let outcome = match std::fs::read_to_string(path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => Err(error.into()),
            Ok(text) => Self::replace(path, keep(&text).as_bytes(), mode),
        };
        if let Err(error) = outcome {
            tracing::error!(?error, path = %path.display(), "removing what Samba reads");
            std::fs::remove_file(path)?;
        }
        Ok(())
    }

    /// The lines of a `smbpasswd` that still hold for `ready`; the shares
    /// of the others go into `closing`.
    fn passwords_of(
        text: &str,
        ready: &[(&Account, &Learned)],
        closing: &mut BTreeSet<String>,
    ) -> String {
        let mut rest = String::with_capacity(text.len());
        for line in text.lines() {
            let mut fields = line.split(':');
            let user = fields.next().unwrap_or_default();
            let name = user.strip_prefix(ACCOUNT_PREFIX).unwrap_or(user);
            let hash = fields.nth(2);
            let holds = ready.iter().any(|(account, learned)| {
                account.name == name && hash == Some(learned.nt.as_str())
            });
            if holds {
                rest.push_str(line);
                rest.push('\n');
            } else {
                closing.insert(Self::share_name(name));
            }
        }
        rest
    }

    /// A `shares.conf` without the shares of people not in `ready`, which
    /// go into `closing`.
    fn shares_of(
        text: &str,
        ready: &[(&Account, &Learned)],
        closing: &mut BTreeSet<String>,
    ) -> String {
        let mut rest = String::with_capacity(text.len());
        let mut keeping = true;
        for line in text.lines() {
            let header = line
                .strip_prefix('[')
                .and_then(|name| name.strip_suffix(']'));
            if let Some(share) = header {
                keeping = share == "global"
                    || ready
                        .iter()
                        .any(|(account, _)| Self::share_name(&account.name) == share);
                if !keeping {
                    closing.insert(share.to_owned());
                }
            }
            if keeping {
                rest.push_str(line);
                rest.push('\n');
            }
        }
        rest
    }
}
