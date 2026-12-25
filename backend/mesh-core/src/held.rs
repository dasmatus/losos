//! The settings a take from the mesh mirror may not change: what the box
//! trusts, and where it fetches code from. One compromised box must not turn
//! a signed mirror into root on the others, so the owner sets these on each
//! box. A held setting missing on one side is a change too: it falls back to
//! its default there.

use alloc::string::String;
use losos_state_core::overrides::Change;

use losos_state_core::overrides::Overrides;

/// One held setting: an option name, or a prefix covering a whole group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    UpgradeFlakeUri,
    Cache,
    Autoprovision,
    Admin,
    Backend,
    Hardening,
    ConfigRepo,
    Installer,
    Access,
    Proxy,
    Edge,
    Rqlite,
    EdgeRegistrar,
    EdgeTunnelEndpoint,
    EdgeTunnelPin,
    EdgeToken,
    EdgeBans,
    Keyring,
    TagUrl,
    TagMeshUrl,
}

impl Held {
    fn all() -> [Held; 20] {
        [
            Held::UpgradeFlakeUri,
            Held::Cache,
            Held::Autoprovision,
            Held::Admin,
            Held::Backend,
            Held::Hardening,
            Held::ConfigRepo,
            Held::Installer,
            Held::Access,
            Held::Proxy,
            Held::Edge,
            Held::Rqlite,
            Held::EdgeRegistrar,
            Held::EdgeTunnelEndpoint,
            Held::EdgeTunnelPin,
            Held::EdgeToken,
            Held::EdgeBans,
            Held::Keyring,
            Held::TagUrl,
            Held::TagMeshUrl,
        ]
    }

    fn name(self) -> &'static str {
        match self {
            Held::UpgradeFlakeUri => "upgradeFlakeUri",
            Held::Cache => "cache",
            Held::Autoprovision => "autoprovision",
            Held::Admin => "admin",
            Held::Backend => "backend",
            Held::Hardening => "hardening",
            Held::ConfigRepo => "configRepo",
            Held::Installer => "installer",
            Held::Access => "access",
            Held::Proxy => "proxy",
            Held::Edge => "edge",
            Held::Rqlite => "identity.rqlite",
            Held::EdgeRegistrar => "edgeGateway.registrarUrl",
            Held::EdgeTunnelEndpoint => "edgeGateway.tunnelEndpoint",
            Held::EdgeTunnelPin => "edgeGateway.tunnelPinFile",
            Held::EdgeToken => "edgeGateway.tokenFile",
            Held::EdgeBans => "edgeGateway.bansFile",
            Held::Keyring => "keyring",
            Held::TagUrl => "tag.url",
            Held::TagMeshUrl => "tag.meshUrl",
        }
    }

    /// Does this entry cover the option `key` (a name under `losos.`)? The
    /// list of trusted keys is the one autoprovision setting that travels,
    /// so the owner enrols a new box once and every box learns it.
    fn covers(self, key: &str) -> bool {
        if key == "autoprovision.trustedKeys" {
            return false;
        }
        let name = self.name();
        key == name || key.strip_prefix(name).is_some_and(|r| r.starts_with('.'))
    }

    /// The first held option whose value differs between this box's
    /// `overrides.nix` and the mirror's, or `None` when a take keeps them all.
    #[must_use]
    pub fn first_change(local: &str, remote: &str) -> Option<String> {
        Overrides::new(local)
            .changes_to(remote)
            .into_iter()
            .map(Change::into_key)
            .find(|key| Self::all().iter().any(|held| held.covers(key)))
    }
}
