//! The body of `/heartbeat`: a box saying it is alive, and how it is.

use serde::Deserialize;

/// As on `RegisterReq` where the fields are the same.
#[derive(Debug, Deserialize)]
pub(super) struct HeartbeatReq {
    pub(super) appliance_id: String,
    pub(super) token: String,
    /// Whether the appliance was idle when it sent this.
    ///
    /// Optional so an appliance that predates idle reporting still heartbeats;
    /// absent is recorded as BUSY, never as idle. The failure that costs an
    /// owner is lending their box out while they are using it, so every
    /// unknown resolves that way.
    #[serde(default)]
    pub(super) idle: Option<bool>,
    /// The memory the box lends to AI models now, MiB. Absent is none.
    #[serde(default)]
    pub(super) llm_mib: Option<u64>,
    /// As on `RegisterReq`.
    #[serde(default)]
    pub(super) relay_pass: Option<String>,
    /// The box's owner lets this edge manage it (`manage`). Absent is no.
    #[serde(default)]
    pub(super) managed: bool,
    /// The names the box ends TLS for itself (`crate::passthrough`); absent
    /// leaves its TLS to this edge, as before.
    #[serde(default)]
    pub(super) tls: Option<Vec<String>>,
    /// Load per core in hundredths (`crate::failover`); absent is calm.
    #[serde(default)]
    pub(super) load: Option<u32>,
    /// The box's hivemind, for failover to a paired standby; absent is none.
    #[serde(default)]
    pub(super) hive: Option<crate::failover::Hive>,
}
