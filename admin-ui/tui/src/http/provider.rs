//! Which cryptography a TLS connection of the client uses.

use rustls::crypto::CryptoProvider;

use super::Http;

impl Http {
    /// aws-lc-rs puts the X25519MLKEM768 hybrid first.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn provider() -> CryptoProvider {
        rustls::crypto::aws_lc_rs::default_provider()
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn provider() -> CryptoProvider {
        super::browser::NoSockets::provider()
    }
}
