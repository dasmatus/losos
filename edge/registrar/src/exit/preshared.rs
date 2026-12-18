//! The `WireGuard` preshared key a computer may send with its enrolment.
//!
//! `WireGuard`'s handshake is X25519 alone, so a recording of the tunnel can
//! be opened by whoever later breaks X25519. A preshared key is mixed into
//! every handshake; it arrives over the edge's TLS, whose key exchange is
//! X25519MLKEM768 (`modules/tls-groups.nix`), so it holds as long as that does.
//! The keys live in `<dir>/preshared/<id>`, root's alone: `exit-socks` reads
//! `peers.json` beside it and must not read these.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use super::{wireguard_key, ExitError};

/// `<dir>/preshared`, one file per enrolled id.
#[derive(Debug)]
pub(super) struct Preshared {
    dir: PathBuf,
}

impl Preshared {
    pub(super) fn new(exit_dir: &str) -> Preshared {
        Preshared {
            dir: Path::new(exit_dir).join("preshared"),
        }
    }

    /// The file `id`'s key is kept in. Ids are tenant ids, DNS labels; any
    /// other shape is refused rather than joined into a path.
    fn path(&self, id: &str) -> Result<PathBuf, ExitError> {
        let label = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        label
            .then(|| self.dir.join(id))
            .ok_or(ExitError::Invalid("the id is not a DNS label"))
    }

    /// Refuses a key that is not 32 bytes of standard base64.
    pub(super) fn check(key: Option<&str>) -> Result<(), ExitError> {
        match key {
            Some(k) if !wireguard_key(k) => {
                Err(ExitError::Invalid("preshared_key is not a WireGuard key"))
            }
            _ => Ok(()),
        }
    }

    /// Keeps `key` for `id`, or forgets the one it had when there is none,
    /// so a computer that enrols again without one is not locked out by a
    /// key it no longer holds. Whether a key is now kept.
    pub(super) async fn set(&self, id: &str, key: Option<&str>) -> Result<bool, ExitError> {
        let path = self.path(id)?;
        let Some(key) = key else {
            self.forget(id).await?;
            return Ok(false);
        };
        tokio::fs::create_dir_all(&self.dir).await?;
        tokio::fs::set_permissions(&self.dir, std::fs::Permissions::from_mode(0o700)).await?;
        crate::fsutil::atomic_write(&path, format!("{key}\n").as_bytes(), 0o600).await?;
        Ok(true)
    }

    /// Drops `id`'s key; none kept is no error.
    pub(super) async fn forget(&self, id: &str) -> Result<(), ExitError> {
        match tokio::fs::remove_file(self.path(id)?).await {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }
}
