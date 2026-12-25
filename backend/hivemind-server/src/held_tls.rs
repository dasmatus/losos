//! A home box's certificates, held by its paired standbys so one can answer
//! at the home's names (the edge only passes TLS through). Root copies them
//! into `tls-own/<name>/` (`modules/hivemind-tls.nix`); this sends each to
//! every paired box once per change, kept in `tls-held/<name>/` for root to
//! check before nginx uses it. A box that does not share storage keeps none.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use losos_hivemind::Error;
use losos_hivemind_server_core::certs::Pem;

use crate::frames::Frame;
use crate::serve::Boxes;
use crate::service::Service;

pub use losos_hivemind_server_core::host_name::HostName;

impl Boxes<'_> {
    /// Keep `peer`'s certificate for `name`, only while sharing storage.
    ///
    /// # Errors
    /// [`Error::Malformed`] for an oversized file, [`Error::Storage`]
    /// when the files cannot be written.
    pub fn hold_cert(&self, peer: &str, name: &str, chain: &[u8], key: &[u8]) -> Result<(), Error> {
        if !self.standby() {
            return Ok(());
        }
        Pem::check_size(chain, key)?;
        let dir = self.root().with_file_name("tls-held").join(name);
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
        let root: PathBuf = self.objects().with_file_name("tls-own");
        let Ok(entries) = std::fs::read_dir(&root) else {
            return Vec::new();
        };
        let mut out: Vec<Pem> = entries
            .filter_map(Result::ok)
            .filter_map(|e| {
                let name = HostName::check(e.file_name().as_encoded_bytes()).ok()?;
                let read = |f: &str| std::fs::read(Path::new(&e.path()).join(f)).ok();
                Some(
                    Pem::build()
                        .name(name)
                        .chain(read("fullchain.pem")?)
                        .key(read("key.pem")?)
                        .done(),
                )
            })
            .collect();
        out.sort();
        out
    }

    /// Send this box's certificates to each paired box that has not had
    /// this set of them yet; `sent` remembers which set each one has.
    pub async fn share_certs(&self, sent: &mut HashMap<String, [u8; 32]>) {
        let certs = self.own_certs();
        let digest = Pem::digest(&certs);
        for peer in self.index().peers().await.unwrap_or_default() {
            if certs.is_empty() || sent.get(peer.name()) == Some(&digest) {
                continue;
            }
            if self.send_certs(peer.name(), &certs).await.is_ok() {
                sent.insert(peer.into_name(), digest);
            }
        }
    }

    async fn send_certs(&self, to: &str, certs: &[Pem]) -> Result<(), Error> {
        let mut link = self.dial(to).await?;
        for cert in certs {
            link.send(&Frame::Cert {
                name: cert.name().clone(),
                chain: cert.chain().clone(),
                key: cert.key().clone(),
            })
            .await?;
        }
        Ok(())
    }
}
