//! The TLS under rqlite's HTTP API: one certificate is trusted, the
//! node's own, and no public authority.

use super::access::RqliteAt;
use anyhow::Context;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use std::net::TcpStream;
use std::sync::{Arc, Mutex, PoisonError};

/// The certificate last read, and the configuration made from it. Kept so
/// that later connections resume a session instead of starting over.
type Known = Option<(Vec<u8>, Arc<ClientConfig>)>;

#[derive(Default)]
pub(super) struct Tls {
    known: Mutex<Known>,
}

impl Tls {
    /// Encrypt `stream` to the node at `host`. The handshake runs with the
    /// first bytes sent.
    ///
    /// # Errors
    /// When the certificate cannot be read or `host` is not a name.
    pub(super) fn wrap(
        &self,
        access: &RqliteAt,
        host: &str,
        stream: TcpStream,
    ) -> anyhow::Result<StreamOwned<ClientConnection, TcpStream>> {
        let pem = std::fs::read(access.certificate())
            .with_context(|| format!("reading {}", access.certificate().display()))?;
        let name = ServerName::try_from(host.to_owned())?;
        let connection = ClientConnection::new(self.config(pem)?, name)?;
        Ok(StreamOwned::new(connection, stream))
    }

    fn config(&self, pem: Vec<u8>) -> anyhow::Result<Arc<ClientConfig>> {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((seen, config)) = known.as_ref() {
            if *seen == pem {
                return Ok(Arc::clone(config));
            }
        }
        let config = Arc::new(Self::trusting(&pem)?);
        *known = Some((pem, Arc::clone(&config)));
        Ok(config)
    }

    fn trusting(pem: &[u8]) -> anyhow::Result<ClientConfig> {
        let mut roots = RootCertStore::empty();
        roots.add(CertificateDer::from_pem_slice(pem).context("rqlite's certificate")?)?;
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        Ok(ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()?
            .with_root_certificates(roots)
            .with_no_client_auth())
    }
}
