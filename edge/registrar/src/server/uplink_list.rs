//! Which boxes an uplink pass asks the hub to relay, and the tunnel client
//! service each of them would get.

use super::super::registry::SnapshotTenant;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use losos_edge_graph::Who;
use miette::{miette, Context, IntoDiagnostic, Result};

use super::{record_hub_routes, write_main_cluster, AppState, Secondary, TenantEntry};
use crate::action::Action;
use crate::config::UplinkService;
use crate::edge_client::EdgeClient;
use crate::relay::{self, RelayReq, RelayResp, RelayTenant};
use crate::secondary::ClusterFile;

impl AppState {
    /// The direct tenants whose token file reads, with hostnames from the
    /// whitelist, as `<uplink>.<box>` services. In a secondary cluster only
    /// the boxes this gateway heard last (`secondary::Peers::holds`), so
    /// the hub's route for a box does not flip between two uplinks.
    pub(super) async fn uplink_listing(
        &self,
        uplink: &str,
        tenants: &HashMap<String, TenantEntry>,
        cluster: Option<&(Arc<Secondary>, ClusterFile)>,
    ) -> (Vec<RelayTenant>, Vec<UplinkService>) {
        let ages = self.reg.export().await.into_tenants();
        let now = std::time::Instant::now();
        let mut listed: Vec<RelayTenant> = Vec::new();
        let mut services: Vec<UplinkService> = Vec::new();
        for v in self.reg.views().await {
            let Some(entry) = tenants.get(v.id()) else {
                continue;
            };
            if let Some((sec, file)) = cluster {
                let ago = ages.get(v.id()).map_or(0, SnapshotTenant::seen_ago_secs);
                let mine = now.checked_sub(Duration::from_secs(ago)).unwrap_or(now);
                if !sec.peers.holds(file.member(), v.id(), mine) {
                    continue;
                }
            }
            let pass = self
                .passes
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .get(v.id())
                .cloned();
            listed.push(
                RelayTenant::build()
                    .id(v.id().clone())
                    .hostname(entry.hostname.trim().to_string())
                    .pass(pass)
                    .tls(v.tls().clone())
                    .done(),
            );
            services.push(UplinkService::new(
                format!("{uplink}.{}", v.id()),
                v.tunnel_port(),
            ));
        }
        if listed.len() > relay::MAX_RELAYED {
            tracing::warn!(
                target: Action::Uplink.target(),
                "{} boxes here but a hub relays at most {}; the rest wait",
                listed.len(),
                relay::MAX_RELAYED,
            );
            listed.truncate(relay::MAX_RELAYED);
        }
        (listed, services)
    }

    /// Ask the hub at `hub` to relay `body`'s boxes, keep the routes and
    /// members it answers with, and return the ids it accepted.
    pub(super) async fn post_relay(
        &self,
        client: &EdgeClient,
        hub: &str,
        body: &RelayReq,
    ) -> Result<HashSet<String>> {
        let who = Who::new(body.appliance_id(), body.token());
        match client.post(hub, "/relay", body, who).await {
            Ok(r) if r.status().is_success() => {
                let resp: RelayResp = serde_json::from_str(r.body())
                    .into_diagnostic()
                    .context("parse /relay")?;
                for refused in resp.refused() {
                    tracing::warn!(
                        target: Action::Uplink.target(),
                        "the hub does not relay {}: {}",
                        refused.id(),
                        refused.reason(),
                    );
                }
                record_hub_routes(self, resp.routes()).await;
                write_main_cluster(self, resp.members()).await;
                Ok(resp.accepted().iter().map(|a| a.id().clone()).collect())
            }
            Ok(r) => Err(miette!("hub {hub}/relay answered {}", r.status())),
            Err(e) => Err(miette!("hub {hub}/relay: {e}")),
        }
    }
}
