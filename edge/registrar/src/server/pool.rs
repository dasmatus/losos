//! `POST /cluster/pool`: a box of the gateway's own network says it shares
//! its storage and gets the others that do (`crate::pool`). Open to the
//! same boxes as `/cluster/lan`, on the same gateways.

use axum::extract::State;
use axum::Json;
use serde::Deserialize;

use super::lan_swarm::LanJoin;
use super::{lookup_tenant, AppState};
use crate::action::Action;
use crate::error::ApiError;
use crate::pool::{Listing, Member};

#[derive(Debug, Deserialize)]
pub(super) struct PoolAsk {
    #[serde(flatten)]
    who: LanJoin,
    /// The box as the others reach it; without, it leaves the pool.
    member: Option<Member>,
}

impl PoolAsk {
    pub(super) async fn answer(
        State(st): State<AppState>,
        Json(req): Json<Self>,
    ) -> Result<Json<Listing>, ApiError> {
        req.who.admit(&st).await?;
        let gone = Self::gone(&st).await?;
        let id = req.who.appliance_id();
        let joins = req.member.is_some();
        let listing = st.pool.list(id, req.member, &gone).await?;
        if !joins {
            tracing::info!(target: Action::Join.target(), "{id} left the storage pool");
        }
        Ok(Json(listing))
    }

    /// The boxes on the list that this gateway no longer knows.
    async fn gone(st: &AppState) -> Result<Vec<String>, ApiError> {
        let tenants = st.tenants.load(st.opts.tenants_file()).await?;
        let mut gone = Vec::new();
        for id in st.pool.ids().await? {
            if lookup_tenant(st, &tenants, &id).await?.is_none() {
                gone.push(id);
            }
        }
        Ok(gone)
    }
}
