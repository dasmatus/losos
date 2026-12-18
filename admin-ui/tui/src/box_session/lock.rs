//! Where two `losos` processes wait their turn to refresh one box: a lock
//! file beside the keychain's other state.

use crate::problem::{Problem, Result};
use crate::tr;
use sha2::{Digest, Sha256};
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// A lock file. Removed when dropped, including after a panic in the refresh.
pub struct Lock {
    path: PathBuf,
}

impl Lock {
    /// Where two `losos` processes wait their turn to refresh one box.
    pub fn path_for<S: std::hash::BuildHasher>(
        env: &std::collections::HashMap<String, String, S>,
        url: &str,
    ) -> PathBuf {
        let base = env
            .get("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                env.get("HOME")
                    .filter(|v| !v.is_empty())
                    .map(|home| PathBuf::from(home).join(".local/share"))
            })
            .unwrap_or_else(std::env::temp_dir);
        let name = hex::encode(Sha256::digest(url.as_bytes()));
        base.join("losos").join(format!("login-{name}.lock"))
    }

    pub(super) fn acquire(path: &Path) -> Result<Lock> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| Problem::new("losos::login", e.to_string()))?;
        }
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            match OpenOptions::new().write(true).create_new(true).open(path) {
                Ok(_) => {
                    return Ok(Lock {
                        path: path.to_path_buf(),
                    })
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    if Self::stale(path) {
                        let _ = std::fs::remove_file(path);
                        continue;
                    }
                    if Instant::now() > deadline {
                        return Err(Problem::new("losos::login", tr!("tui.login.refreshBusy")));
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(e) => return Err(Problem::new("losos::login", e.to_string())),
            }
        }
    }

    /// A lock left by a crashed process, older than a minute, is not a live one.
    fn stale(path: &Path) -> bool {
        std::fs::metadata(path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > Duration::from_secs(60))
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}
