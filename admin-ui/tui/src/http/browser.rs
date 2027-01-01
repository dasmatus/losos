//! The browser build's TLS settings. A page opens no sockets, so the client
//! never connects there; the settings only have to exist. rustls deprecates
//! ring's whole provider and aws-lc-rs does not build for the browser, so
//! this one trusts no signature and makes no randomness: a connection that
//! did start would be refused.

use std::sync::Arc;

use rustls::crypto::WebPkiSupportedAlgorithms;
use rustls::crypto::{ring, CryptoProvider, GetRandomFailed, KeyProvider, SecureRandom};
use rustls::pki_types::PrivateKeyDer;
use rustls::{sign::SigningKey, Error};

/// Refuses whatever a TLS connection would need.
#[derive(Debug)]
pub(crate) struct NoSockets;

impl NoSockets {
    pub(crate) fn provider() -> CryptoProvider {
        CryptoProvider {
            cipher_suites: ring::DEFAULT_CIPHER_SUITES.to_vec(),
            kx_groups: ring::DEFAULT_KX_GROUPS.to_vec(),
            signature_verification_algorithms: WebPkiSupportedAlgorithms {
                all: &[],
                mapping: &[],
            },
            secure_random: &NoSockets,
            key_provider: &NoSockets,
        }
    }
}

impl SecureRandom for NoSockets {
    fn fill(&self, _: &mut [u8]) -> Result<(), GetRandomFailed> {
        Err(GetRandomFailed)
    }
}

impl KeyProvider for NoSockets {
    fn load_private_key(&self, _: PrivateKeyDer<'static>) -> Result<Arc<dyn SigningKey>, Error> {
        Err(Error::General("the browser opens no connection".into()))
    }
}
