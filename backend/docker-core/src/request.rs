//! What lososd asks a daemon, as the Engine API wants it written.

use crate::{Missing, Overlay};
use alloc::borrow::ToOwned as _;
use alloc::format;
use alloc::string::String;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde_json::{json, Value};

/// One request to a daemon.
#[derive(Clone, PartialEq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Request {
    method: &'static str,
    path: String,
    body: Option<Value>,
}

impl Request {
    fn get(path: &str) -> Self {
        Self {
            method: "GET",
            path: path.to_owned(),
            body: None,
        }
    }

    fn post(path: String, body: Value) -> Self {
        Self {
            method: "POST",
            path,
            body: Some(body),
        }
    }

    #[must_use]
    pub fn version() -> Self {
        Self::get("/version")
    }

    #[must_use]
    pub fn info() -> Self {
        Self::get("/info")
    }

    #[must_use]
    pub fn swarm() -> Self {
        Self::get("/swarm")
    }

    #[must_use]
    pub fn nodes() -> Self {
        Self::get("/nodes")
    }

    #[must_use]
    pub fn services() -> Self {
        Self::get("/services")
    }

    /// The running containers that are a Swarm's tasks.
    #[must_use]
    pub fn tasks_here() -> Self {
        let filter = r#"{"label":["com.docker.swarm.task.id"]}"#;
        let encoded = utf8_percent_encode(filter, NON_ALPHANUMERIC);
        Self::get(&format!("/containers/json?filters={encoded}"))
    }

    /// Start a Swarm that answers at `advertise`.
    #[must_use]
    pub fn init(overlay: Overlay, advertise: &str) -> Self {
        Self::post("/swarm/init".to_owned(), overlay.addresses(advertise))
    }

    /// Make the network every mesh Swarm starts with.
    #[must_use]
    pub fn mesh_network(overlay: Overlay) -> Self {
        Self::post("/networks/create".to_owned(), overlay.mesh_network())
    }

    /// Join the Swarm of `managers` with this token.
    #[must_use]
    pub fn join(overlay: Overlay, managers: &[String], token: &str, advertise: &str) -> Self {
        let mut body = overlay.addresses(advertise);
        body["RemoteAddrs"] = json!(managers);
        body["JoinToken"] = json!(token);
        Self::post("/swarm/join".to_owned(), body)
    }

    /// Leave the Swarm, forced, so the last manager can leave too.
    #[must_use]
    pub fn leave() -> Self {
        Self {
            method: "POST",
            path: "/swarm/leave?force=1".to_owned(),
            body: None,
        }
    }

    /// Set autolock to `on` over the `/swarm` answer, the rest of its spec
    /// kept, or `None` when it already is.
    ///
    /// # Errors
    /// The answer has no version to update.
    pub fn autolock(swarm: &Value, on: bool) -> Result<Option<Self>, Missing> {
        let mut spec = swarm["Spec"].clone();
        let was = spec["EncryptionConfig"]["AutoLockManagers"].as_bool() == Some(true);
        if was == on {
            return Ok(None);
        }
        spec["EncryptionConfig"]["AutoLockManagers"] = json!(on);
        let version = Self::version_of(swarm).ok_or(Missing::SwarmVersion)?;
        let path = format!("/swarm/update?version={version}");
        Ok(Some(Self::post(path, spec)))
    }

    #[must_use]
    pub fn unlock_key() -> Self {
        Self::get("/swarm/unlockkey")
    }

    /// Give a locked engine its key.
    #[must_use]
    pub fn unlock(key: &str) -> Self {
        Self::post("/swarm/unlock".to_owned(), json!({ "UnlockKey": key }))
    }

    #[must_use]
    pub fn node(id: &str) -> Self {
        Self::get(&format!("/nodes/{id}"))
    }

    /// Give the node this spec, over the `current` answer it was made from.
    ///
    /// # Errors
    /// The answer has no version to update.
    pub fn update_node(id: &str, current: &Value, spec: Value) -> Result<Self, Missing> {
        let version = Self::version_of(current).ok_or(Missing::NodeVersion)?;
        let path = format!("/nodes/{id}/update?version={version}");
        Ok(Self::post(path, spec))
    }

    /// Make the node a `manager` or a `worker`, the rest of its spec kept.
    ///
    /// # Errors
    /// The answer has no version to update.
    pub fn set_role(id: &str, current: &Value, role: &str) -> Result<Self, Missing> {
        let mut spec = current["Spec"].clone();
        spec["Role"] = json!(role);
        Self::update_node(id, current, spec)
    }

    #[must_use]
    pub fn remove_node(id: &str) -> Self {
        Self {
            method: "DELETE",
            path: format!("/nodes/{id}?force=true"),
            body: None,
        }
    }

    /// Docker takes an update only with the version it was read at.
    fn version_of(answer: &Value) -> Option<u64> {
        answer["Version"]["Index"].as_u64()
    }
}
