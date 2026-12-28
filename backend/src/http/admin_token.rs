//! The admin token's file: read at the start, or made anew.

use crate::io_backend::atomic_write_secret;
use anyhow::Context;
use std::path::Path;

/// The admin token's file: read at the start, or made anew.
pub struct AdminToken;

impl AdminToken {
    /// Length of the hex-encoded token, and the only length this daemon accepts.
    fn token_hex_len() -> usize {
        64
    }

    /// Whether `candidate` is a token this daemon would have minted: exactly
    /// [`Self::token_hex_len`] lowercase hex characters.
    fn is_well_formed(candidate: &str) -> bool {
        candidate.len() == Self::token_hex_len()
            && candidate
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    }

    /// Read the admin token, minting one when the file is missing or unusable.
    /// # Errors
    /// When the token file cannot be read or written.
    // A *well-formed* existing file is left alone, so the token survives restarts;
    // rotating it means deleting the file and restarting `lososd`.
    //
    // Anything else is replaced rather than trusted. The old code returned the
    // file's contents verbatim, which made whatever happened to be there the
    // shared secret: a one-character file authenticated `Bearer x`, and a write
    // interrupted by the nightly reboot could leave exactly that. Validating costs
    // nothing and the failure mode it removes is remote root: `POST /api/apply`
    // writes Nix and runs `nixos-rebuild switch`.
    pub fn ensure_token(path: &Path) -> anyhow::Result<String> {
        match std::fs::read_to_string(path) {
            Ok(existing) => {
                let candidate = existing.trim();
                if Self::is_well_formed(candidate) {
                    return Ok(candidate.to_string());
                }
                tracing::error!(
                    path = %path.display(),
                    bytes = existing.len(),
                    "admin token file is not {} lowercase hex characters; \
                     discarding it and minting a new token — any client holding the old \
                     one must be re-pointed at the new file",
                    Self::token_hex_len()
                );
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(anyhow::Error::new(e).context(format!("reading {}", path.display())))
            }
        }
        Self::mint_token(path)
    }

    /// Generate a token and write it out at 0600, atomically.
    fn mint_token(path: &Path) -> anyhow::Result<String> {
        let token = crate::io_backend::hex(&crate::io_backend::random_bytes::<32>()?);
        atomic_write_secret(path, token.as_bytes())
            .with_context(|| format!("writing {}", path.display()))?;
        tracing::info!(path = %path.display(), "minted admin token");
        Ok(token)
    }
}
