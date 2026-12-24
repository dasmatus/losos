//! The HTTPS client GitHub and its asset host are reached with.

use std::time::Duration;

/// The HTTPS client GitHub and its asset host are reached with.
pub(crate) struct Agent;

impl Agent {
    pub(crate) fn user_agent() -> String {
        format!("losos/{}", crate::VERSION)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn provider() -> rustls::crypto::CryptoProvider {
        rustls::crypto::aws_lc_rs::default_provider()
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn provider() -> rustls::crypto::CryptoProvider {
        rustls::crypto::ring::default_provider()
    }

    #[must_use]
    pub(crate) fn agent() -> ureq::Agent {
        let provider = std::sync::Arc::new(Agent::provider());
        let mut roots = rustls::RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let config = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("the provider supports the default versions")
            .with_root_certificates(roots)
            .with_no_client_auth();
        ureq::AgentBuilder::new()
            .tls_config(std::sync::Arc::new(config))
            .timeout_connect(Duration::from_secs(15))
            .timeout_read(Duration::from_secs(120))
            .redirects(5)
            .build()
    }
}
