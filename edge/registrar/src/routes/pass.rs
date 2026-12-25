//! The pass an official edge gives a box.

use super::{well_formed_pass, PassKey, PASS_EPOCHS_VALID, PASS_EPOCH_SECS, PASS_KEY_FILE_MODE};
use crate::fsutil::atomic_write;
use crate::identity::{from_hex, to_hex};
use crate::routes::PASS_PREFIX;
use ring::hmac;
use ring::rand::SecureRandom;
use ring::rand::SystemRandom;
use std::path::Path;

impl PassKey {
    /// A key from 32 raw bytes.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self(hmac::Key::new(hmac::HMAC_SHA256, bytes))
    }

    /// Read the key file (64 hex characters), making it on first start.
    ///
    /// # Errors
    /// The file exists but is not 64 hex characters, or cannot be read or
    /// written.
    pub async fn load_or_create(path: &Path) -> std::io::Result<Self> {
        match tokio::fs::read_to_string(path).await {
            Ok(text) => {
                let text = text.trim();
                match from_hex(text) {
                    Some(bytes) if bytes.len() == 32 => Ok(Self::from_bytes(&bytes)),
                    _ => Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("{} is not 64 hex characters", path.display()),
                    )),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let mut bytes = [0u8; 32];
                SystemRandom::new()
                    .fill(&mut bytes)
                    .map_err(|_| std::io::Error::other("the system RNG failed"))?;
                atomic_write(path, to_hex(&bytes).as_bytes(), PASS_KEY_FILE_MODE).await?;
                Ok(Self::from_bytes(&bytes))
            }
            Err(e) => Err(e),
        }
    }

    pub(super) fn mac(&self, box_id: &str, epoch: u64) -> hmac::Tag {
        hmac::sign(
            &self.0,
            format!("losos-relay-pass-v1\n{box_id}\n{epoch}\n").as_bytes(),
        )
    }

    /// The pass for `box_id` at `now` (Unix seconds).
    #[must_use]
    pub fn issue(&self, box_id: &str, now: u64) -> String {
        let epoch = now / PASS_EPOCH_SECS;
        format!(
            "{PASS_PREFIX}.{epoch}.{}",
            to_hex(self.mac(box_id, epoch).as_ref())
        )
    }

    /// The pass's epoch when it is this key's pass for `box_id` and still
    /// good at `now`; `None` for anything else.
    #[must_use]
    pub fn verify(&self, box_id: &str, pass: &str, now: u64) -> Option<u64> {
        if !well_formed_pass(pass) {
            return None;
        }
        let mut parts = pass.splitn(3, '.');
        let (_, epoch, tag) = (parts.next()?, parts.next()?, parts.next()?);
        let epoch: u64 = epoch.parse().ok()?;
        let current = now / PASS_EPOCH_SECS;
        if epoch > current || current - epoch >= PASS_EPOCHS_VALID {
            return None;
        }
        let tag = from_hex(tag)?;
        hmac::verify(
            &self.0,
            format!("losos-relay-pass-v1\n{box_id}\n{epoch}\n").as_bytes(),
            &tag,
        )
        .ok()
        .map(|()| epoch)
    }
}
