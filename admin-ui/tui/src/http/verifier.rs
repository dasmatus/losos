//! The certificate check: the web's roots, or a pin, or the first one seen
//! at login, and a record of the certificate that passed only by that.

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::WebPkiServerVerifier;
use rustls::crypto::{verify_tls12_signature, verify_tls13_signature, CryptoProvider};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};

use super::Trust;

#[derive(Debug, losos_fields::Fields)]
#[fields(get(seen, seen_der, changed), build)]
pub(super) struct Verifier {
    web: Arc<WebPkiServerVerifier>,
    provider: Arc<CryptoProvider>,
    trust: Trust,
    /// The hash of a certificate that passed only by `trust`.
    seen: Mutex<Option<String>>,
    /// That certificate itself, DER, for the tools set up to pin it too.
    seen_der: Mutex<Option<Vec<u8>>>,
    /// A pinned certificate was replaced by another.
    changed: Mutex<bool>,
}

impl Verifier {
    fn sha256_hex(der: &[u8]) -> String {
        hex::encode(Sha256::digest(der))
    }
}

impl ServerCertVerifier for Verifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let public =
            self.web
                .verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now);
        let error = match public {
            Ok(verified) => return Ok(verified),
            Err(e) => e,
        };
        let hash = Self::sha256_hex(end_entity.as_ref());
        match &self.trust {
            Trust::Pinned(pin) if pin.eq_ignore_ascii_case(&hash) => {
                *self.seen.lock().unwrap() = Some(hash);
                *self.seen_der.lock().unwrap() = Some(end_entity.to_vec());
                Ok(ServerCertVerified::assertion())
            }
            Trust::Pinned(_) => {
                tracing::warn!(certificate = %hash, "not the pinned certificate");
                *self.changed.lock().unwrap() = true;
                Err(error)
            }
            Trust::FirstUse => {
                tracing::info!(certificate = %hash, %error, "certificate taken at login");
                *self.seen.lock().unwrap() = Some(hash);
                *self.seen_der.lock().unwrap() = Some(end_entity.to_vec());
                Ok(ServerCertVerified::assertion())
            }
            Trust::Public => Err(error),
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(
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
        verify_tls13_signature(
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
