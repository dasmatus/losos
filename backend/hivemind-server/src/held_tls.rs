//! A home box's own certificates, held by its paired boxes so a standby
//! can answer at the home's names while the edge sends them its people.
//! The edge only passes TLS through, so it never holds either key.
//!
//! Root copies this box's certificates into `tls-own/<name>/` beside the
//! objects (`modules/hivemind-tls.nix`); this side sends each to every
//! paired box over the sealed link once per change. A standby keeps what
//! it gets in `tls-held/<name>/`, and root checks each one there (a valid
//! certificate for that name, the key that matches it) before nginx may
//! use it. A box that does not share its storage keeps nothing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use losos_hivemind::Error;

use crate::frames::Frame;
use crate::serve::Boxes;
use crate::service::Service;

/// The most a certificate file may hold, in bytes.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Most {
    Chain = 64 * 1024,
    Key = 16 * 1024,
}

/// A DNS name as a folder may carry it: lowercase labels of letters,
/// digits and inner hyphens, at least two of them.
pub struct HostName;

impl HostName {
    /// # Errors
    /// [`Error::Malformed`] for anything but such a name.
    pub fn check(raw: &[u8]) -> Result<String, Error> {
        let text = std::str::from_utf8(raw).map_err(|_| Error::Malformed)?;
        let label = |l: &str| {
            (1..=63).contains(&l.len())
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        };
        if text.len() > 253 || !text.contains('.') || !text.split('.').all(label) {
            return Err(Error::Malformed);
        }
        Ok(text.to_string())
    }
}

/// One certificate on disk: its name, chain and key.
type Pem = (String, Vec<u8>, Vec<u8>);

impl Boxes<'_> {
    /// Keep `peer`'s certificate for `name`, only while sharing storage.
    ///
    /// # Errors
    /// [`Error::Malformed`] for an oversized file, [`Error::Storage`]
    /// when the files cannot be written.
    pub fn hold_cert(&self, peer: &str, name: &str, chain: &[u8], key: &[u8]) -> Result<(), Error> {
        if !self.standby {
            return Ok(());
        }
        if chain.len() > Most::Chain as usize || key.len() > Most::Key as usize {
            return Err(Error::Malformed);
        }
        let dir = self.root.with_file_name("tls-held").join(name);
        let write = |file: &str, bytes: &[u8]| -> std::io::Result<()> {
            let staged = dir.join(format!(".{file}.new"));
            std::fs::write(&staged, bytes)?;
            std::fs::rename(&staged, dir.join(file))
        };
        std::fs::create_dir_all(&dir)
            .and_then(|()| write("key.pem", key))
            .and_then(|()| write("fullchain.pem", chain))
            .and_then(|()| write("from", peer.as_bytes()))
            .map_err(|_| Error::Storage)
    }
}

impl Service {
    /// This box's own certificates, as root left them in `tls-own`.
    fn own_certs(&self) -> Vec<Pem> {
        let root: PathBuf = self.objects.with_file_name("tls-own");
        let Ok(entries) = std::fs::read_dir(&root) else {
            return Vec::new();
        };
        let mut out: Vec<Pem> = entries
            .filter_map(Result::ok)
            .filter_map(|e| {
                let name = HostName::check(e.file_name().as_encoded_bytes()).ok()?;
                let read = |f: &str| std::fs::read(Path::new(&e.path()).join(f)).ok();
                Some((name, read("fullchain.pem")?, read("key.pem")?))
            })
            .collect();
        out.sort();
        out
    }

    /// Send this box's certificates to each paired box that has not had
    /// this set of them yet; `sent` remembers which set each one has.
    pub async fn share_certs(&self, sent: &mut HashMap<String, [u8; 32]>) {
        let certs = self.own_certs();
        let mut hash = blake3::Hasher::new();
        for (name, chain, key) in &certs {
            for part in [name.as_bytes(), chain, key] {
                hash.update(&(part.len() as u64).to_le_bytes()).update(part);
            }
        }
        let digest = *hash.finalize().as_bytes();
        for peer in self.index.peers().await.unwrap_or_default() {
            if certs.is_empty() || sent.get(&peer.name) == Some(&digest) {
                continue;
            }
            if self.send_certs(&peer.name, &certs).await.is_ok() {
                sent.insert(peer.name, digest);
            }
        }
    }

    async fn send_certs(&self, to: &str, certs: &[Pem]) -> Result<(), Error> {
        let mut link = self.dial(to).await?;
        for (name, chain, key) in certs {
            link.send(&Frame::Cert {
                name: name.clone(),
                chain: chain.clone(),
                key: key.clone(),
            })
            .await?;
        }
        Ok(())
    }
}
