//! Bringing a signing key in.

use super::{key_problem, Io};
use crate::problem::{Problem, Result};
use crate::tr;
use crate::vault::group_fingerprint;
use losos_access::UserKey;
use std::process::{Command as Process, Stdio};

/// Bringing a signing key in.
pub(super) struct KeysIn;

impl KeysIn {
    pub(super) fn import_key(io: &mut Io, armored: &str) -> Result<()> {
        let key = UserKey::from_armored(armored)?;
        let fingerprint = key.fingerprint().to_string();
        let label = format!(
            "losos gpg-key {}",
            key.user_ids()
                .first()
                .cloned()
                .unwrap_or_else(|| fingerprint.clone())
        );
        let secret = key.armored_secret().map_err(|e| key_problem(&e))?;
        io.vault().put_key(&fingerprint, &secret, &label)?;
        tracing::info!(%fingerprint, "stored the key");
        io.line(tr!(
            "tui.key.imported",
            fingerprint = group_fingerprint(&fingerprint)
        ));
        for id in key.user_ids() {
            io.line(format!("  {id}"));
        }
        if key.needs_passphrase() {
            io.line(tr!("tui.key.protected"));
        }
        Ok(())
    }

    pub(super) fn export_from_gpg(io: &Io, id: &str) -> Result<String> {
        let gpg = io.var("LOSOS_GPG").unwrap_or_else(|| "gpg".into());
        let output = Process::new(&gpg)
            .args(["--export-secret-keys", "--armor", id])
            .env_clear()
            .envs(&io.env)
            .stdin(Stdio::inherit())
            .output()
            .map_err(|_| Problem::new("losos::gpg", tr!("tui.key.noGpg")))?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        if !output.status.success() || stdout.trim().is_empty() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let detail = if stderr.is_empty() {
                format!(
                    "exit {}",
                    output.status.code().map_or("?".into(), |c| c.to_string())
                )
            } else {
                stderr
            };
            return Err(Problem::new(
                "losos::gpg",
                tr!("tui.key.gpgFailed", id = id, detail = detail),
            ));
        }
        Ok(stdout)
    }
}
