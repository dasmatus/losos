//! The ureq agent every [`super::Http`] starts from: on a computer it
//! resolves `.local` names over mDNS itself ([`crate::local_name`]); the
//! browser build has no sockets and keeps ureq's own resolver.

use std::sync::Arc;
use std::time::Duration;

/// Where agents come from.
pub(super) struct Agent;

impl Agent {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn builder() -> ureq::AgentBuilder {
        ureq::AgentBuilder::new().resolver(crate::local_name::resolver::LocalResolver::lan())
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn builder() -> ureq::AgentBuilder {
        ureq::AgentBuilder::new()
    }

    /// One agent for calls, which end within two minutes, and one for files,
    /// which take what they take as long as something moves.
    pub(super) fn pair(config: &Arc<rustls::ClientConfig>) -> (ureq::Agent, ureq::Agent) {
        let agent = || {
            Agent::builder()
                .tls_config(config.clone())
                .timeout_connect(Duration::from_secs(15))
                .redirects(0)
        };
        let still = Duration::from_secs(120);
        let streams = agent().timeout_read(still).timeout_write(still);
        (agent().timeout(still).build(), streams.build())
    }
}
