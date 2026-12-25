//! `POST /manage/api/graphql`: the same answers and refusals as the manage
//! page's JSON routes, for the holder of the manage key alone.

mod graph_changes;
mod graph_refusals;
mod graph_routes;

use axum::Router;
use losos_registrar::opts::ManageOpts;
use losos_registrar::relay::UplinkOpts;
use losos_registrar::secondary::SecondaryOpts;
use serde_json::{json, Value};

use super::common::{self, Edge};
use super::{get, key, METRICS, TOKEN};

/// An edge gateway with everything the page shows: an uplink, a secondary
/// cluster, boxes that enrol, an owner and a Traefik with counters.
struct Gateway {
    edge: Edge,
    key: String,
}

impl Gateway {
    async fn start() -> Gateway {
        let traefik = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/metrics", traefik.local_addr().unwrap());
        let app = Router::new().route("/metrics", axum::routing::get(|| async { METRICS }));
        tokio::spawn(async move { axum::serve(traefik, app).await.unwrap() });
        let edge = Edge::start_custom("manage-graph", &[], |opts, dir| {
            opts.manage = Some(ManageOpts {
                key_file: dir.path_str("manage-key"),
                ui_dir: None,
                traefik_metrics: Some(url),
            });
            opts.gateway = Some(common::claimed_gateway(&dir.join("gateway")));
            opts.enrol_dir = Some(dir.path_str("enrolled"));
            opts.uplink = Some(UplinkOpts {
                file: dir.path_str("edge/uplink.json"),
                tunnel_config: dir.path_str("uplink-tunnel.json"),
                interval: std::time::Duration::from_hours(1),
            });
            opts.secondary = Some(SecondaryOpts {
                file: dir.path_str("edge/cluster.json"),
                self_url: "http://gw-a.local:8443".into(),
                self_tunnel: "gw-a.local:2333".into(),
                interval: std::time::Duration::from_hours(1),
            });
        })
        .await;
        let key = key(&edge);
        Gateway { edge, key }
    }

    /// One request with `key`, as the page sends it.
    async fn post(&self, key: Option<&str>, kind: &str, body: String) -> (u16, String) {
        let url = format!("{}/manage/api/graphql", self.edge.base);
        let mut request = self.edge.client.post(url).header("content-type", kind);
        if let Some(key) = key {
            request = request.bearer_auth(key);
        }
        let said = request.body(body).send().await.unwrap();
        (said.status().as_u16(), said.text().await.unwrap())
    }

    /// The whole answer to `query`.
    async fn ask(&self, query: &str, variables: Value) -> Value {
        let body = json!({ "query": query, "variables": variables }).to_string();
        let (status, text) = self.post(Some(&self.key), "application/json", body).await;
        assert_eq!(status, 200, "{text}");
        serde_json::from_str(&text).unwrap()
    }

    /// What `field` answers, with no error beside it.
    async fn field(&self, field: &str, query: &str, variables: Value) -> Value {
        let mut said = self.ask(query, variables).await;
        assert!(said.get("errors").is_none(), "{said}");
        said["data"][field].take()
    }

    /// The JSON route's own answer.
    async fn route(&self, path: &str) -> Value {
        let (status, body) = get(&self.edge, path, Some(&self.key)).await;
        assert_eq!(status, 200, "{body}");
        serde_json::from_str(&body).unwrap()
    }

    /// `value` without its nulls: GraphQL says null where a route leaves a
    /// key out.
    fn known(value: Value) -> Value {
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

    fn whole_gateway() -> &'static str {
        "{ gateway { name enrolled
            passport { edgeKey claimed owner { fingerprint userId } }
            uplink { relaying set { id registrarUrl tunnelEndpoint } }
            cluster { joined { name member secret url gateways { member url } } }
            main { site gateway cluster boxes tier }
            edge { measured { ...every } defaults { ...every } } } }
        fragment every on EdgeSettings { heartbeat_ttl_secs reconcile_interval_secs
            market { fee_bps coin_fee_limit_bps offline_refund_after_secs currency direct_pay } }"
    }

    fn whole_statistics() -> &'static str {
        "{ statistics { available reason since codes protocols
            totals { requests clientErrors serverErrors bytesIn bytesOut openConnections }
            perMinute { at requests serverErrors bytesOut p95Ms }
            routes { name host requests serverErrors bytesOut p95Ms } } }"
    }

    /// The gateway's settings, once both ways give the same.
    async fn same_gateway(&self) -> Value {
        let asked = self
            .field("gateway", Self::whole_gateway(), json!({}))
            .await;
        let route = self.route("/manage/api/gateway").await;
        assert_eq!(Self::known(asked), Self::known(route.clone()));
        route
    }
}

#[tokio::test]
async fn the_boxes_and_the_statistics_are_the_same_both_ways() {
    let gateway = Gateway::start().await;
    let (status, body) = gateway
        .edge
        .register("office-box", "office-box.example.test", TOKEN)
        .await;
    assert_eq!(status, 200, "{body}");

    let query = "{ boxes { boxes { id hostname seenAgoSecs managed } } }";
    let mut asked = gateway.field("boxes", query, json!({})).await;
    let mut route = gateway.route("/manage/api/boxes").await;
    for said in [&mut asked, &mut route] {
        // A second may pass between the two.
        assert!(said["boxes"][0]["seenAgoSecs"].take().is_u64(), "{said}");
    }
    assert_eq!(asked["boxes"][0]["id"], "office-box");
    assert_eq!(asked, route);

    let query = Gateway::whole_statistics();
    let mut asked = Value::Null;
    for _ in 0..50 {
        asked = gateway.field("statistics", query, json!({})).await;
        if asked["routes"][0]["host"].is_string() {
            break;
        }
        // Nothing read yet is an answer too, with its reason.
        assert!(asked["available"] == true || asked["reason"].is_string());
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(asked["codes"]["2xx"], 40.0, "{asked}");
    let route = gateway.route("/manage/api/statistics").await;
    assert_eq!(Gateway::known(asked), Gateway::known(route));
    gateway.edge.shutdown().await;
}

#[tokio::test]
async fn the_gateways_settings_are_the_same_both_ways() {
    let gateway = Gateway::start().await;
    let empty = gateway.same_gateway().await;
    assert_eq!(empty["passport"]["claimed"], true, "{empty}");

    let measured = json!({ "version": 1,
        "passport": { "statement": "s", "signature": "g", "key": "k" },
        "fees": { "losos_bps": 200, "owner_bps": 200, "losos": {} },
        "edge": {
        "heartbeat_ttl_secs": 600, "market": { "fee_bps": 50, "currency": "eur" },
    }});
    let main = json!([{
        "site": "acme", "gateway": "gw-a", "cluster": null, "boxes": 2, "tier": "primary",
    }]);
    std::fs::write(
        gateway.edge.dir.join("gateway/measured-settings.json"),
        measured.to_string(),
    )
    .unwrap();
    std::fs::write(gateway.edge.dir.join("main-cluster.json"), main.to_string()).unwrap();
    let full = gateway.same_gateway().await;
    assert_eq!(full["edge"]["measured"]["market"]["fee_bps"], 50, "{full}");
    assert_eq!(full["main"], main, "{full}");
    gateway.edge.shutdown().await;
}
