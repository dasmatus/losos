//! This box's key for the mesh, and the keys of the boxes it has met.
//!
//! Every call between boxes is signed, so who sent it does not rest on the
//! TLS certificate: boxes on a LAN answer with certificates they made
//! themselves, which nothing can check. A box's Ed25519 key is made on first
//! start and never leaves it. Another box's key is learned the first time
//! this box reaches it by its name, and kept (`pins`), the way SSH keeps
//! `known_hosts`. A box that later answers to that name with another key is
//! refused, and the refusal is shown, rather than the new key being taken.

use std::io;
use std::path::Path;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use losos_cloud_core::mesh::{ShareId, Signed};
use ring::rand::{SecureRandom, SystemRandom};
use ring::signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519};

/// This box's signing key.
pub struct Identity {
    key: Ed25519KeyPair,
}

impl Identity {
    /// Load the key from `path`, making it on first start.
    pub(crate) fn load_or_create(path: &Path) -> io::Result<Self> {
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let doc = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
                    .map_err(|_| io::Error::other("could not make a key"))?;
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                let tmp = path.with_extension("tmp");
                write_private(&tmp, doc.as_ref())?;
                std::fs::rename(&tmp, path)?;
                doc.as_ref().to_vec()
            }
            Err(e) => return Err(e),
        };
        let key = Ed25519KeyPair::from_pkcs8(&bytes)
            .map_err(|_| io::Error::other("the mesh key does not parse"))?;
        Ok(Identity { key })
    }

    /// A key that lives only in memory, for tests.
    #[cfg(test)]
    pub(crate) fn ephemeral() -> Self {
        let doc = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).expect("rng");
        Identity {
            key: Ed25519KeyPair::from_pkcs8(doc.as_ref()).expect("fresh key parses"),
        }
    }

    /// The public key, base64.
    pub(crate) fn public(&self) -> String {
        B64.encode(self.key.public_key().as_ref())
    }

    /// Sign `parts` (see [`Signed::message`]), base64.
    pub(crate) fn sign(&self, parts: &[&[u8]]) -> String {
        B64.encode(self.key.sign(&Signed::message(parts)).as_ref())
    }
}

#[cfg(unix)]
fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

#[cfg(not(unix))]
fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    std::fs::write(path, bytes)
}

/// Whether `sig` (base64) is `key`'s (base64) signature over `parts`.
pub(crate) fn verify(key: &str, parts: &[&[u8]], sig: &str) -> bool {
    let (Ok(key), Ok(sig)) = (B64.decode(key), B64.decode(sig)) else {
        return false;
    };
    if key.len() != 32 {
        return false;
    }
    UnparsedPublicKey::new(&ED25519, key)
        .verify(&Signed::message(parts), &sig)
        .is_ok()
}

/// Random bytes, base64, for nonces.
pub(crate) fn nonce() -> String {
    let mut b = [0u8; 32];
    SystemRandom::new().fill(&mut b).expect("rng");
    B64.encode(b)
}

/// A random id of letters and digits: shares are named by these, and they
/// go into file names (`collab::hub`) and URLs.
pub(crate) fn random_id() -> String {
    let mut b = [0u8; 22];
    SystemRandom::new().fill(&mut b).expect("rng");
    ShareId::from_random(&b)
}

#[cfg(test)]
mod tests;
