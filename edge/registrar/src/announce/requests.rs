//! The bodies of the announce loop's two calls.

use serde::Serialize;

#[derive(Serialize, losos_fields::Fields)]
#[fields(build)]
pub(super) struct RegisterReq<'a> {
    appliance_id: &'a str,
    token: &'a str,
    hostname: &'a str,
    /// The relay pass from this box's official edge (`crate::routes`), for a
    /// local edge to forward. Left out when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    relay_pass: Option<&'a str>,
}

#[derive(Serialize, losos_fields::Fields)]
#[fields(build)]
pub(super) struct HeartbeatReq<'a> {
    appliance_id: &'a str,
    token: &'a str,
    /// Whether this box is free right now (a load average, see `crate::idle`).
    /// Sent on every heartbeat, not only on change: the edge counts a report
    /// older than the heartbeat TTL as busy, so a box that goes quiet stops
    /// being scheduled onto without anyone having to notice.
    idle: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    relay_pass: Option<&'a str>,
    /// The owner lets this edge manage the box's `LosOS` Cloud, `LosOS` Repos and
    /// apps (`crate::server::manage`). Only lets the edge's page list it:
    /// the box decides what the edge may do on every call it makes.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    managed: bool,
    /// The memory this box lends to AI models now, MiB (`crate::inference`).
    /// Left out when it lends none.
    #[serde(skip_serializing_if = "Option::is_none")]
    llm_mib: Option<u64>,
    /// The names this box ends TLS for itself (`crate::passthrough`). Left
    /// out when it leaves TLS to the edge.
    #[serde(skip_serializing_if = "Option::is_none")]
    tls: Option<Vec<String>>,
    /// Load per core in hundredths, then hivemind (`crate::failover`).
    #[serde(skip_serializing_if = "Option::is_none")]
    load: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hive: Option<crate::failover::Hive>,
    /// This box's accounts, for an edge that asked (`crate::sign_in`).
    #[serde(skip_serializing_if = "Option::is_none")]
    sign_in: Option<crate::sign_in::Report>,
}
