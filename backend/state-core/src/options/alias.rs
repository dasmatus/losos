//! The older spellings of options.

/// A key an older `overrides.nix` may still spell the old way.
pub struct Alias;

impl Alias {
    /// The option `key` names today: `key` itself, unless it is an older
    /// spelling. Whatever [`crate::overrides::Overrides::settings`] still
    /// reads must pass the gate too, and an older name joined under the new
    /// one is written that way by the next Apply.
    #[must_use]
    pub fn canonical(key: &str) -> &str {
        Self::renamed()
            .iter()
            .find(|(old, _)| *old == key)
            .map_or(key, |(_, new)| new)
    }

    /// Every older spelling with the option it is today. `git.` was LosOS
    /// Repos, `proxy.edgeRatholeEndpoint` the edge tunnel before QUIC, and
    /// `tag.unslothUrl` the assistants' endpoint before the box's Ollama.
    fn renamed() -> &'static [(&'static str, &'static str)] {
        &[
            ("cfd.enable", "edgeGateway.tunnel.enable"),
            ("proxy.enable", "edgeGateway.tunnel.enable"),
            ("proxy.edgeTunnelEndpoint", "edgeGateway.tunnelEndpoint"),
            ("proxy.edgeRatholeEndpoint", "edgeGateway.tunnelEndpoint"),
            ("proxy.bansFile", "edgeGateway.bansFile"),
            ("proxy.registrarUrl", "edgeGateway.registrarUrl"),
            ("proxy.hostname", "edgeGateway.hostname"),
            ("proxy.applianceId", "edgeGateway.applianceId"),
            ("proxy.tokenFile", "edgeGateway.tokenFile"),
            ("proxy.tunnelPinFile", "edgeGateway.tunnelPinFile"),
            (
                "proxy.tlsPassthrough.enable",
                "edgeGateway.tlsPassthrough.enable",
            ),
            (
                "proxy.tlsPassthrough.acmeServer",
                "edgeGateway.tlsPassthrough.acmeServer",
            ),
            (
                "proxy.tlsPassthrough.acmeEmail",
                "edgeGateway.tlsPassthrough.acmeEmail",
            ),
            ("proxy.pauseSharingAfter", "edgeGateway.pauseSharingAfter"),
            ("proxy.gateways.tpmRoots", "edgeGateway.trust.tpmRoots"),
            ("proxy.gateways.images", "edgeGateway.trust.images"),
            ("proxy.gateways.payouts", "edgeGateway.trust.payouts"),
            (
                "proxy.gateways.domain.enable",
                "edgeGateway.trust.domain.enable",
            ),
            (
                "proxy.gateways.domain.server",
                "edgeGateway.trust.domain.server",
            ),
            (
                "proxy.gateways.domain.trustAnchors",
                "edgeGateway.trust.domain.trustAnchors",
            ),
            (
                "proxy.gateways.domain.trustAnchorRoot",
                "edgeGateway.trust.domain.trustAnchorRoot",
            ),
            ("proxy.heartbeatInterval", "edgeGateway.heartbeatInterval"),
            ("proxy.registrar.package", "edgeGateway.registrar.package"),
            ("git.enable", "repos.enable"),
            ("git.site.requireSignIn", "repos.site.requireSignIn"),
            ("git.site.defaultPrivate", "repos.site.defaultPrivate"),
            ("git.site.pushCreate", "repos.site.pushCreate"),
            ("tag.unslothUrl", "tag.url"),
            ("ai.assistant.enable", "assistant.enable"),
            ("ai.builder.enable", "builder.enable"),
            ("ai.tag.enable", "tag.enable"),
            ("ai.lend.enable", "inference.lend.enable"),
            ("ai.callsAgent.enable", "calls.agent.enable"),
            ("ai.faces.enable", "cloud.photos.faces"),
        ]
    }
}
