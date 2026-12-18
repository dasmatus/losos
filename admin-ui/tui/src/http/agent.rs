//! The ureq agent every [`super::Http`] starts from: on a computer it
//! resolves `.local` names over mDNS itself ([`crate::local_name`]); the
//! browser build has no sockets and keeps ureq's own resolver.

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
}
