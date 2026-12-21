//! Fetching a published binary over HTTPS, checking its SHA-256, and
//! replacing this executable without ever writing through the old one.

mod agent;
mod download;

pub(crate) use agent::Agent;
pub(crate) use download::Download;

use std::io::Write;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::problem::Problem;

/// Fetching a published binary over HTTPS, checking its SHA-256, and
/// replacing this executable without ever writing through the old one.
pub struct Install;

impl Install {
    /// Compare `bytes` with a hexadecimal SHA-256 digest, ignoring case.
    ///
    /// # Errors
    /// When the digest does not match.
    pub fn verify_sha256(bytes: &[u8], expected_hex: &str) -> Result<(), Problem> {
        let actual = hex::encode(Sha256::digest(bytes));
        if actual.eq_ignore_ascii_case(expected_hex.trim()) {
            Ok(())
        } else {
            Err(Problem::new(
                "losos::self_update::sha256",
                format!("the downloaded file's SHA-256 is {actual}, not {expected_hex}"),
            ))
        }
    }

    /// Whether `path` is inside the Nix store.
    #[must_use]
    pub fn is_nix_store_path(path: &Path) -> bool {
        path.starts_with("/nix/store")
    }

    /// The path an in-place update would replace.
    ///
    /// # Errors
    /// When `exe` is in the Nix store, where Nix owns the file.
    pub fn check_writable_install(exe: &Path) -> Result<PathBuf, Problem> {
        let canonical = std::fs::canonicalize(exe).unwrap_or_else(|_| exe.to_path_buf());
        if Install::is_nix_store_path(exe) || Install::is_nix_store_path(&canonical) {
            return Err(Problem::new(
                "losos::self_update::nix_store",
                format!(
                    "{} is in the Nix store and cannot be replaced in place",
                    canonical.display()
                ),
            )
            .help(
                "A Nix-managed losos is updated with NixOS/Nix system updates \
                 (for example nixos-rebuild switch or nix profile upgrade), \
                 not by replacing the binary.",
            ));
        }
        Ok(canonical)
    }

    /// Write `bytes` beside `target` and rename them over it.
    ///
    /// # Errors
    /// When the temporary file cannot be written or the rename fails.
    pub fn atomic_replace(target: &Path, bytes: &[u8]) -> Result<(), Problem> {
        let dir = target
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let (temp, file) = Install::create_temp(dir, target)?;
        let result = Install::write_temp(file, &temp, target, bytes);
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        result
    }

    fn create_temp(dir: &Path, target: &Path) -> Result<(PathBuf, std::fs::File), Problem> {
        let stem = target
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("losos");
        for _ in 0..16 {
            let name = format!(".{stem}.{}.tmp", hex::encode(rand::random::<[u8; 8]>()));
            let path = dir.join(name);
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => return Ok((path, file)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(Install::write_problem(target, &error)),
            }
        }
        Err(Problem::new(
            "losos::self_update::write",
            format!(
                "could not make a temporary file beside {}",
                target.display()
            ),
        ))
    }

    fn write_temp(
        file: std::fs::File,
        temp: &Path,
        target: &Path,
        bytes: &[u8],
    ) -> Result<(), Problem> {
        {
            let mut file = file;
            file.write_all(bytes)
                .and_then(|()| file.flush())
                .and_then(|()| file.sync_all())
                .map_err(|error| Install::write_problem(target, &error))?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(temp, std::fs::Permissions::from_mode(0o755))
                .map_err(|error| Install::write_problem(target, &error))?;
        }
        std::fs::rename(temp, target).map_err(|error| Install::write_problem(target, &error))
    }

    fn write_problem(target: &Path, error: &std::io::Error) -> Problem {
        Problem::new(
            "losos::self_update::write",
            format!("could not replace {}: {error}", target.display()),
        )
    }
}
