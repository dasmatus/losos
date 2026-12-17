//! The bodies of the announce loop's two calls.

use serde::Serialize;

#[derive(Serialize)]
pub(super) struct RegisterReq<'a> {
    pub(super) appliance_id: &'a str,
    pub(super) token: &'a str,
    pub(super) hostname: &'a str,
    /// The relay pass from this box's official edge (`crate::routes`), for a
    /// local edge to forward. Left out when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) relay_pass: Option<&'a str>,
}

#[derive(Serialize)]
pub(super) struct HeartbeatReq<'a> {
    pub(super) appliance_id: &'a str,
    pub(super) token: &'a str,
    /// Whether this box is free right now (a load average, see `crate::idle`).
    /// Sent on every heartbeat, not only on change: the edge counts a report
    /// older than the heartbeat TTL as busy, so a box that goes quiet stops
    /// being scheduled onto without anyone having to notice.
    pub(super) idle: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) relay_pass: Option<&'a str>,
    /// The owner lets this edge manage the box's `LosOS` Cloud, `LosOS` Repos and
    /// apps (`crate::server::manage`). Only lets the edge's page list it:
    /// the box decides what the edge may do on every call it makes.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) managed: bool,
    /// The memory this box lends to AI models now, MiB (`crate::inference`).
    /// Left out when it lends none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) llm_mib: Option<u64>,
    /// The names this box ends TLS for itself (`crate::passthrough`). Left
    /// out when it leaves TLS to the edge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) tls: Option<Vec<String>>,
    /// Load per core in hundredths, then hivemind (`crate::failover`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) load: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) hive: Option<crate::failover::Hive>,
}
