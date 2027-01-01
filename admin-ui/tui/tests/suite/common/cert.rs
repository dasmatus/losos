//! A certificate for the mock box.

use super::Cert;

impl Cert {
    pub(crate) fn new() -> Cert {
        let made = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into(), "localhost".into()])
            .unwrap();
        Cert {
            pem: made.cert.pem(),
            key: made.signing_key.serialize_pem(),
            der: made.cert.der().to_vec(),
            #[cfg(not(target_arch = "wasm32"))]
            key_der: made.signing_key.serialize_der(),
            spki: rcgen::PublicKeyData::subject_public_key_info(&made.signing_key),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn key_der(&self) -> &Vec<u8> {
        &self.key_der
    }

    /// The mock box takes the process's provider, and this build of rustls has
    /// two to choose from. Another test may have named it already.
    pub(crate) fn config(&self) -> tiny_http::SslConfig {
        #[cfg(not(target_arch = "wasm32"))]
        drop(rustls::crypto::aws_lc_rs::default_provider().install_default());
        tiny_http::SslConfig {
            certificate: self.pem.clone().into_bytes(),
            private_key: self.key.clone().into_bytes(),
        }
    }

    /// What the client pins: the SHA-256 of the DER, hex.
    pub(crate) fn pin(&self) -> String {
        use sha2::Digest;
        hex::encode(sha2::Sha256::digest(&self.der))
    }
}
