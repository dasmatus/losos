//! Authenticator app secrets are stored sealed: AES-256-GCM under a key
//! read from a file given on the command line, with the person's name as
//! associated data, so a row copied to another person does not open. A
//! copy of the session file alone shows no secret.

use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};
use ring::rand::SecureRandom;
use std::path::Path;

/// The key secrets are sealed with.
pub struct SealKey {
    key: LessSafeKey,
}

impl std::fmt::Debug for SealKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SealKey(<redacted>)")
    }
}

impl SealKey {
    /// The key derived from `material`: the SHA-256 of its trimmed bytes,
    /// so a credential in any text form makes a key of the right size.
    ///
    /// # Errors
    /// When `material` is empty or shorter than 32 bytes.
    pub fn from_material(material: &[u8]) -> anyhow::Result<SealKey> {
        let trimmed = material.trim_ascii();
        if trimmed.len() < 32 {
            anyhow::bail!("the key file must hold at least 32 bytes");
        }
        let sum = ring::digest::digest(&ring::digest::SHA256, trimmed);
        let unbound = UnboundKey::new(&AES_256_GCM, sum.as_ref())
            .map_err(|_| anyhow::anyhow!("the key could not be made"))?;
        Ok(SealKey {
            key: LessSafeKey::new(unbound),
        })
    }

    /// The key in the file at `path`; made (64 random hex characters, mode
    /// 0600) when there is none yet.
    ///
    /// # Errors
    /// When the file cannot be read or made, or is too short.
    pub fn load(path: &Path) -> anyhow::Result<SealKey> {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        if !path.exists() {
            let mut bytes = [0_u8; 32];
            ring::rand::SystemRandom::new()
                .fill(&mut bytes)
                .map_err(|_| anyhow::anyhow!("no random bytes for a key"))?;
            let hex = bytes
                .iter()
                .fold(String::with_capacity(64), |mut out, byte| {
                    let _ = std::fmt::Write::write_fmt(&mut out, format_args!("{byte:02x}"));
                    out
                });
            let mut file = std::fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o600)
                .open(path)?;
            file.write_all(hex.as_bytes())?;
            file.sync_all()?;
        }
        Self::from_material(&std::fs::read(path)?)
    }

    /// `secret` sealed for `name`: the nonce, then the ciphertext and tag.
    ///
    /// # Errors
    /// When there are no random bytes or sealing fails.
    pub fn seal(&self, name: &str, secret: &[u8]) -> anyhow::Result<Vec<u8>> {
        let mut nonce = [0_u8; NONCE_LEN];
        ring::rand::SystemRandom::new()
            .fill(&mut nonce)
            .map_err(|_| anyhow::anyhow!("no random bytes for a nonce"))?;
        let mut body = secret.to_vec();
        self.key
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(name.as_bytes()),
                &mut body,
            )
            .map_err(|_| anyhow::anyhow!("a secret could not be sealed"))?;
        let mut out = nonce.to_vec();
        out.extend_from_slice(&body);
        Ok(out)
    }

    /// The secret in `sealed` for `name`, if this key sealed it for them.
    #[must_use]
    pub fn open(&self, name: &str, sealed: &[u8]) -> Option<Vec<u8>> {
        if sealed.len() <= NONCE_LEN {
            return None;
        }
        let (nonce, body) = sealed.split_at(NONCE_LEN);
        let nonce = Nonce::try_assume_unique_for_key(nonce).ok()?;
        let mut body = body.to_vec();
        let plain = self
            .key
            .open_in_place(nonce, Aad::from(name.as_bytes()), &mut body)
            .ok()?;
        Some(plain.to_vec())
    }
}
