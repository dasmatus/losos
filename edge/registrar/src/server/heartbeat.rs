//! The body of `/heartbeat`: a box saying it is alive, and how it is.

use serde::Deserialize;

/// As on `RegisterReq` where the fields are the same.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub(super) struct HeartbeatReq {
    appliance_id: String,
    token: String,
    /// Whether the appliance was idle when it sent this. Absent (an older
    /// box) is BUSY, never idle: lending a box out while its owner uses it
    /// is the failure that costs them, so every unknown resolves that way.
    #[serde(default)]
    idle: Option<bool>,
    /// The memory the box lends to AI models now, MiB. Absent is none.
    #[serde(default)]
    llm_mib: Option<u64>,
    /// As on `RegisterReq`.
    #[serde(default)]
    relay_pass: Option<String>,
    /// The box joined this edge, which manages it (`manage`). Absent is no.
    #[serde(default)]
    managed: bool,
    /// The names the box ends TLS for itself (`crate::passthrough`); absent
    /// leaves its TLS to this edge, as before.
    #[serde(default)]
    tls: Option<Vec<String>>,
    /// Load per core in hundredths (`crate::failover`); absent is calm.
    #[serde(default)]
    load: Option<u32>,
    /// The box's hivemind, for failover to a paired standby; absent is none.
    #[serde(default)]
    hive: Option<crate::failover::Hive>,
}
