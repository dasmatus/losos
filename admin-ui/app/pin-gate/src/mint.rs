//! The gate's own key and one certificate per box host signed by it: what
//! the web view sees in place of the box's. The key is made fresh each time
//! the app starts, unless the app keeps it in a folder (macOS, where the
//! keychain is told to trust each certificate once, so they must last).

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use rcgen::{CertificateParams, KeyPair, PublicKeyData};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::ServerConfig;
use sha2::{Digest, Sha256};

pub(crate) struct Mint {
    key: KeyPair,
    store: Option<PathBuf>,
    leaves: Mutex<HashMap<String, Leaf>>,
}

#[derive(Clone)]
struct Leaf {
    der: CertificateDer<'static>,
    config: Arc<ServerConfig>,
}

impl Mint {
    pub(crate) fn new(store: Option<PathBuf>) -> io::Result<Mint> {
        let key = match &store {
            Some(folder) => Mint::kept_key(folder)?,
            None => KeyPair::generate().map_err(Mint::failed)?,
        };
        Ok(Mint {
            key,
            store,
            leaves: Mutex::new(HashMap::new()),
        })
    }

    /// The key in `folder`, made and written there (owner only) the first time.
    fn kept_key(folder: &PathBuf) -> io::Result<KeyPair> {
        let path = folder.join("gate-key.pk8");
        if let Ok(bytes) = fs::read(&path) {
            let der = PrivatePkcs8KeyDer::from(bytes);
            return KeyPair::try_from(&der).map_err(Mint::failed);
        }
        let key = KeyPair::generate().map_err(Mint::failed)?;
        fs::create_dir_all(folder)?;
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        io::Write::write_all(&mut options.open(&path)?, &key.serialize_der())?;
        Ok(key)
    }

    /// SHA-256 of the key's `SubjectPublicKeyInfo`.
    pub(crate) fn key_hash(&self) -> Vec<u8> {
        Sha256::digest(self.key.subject_public_key_info()).to_vec()
    }

    /// The certificate for `host`, DER, made on first use and kept.
    pub(crate) fn leaf(&self, host: &str) -> io::Result<Vec<u8>> {
        Ok(self.entry(host)?.der.to_vec())
    }

    /// The TLS server side the web view's connection to `host` meets.
    pub(crate) fn server(&self, host: &str) -> io::Result<Arc<ServerConfig>> {
        Ok(self.entry(host)?.config)
    }

    fn entry(&self, host: &str) -> io::Result<Leaf> {
        let mut leaves = self.leaves.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(leaf) = leaves.get(host) {
            return Ok(leaf.clone());
        }
        let der = self.certificate(host)?;
        let private = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(self.key.serialize_der()));
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let mut config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(Mint::failed)?
            .with_no_client_auth()
            .with_single_cert(vec![der.clone()], private)
            .map_err(Mint::failed)?;
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        let leaf = Leaf {
            der,
            config: Arc::new(config),
        };
        leaves.insert(host.to_string(), leaf.clone());
        Ok(leaf)
    }

    /// The kept certificate for `host` when there is one, else a new one.
    fn certificate(&self, host: &str) -> io::Result<CertificateDer<'static>> {
        let kept = self.store.as_ref().map(|folder| {
            let name: String = host
                .chars()
                .map(|letter| {
                    if letter.is_ascii_alphanumeric() || letter == '.' || letter == '-' {
                        letter
                    } else {
                        '_'
                    }
                })
                .collect();
            folder.join(format!("gate-{name}.der"))
        });
        if let Some(bytes) = kept.as_ref().and_then(|path| fs::read(path).ok()) {
            return Ok(CertificateDer::from(bytes));
        }
        let params = CertificateParams::new(vec![host.to_string()]).map_err(Mint::failed)?;
        let der = params
            .self_signed(&self.key)
            .map_err(Mint::failed)?
            .der()
            .clone();
        if let Some(path) = kept {
            fs::write(path, der.as_ref())?;
        }
        Ok(der)
    }

    fn failed(error: impl std::fmt::Display) -> io::Error {
        io::Error::other(error.to_string())
    }
}
