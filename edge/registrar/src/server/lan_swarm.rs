//! `POST /cluster/lan`: a box that shares with its own network asks the edge
//! gateway there for its Docker Swarm. Open to every box the gateway would
//! enrol, unlike `/cluster/join`, so it answers only where the edge's own
//! configuration says so (`losos.edgeGateway.cluster.openJoin`).

use std::path::Path;

use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};

use super::{authenticate, AppState};
use crate::action::Action;
use crate::error::ApiError;

/// Who asks: the same id, name and token the box registers with.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get(appliance_id))]
pub(super) struct LanJoin {
    appliance_id: String,
    hostname: String,
    token: String,
}

/// The manager's address and the worker token, as the file has them.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct LanSwarm {
    server_addr: String,
    token: String,
}

impl LanJoin {
    pub(super) async fn answer(
        State(st): State<AppState>,
        Json(req): Json<Self>,
    ) -> Result<Json<LanSwarm>, ApiError> {
        let swarm = LanSwarm::read(st.opts.lan_swarm_file().as_deref()).await?;
        req.admit(&st).await?;
        tracing::info!(
            target: Action::Join.target(),
            "{} of this network joins the Swarm",
            req.appliance_id,
        );
        Ok(Json(swarm))
    }

    /// Whether this is a box of the network a gateway opens itself to; one
    /// it never heard of enrols here.
    pub(super) async fn admit(&self, st: &AppState) -> Result<(), ApiError> {
        if st.opts.lan_swarm_file().is_none() {
            return Err(ApiError::ClusterForbidden);
        }
        st.enrol_on_first_contact(&self.appliance_id, &self.hostname, &self.token)
            .await?;
        let tenant = authenticate(st, &self.appliance_id, &self.token).await?;
        let own = st.enrolment.as_ref();
        if !tenant.cluster && !own.is_some_and(|own| own.owns(Path::new(&tenant.token_file))) {
            return Err(ApiError::ClusterForbidden);
        }
        Ok(())
    }
}

impl LanSwarm {
    /// The Swarm this edge opens to its network, read anew each time: the
    /// address follows the gateway's lease. 403 where it opens none, and 503
    /// while its Swarm is still starting, so a box knows to ask again.
    async fn read(file: Option<&str>) -> Result<Self, ApiError> {
        let file = file.ok_or(ApiError::ClusterForbidden)?;
        let text = tokio::fs::read_to_string(file).await;
        let swarm = text.ok().and_then(|text| serde_json::from_str(&text).ok());
        let swarm: Self = swarm.ok_or(ApiError::MeshUnconfigured)?;
        if swarm.server_addr.is_empty() || swarm.token.is_empty() {
            return Err(ApiError::MeshUnconfigured);
        }
        Ok(swarm)
    }
}
