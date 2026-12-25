//! An edge and a caller that asks it both ways.

use super::super::common;
use super::super::common::Edge;
use super::super::get;
use super::super::key;
use super::super::METRICS;
use axum::Router;
use losos_registrar::opts::ManageOpts;
use losos_registrar::relay::UplinkOpts;
use losos_registrar::secondary::SecondaryOpts;
use serde_json::json;
use serde_json::Value;

/// An edge gateway with everything the page shows: an uplink, a secondary
/// cluster, boxes that enrol, an owner and a Traefik with counters.
pub(super) struct Gateway {
    edge: Edge,
    key: String,
}

impl Gateway {
    pub(super) async fn start() -> Gateway {
        let traefik = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/metrics", traefik.local_addr().unwrap());
        let app = Router::new().route("/metrics", axum::routing::get(|| async { METRICS }));
        tokio::spawn(async move { axum::serve(traefik, app).await.unwrap() });
        let edge = Edge::start_custom("manage-graph", &[], |opts, dir| {
            opts.set_manage(Some(
                ManageOpts::build()
                    .key_file(dir.path_str("manage-key"))
                    .ui_dir(None)
                    .traefik_metrics(Some(url))
                    .done(),
            ));
            opts.set_gateway(Some(common::claimed_gateway(&dir.join("gateway"))));
            opts.set_enrol_dir(Some(dir.path_str("enrolled")));
            opts.set_uplink(Some(
                UplinkOpts::build()
                    .file(dir.path_str("edge/uplink.json"))
                    .tunnel_config(dir.path_str("uplink-tunnel.json"))
                    .interval(std::time::Duration::from_hours(1))
                    .done(),
            ));
            opts.set_secondary(Some(
                SecondaryOpts::build()
                    .file(dir.path_str("edge/cluster.json"))
                    .self_url("http://gw-a.local:8443".into())
                    .self_tunnel("gw-a.local:2333".into())
                    .interval(std::time::Duration::from_hours(1))
                    .done(),
            ));
        })
        .await;
        let key = key(&edge);
        Gateway { edge, key }
    }

    /// An edge that has no manage key.
    pub(super) fn keyless(edge: Edge) -> Gateway {
        let key = String::new();
        Gateway { edge, key }
    }

    pub(super) fn edge(&self) -> &Edge {
        &self.edge
    }

    pub(super) fn key(&self) -> &str {
        &self.key
    }

    pub(super) async fn shutdown(self) {
        self.edge.shutdown().await;
    }

    /// One request with `key`, as the page sends it.
    pub(super) async fn post(&self, key: Option<&str>, kind: &str, body: String) -> (u16, String) {
        let url = format!("{}/manage/api/graphql", self.edge.base());
        let mut request = self.edge.client().post(url).header("content-type", kind);
        if let Some(key) = key {
            request = request.bearer_auth(key);
        }
        let said = request.body(body).send().await.unwrap();
        (said.status().as_u16(), said.text().await.unwrap())
    }

    /// The whole answer to `query`.
    pub(super) async fn ask(&self, query: &str, variables: Value) -> Value {
        let body = json!({ "query": query, "variables": variables }).to_string();
        let (status, text) = self.post(Some(&self.key), "application/json", body).await;
        assert_eq!(status, 200, "{text}");
        serde_json::from_str(&text).unwrap()
    }

    /// What `field` answers, with no error beside it.
    pub(super) async fn field(&self, field: &str, query: &str, variables: Value) -> Value {
        let mut said = self.ask(query, variables).await;
        assert!(said.get("errors").is_none(), "{said}");
        said["data"][field].take()
    }

    /// The JSON route's own answer.
    pub(super) async fn route(&self, path: &str) -> Value {
        let (status, body) = get(&self.edge, path, Some(&self.key)).await;
        assert_eq!(status, 200, "{body}");
        serde_json::from_str(&body).unwrap()
    }

    /// `value` without its nulls: GraphQL says null where a route leaves a
    /// key out.
    pub(super) fn known(value: Value) -> Value {
        match value {
            Value::Object(fields) => fields
                .into_iter()
                .filter(|(_, value)| !value.is_null())
                .map(|(name, value)| (name, Self::known(value)))
                .collect(),
            Value::Array(items) => items.into_iter().map(Self::known).collect(),
            value => value,
        }
    }

    pub(super) fn whole_gateway() -> &'static str {
        "{ gateway { name enrolled
            passport { edgeKey claimed owner { fingerprint userId } }
            uplink { relaying set { id registrarUrl tunnelEndpoint } }
            cluster { joined { name member secret url gateways { member url } } }
            main { site gateway cluster boxes tier }
            edge { measured { ...every } defaults { ...every } } } }
        fragment every on EdgeSettings { heartbeat_ttl_secs reconcile_interval_secs
            market { fee_bps coin_fee_limit_bps offline_refund_after_secs currency direct_pay } }"
    }

    pub(super) fn whole_statistics() -> &'static str {
        "{ statistics { available reason since codes protocols
            totals { requests clientErrors serverErrors bytesIn bytesOut openConnections }
            perMinute { at requests serverErrors bytesOut p95Ms }
            routes { name host requests serverErrors bytesOut p95Ms } } }"
    }

    /// The gateway's settings, once both ways give the same.
    pub(super) async fn same_gateway(&self) -> Value {
        let asked = self
            .field("gateway", Self::whole_gateway(), json!({}))
            .await;
        let route = self.route("/manage/api/gateway").await;
        assert_eq!(Self::known(asked), Self::known(route.clone()));
        route
    }
}
