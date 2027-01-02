//! The body of `/heartbeat`: a box saying it is alive, and how it is.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::AppState;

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
    /// The box's accounts, for the sign-in address (`crate::sign_in`).
    #[serde(default)]
    sign_in: Option<crate::sign_in::Report>,
}

impl HeartbeatReq {
    /// The reply to a heartbeat the edge took: what it has to say to the box,
    /// or nothing.
    pub(super) fn taken(answer: Map<String, Value>) -> Response {
        if answer.is_empty() {
            return StatusCode::NO_CONTENT.into_response();
        }
        Json(Value::Object(answer)).into_response()
    }
}

impl AppState {
    /// Keep (or forget) the relay pass a box of this edge just sent, for the
    /// uplink. Only a pass-shaped string is kept, so a heartbeat cannot park
    /// anything else in memory; this edge cannot check the pass itself, only
    /// the hub that issued it can.
    pub(super) fn remember_pass(&self, id: &str, pass: Option<&str>) {
        let mut passes = self
            .passes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match pass
            .map(str::trim)
            .filter(|p| crate::routes::well_formed_pass(p))
        {
            Some(p) => {
                passes.insert(id.to_string(), p.to_string());
            }
            None => {
                passes.remove(id);
            }
        }
    }
}
