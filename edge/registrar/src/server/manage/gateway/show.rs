//! What the gateway page shows of this edge's links: its uplink to a hub
//! and the secondary cluster it is in.

use serde_json::Value;

use super::{AppState, UplinkFile};

impl AppState {
    /// The uplink as set, and how many boxes it relays now.
    pub(super) async fn uplink_view(&self) -> Value {
        match self.opts.uplink() {
            None => Value::Null,
            Some(u) => {
                let file = tokio::fs::read(u.file())
                    .await
                    .ok()
                    .and_then(|b| serde_json::from_slice::<UplinkFile>(&b).ok());
                let relaying = tokio::fs::read(u.tunnel_config())
                    .await
                    .ok()
                    .and_then(|b| serde_json::from_slice::<crate::tunnel::ClientFile>(&b).ok())
                    .map_or(0, |f| f.services().len());
                serde_json::json!({
                    "set": file.as_ref().map(|f| serde_json::json!({
                        "id": f.id(),
                        "registrarUrl": f.registrar_url(),
                        "tunnelEndpoint": f.tunnel_endpoint(),
                    })),
                    "relaying": relaying,
                })
            }
        }
    }

    /// The secondary cluster, secret included: this page is the only place
    /// the owner reads it to join another gateway.
    pub(super) async fn cluster_view(&self) -> Value {
        match &self.secondary {
            None => Value::Null,
            Some(sec) => {
                let file = crate::server::read_cluster_file(sec.opts.file()).await;
                serde_json::json!({
                    "joined": file.as_ref().map(|f| {
                        let mut gateways = vec![serde_json::json!({
                            "member": f.member(),
                            "url": sec.opts.self_url(),
                        })];
                        gateways.extend(
                            sec.peers
                                .alive(sec.opts.interval() * 3, std::time::Instant::now())
                                .into_iter()
                                .map(|g| serde_json::json!({ "member": g.member(), "url": g.url() })),
                        );
                        serde_json::json!({
                            "name": f.name(),
                            "member": f.member(),
                            "secret": f.secret(),
                            "url": sec.opts.self_url(),
                            "gateways": gateways,
                        })
                    }),
                })
            }
        }
    }
}
