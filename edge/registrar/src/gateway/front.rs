//! The TLS key this gateway's own front door presents.
//!
//! Boxes pin it (`losos_access::gateway::pin`), so the gateway must say
//! which key that is. Traefik, not this process, ends TLS and renews the
//! certificate, so the gateway asks: it opens TLS to its front door on
//! this machine, under the name its passport signs, and reads the key off
//! the certificate it is handed. Nothing is trusted on the way: this is a
//! look at what this machine serves, and the box decides whether to trust
//! it. The handshake's own signature is still checked, so the key read is
//! one the server holds.

use std::sync::Arc;
use std::time::Duration;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};

/// How long the look at the front door may take.
const LOOK_TIMEOUT: Duration = Duration::from_secs(5);

/// The pin of the key served for `url`'s name, asked of `addr` (by default
/// this machine at `url`'s port).
///
/// # Errors
/// `url` is not an `https://` address, or the front door did not answer
/// with a certificate.
pub(super) async fn tls_key(url: &str, addr: Option<&str>) -> Result<String, String> {
    let parsed = reqwest::Url::parse(url).map_err(|e| format!("{url}: {e}"))?;
    if parsed.scheme() != "https" {
        return Err(format!("{url} is not an https:// address"));
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| format!("{url} names no host"))?
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_string();
    let port = parsed.port_or_known_default().unwrap_or(443);
    let addr = addr.map_or_else(|| format!("127.0.0.1:{port}"), str::to_string);
    let name = ServerName::try_from(host).map_err(|e| format!("{url}: {e}"))?;
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(Arc::clone(&provider))
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(AnyKey { provider }))
        .with_no_client_auth();
    let look = async {
        let tcp = tokio::net::TcpStream::connect(&addr)
            .await
            .map_err(|e| format!("{addr}: {e}"))?;
        let tls = tokio_rustls::TlsConnector::from(Arc::new(config))
            .connect(name, tcp)
            .await
            .map_err(|e| format!("TLS to {addr}: {e}"))?;
        let leaf = tls
            .get_ref()
            .1
            .peer_certificates()
            .and_then(|c| c.first())
            .ok_or_else(|| format!("{addr} sent no certificate"))?;
        losos_access::gateway::pin::spki_pin(leaf.as_ref())
    };
    tokio::time::timeout(LOOK_TIMEOUT, look)
        .await
        .map_err(|_| format!("{addr} did not answer in time"))?
}

/// Takes whatever certificate is offered, and checks only that the server
/// signed the handshake with that certificate's key.
#[derive(Debug)]
struct AnyKey {
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for AnyKey {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};

    use super::tls_key;

    #[tokio::test]
    async fn the_key_read_is_the_one_the_front_door_serves() {
        let made = rcgen::generate_simple_self_signed(vec!["edge.example".to_string()]).unwrap();
        let cert = made.cert.der().clone();
        let expected = losos_access::gateway::pin::spki_pin(cert.as_ref()).unwrap();
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let server = rustls::ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![cert],
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(made.signing_key.serialize_der())),
            )
            .unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(server));
        tokio::spawn(async move {
            while let Ok((tcp, _)) = listener.accept().await {
                let _ = acceptor.accept(tcp).await;
            }
        });

        let got = tls_key("https://edge.example", Some(&addr)).await.unwrap();
        assert_eq!(got, expected);
        assert!(tls_key("http://edge.example", Some(&addr)).await.is_err());
        assert!(tls_key("https://edge.example", Some("127.0.0.1:1"))
            .await
            .is_err());
    }
}
