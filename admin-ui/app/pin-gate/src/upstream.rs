//! The gate's own connection to a box, and the check it makes on every
//! one: the saved certificate exactly, whoever else vouches for another.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::WebPkiServerVerifier;
use rustls::crypto::{verify_tls12_signature, verify_tls13_signature, CryptoProvider};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme};
use sha2::{Digest, Sha256};
use tokio::net::TcpStream;
use tokio_rustls::client::TlsStream;
use tokio_rustls::TlsConnector;

use crate::dial::Dial;
use crate::Trust;

/// Accepts exactly one certificate, by its SHA-256.
#[derive(Debug)]
struct Exact {
    pin: String,
    provider: Arc<CryptoProvider>,
}

impl Exact {
    /// The hex digits alone, lower case.
    fn spelled(text: &str) -> String {
        text.chars()
            .filter(char::is_ascii_hexdigit)
            .collect::<String>()
            .to_ascii_lowercase()
    }
}

impl ServerCertVerifier for Exact {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let shown =
            Sha256::digest(end_entity.as_ref())
                .iter()
                .fold(String::new(), |mut text, byte| {
                    let _ = std::fmt::Write::write_fmt(&mut text, format_args!("{byte:02x}"));
                    text
                });
        let pin = Exact::spelled(&self.pin);
        if !pin.is_empty() && pin == shown {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::InvalidCertificate(
                rustls::CertificateError::ApplicationVerificationFailure,
            ))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        verify_tls12_signature(message, cert, dss, algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        verify_tls13_signature(message, cert, dss, algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

pub(crate) struct Upstream;

impl Upstream {
    /// Connect to `host:port` and finish TLS under `trust`, or fail. The
    /// address it last answered on comes first; another machine may have
    /// that address by now, so a refusal there means looking again.
    pub(crate) async fn open(
        dial: &Dial,
        host: &str,
        port: u16,
        trust: &Trust,
    ) -> io::Result<TlsStream<TcpStream>> {
        let config = Upstream::config(trust)?;
        let name = ServerName::try_from(host.to_string()).map_err(io::Error::other)?;
        let connecting = async {
            let connector = TlsConnector::from(config);
            if let Some(tcp) = dial.again(host, port).await {
                if let Ok(tls) = connector.connect(name.clone(), tcp).await {
                    return Ok(tls);
                }
            }
            dial.forget(host);
            let tcp = dial.fresh(host, port).await?;
            let tls = connector.connect(name, tcp).await?;
            dial.keep(host, tls.get_ref().0);
            Ok(tls)
        };
        tokio::time::timeout(Duration::from_secs(15), connecting)
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "the box did not answer"))?
    }

    fn config(trust: &Trust) -> io::Result<Arc<ClientConfig>> {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let builder = ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .map_err(io::Error::other)?;
        let mut config = match trust {
            Trust::Pinned(pin) => builder
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(Exact {
                    pin: pin.clone(),
                    provider,
                }))
                .with_no_client_auth(),
            Trust::Public => {
                let mut roots = RootCertStore::empty();
                roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
                let web = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider)
                    .build()
                    .map_err(io::Error::other)?;
                builder
                    .dangerous()
                    .with_custom_certificate_verifier(web)
                    .with_no_client_auth()
            }
        };
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        Ok(Arc::new(config))
    }
}
