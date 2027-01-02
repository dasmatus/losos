//! The two sides of a call: an edge that takes everything, and the box and
//! the local edge that ask it.

use std::time::Duration;

use losos_registrar::opts::{AnnounceOpts, JoinOpts};
use losos_registrar::relay::UplinkOpts;
use serde_json::{json, Value};

use crate::common::{Edge, TempDir, TenantSpec, GOOD_TOKEN};

/// An edge that takes everything.
pub(crate) fn takes(path: &str, _body: &Value) -> (u16, Value) {
    let answer = match path {
        "/register" => json!({ "tunnel_port": 7001 }),
        "/heartbeat" => json!({ "candidates": ["standby-key"] }),
        "/cluster/join" => {
            json!({ "server_addr": "https://edge:9345", "token": "SWMTKN-1", "node_name": "mattbox" })
        }
        "/relay" => json!({
            "accepted": [{ "id": "mattbox", "hostname": "mattbox.example", "tunnel_port": 7002 }],
            "refused": [],
            "routes": [{ "id": "mattbox", "domain": "own.example" }],
            "members": [{ "site": "acme", "gateway": "", "boxes": 1, "seen_ago_secs": 0 }],
        }),
        _ => return (404, json!({ "error": "no such route" })),
    };
    (200, answer)
}

pub(crate) fn announce_opts(dir: &TempDir, base: &str) -> AnnounceOpts {
    std::fs::write(dir.join("token"), GOOD_TOKEN).unwrap();
    AnnounceOpts::build()
        .registrar_url(base.to_string())
        .appliance_id("mattbox".to_string())
        .hostname("mattbox.example".to_string())
        .token_file(dir.path_str("token"))
        .heartbeat_interval(Duration::from_millis(50))
        .idle_load_threshold(0.25)
        .relay_pass_file(None)
        .managed_file(None)
        .answer_file(None)
        .llm_lend_file(None)
        .hidden_file(None)
        .tls_ready_file(None)
        .tls_names_file(None)
        .hive_file(None)
        .candidates_file(Some(dir.path_str("candidates")))
        .refused_file(Some(dir.path_str("refused")))
        .people_file(None)
        .lan_name(None)
        .done()
}

pub(crate) fn join_opts(dir: &TempDir, base: &str) -> JoinOpts {
    std::fs::write(dir.join("token"), GOOD_TOKEN).unwrap();
    JoinOpts::build()
        .registrar_url(base.to_string())
        .appliance_id("mattbox".to_string())
        .node_name("mattbox".to_string())
        .token_file(dir.path_str("token"))
        .out_token_file(dir.path_str("swarm-token"))
        .share_compute(true)
        .window_start("23:00".to_string())
        .window_end("07:00".to_string())
        .window_tz("Europe/Berlin".to_string())
        .host_vms(false)
        .host_storage(false)
        .node_id(None)
        .expect_server_addr(None)
        .done()
}

pub(crate) fn paths(calls: &[(String, Value)]) -> Vec<&str> {
    calls.iter().map(|(path, _)| path.as_str()).collect()
}

/// A local edge whose one live box is relayed through `hub`.
pub(crate) async fn spoke_of(hub: &str) -> Edge {
    let base = hub.to_string();
    let boxes = [TenantSpec::new("mattbox", "mattbox.example", GOOD_TOKEN)];
    let spoke = Edge::start_custom("graph-spoke", &boxes, move |opts, dir| {
        std::fs::write(dir.join("uplink.token"), GOOD_TOKEN).unwrap();
        std::fs::write(dir.join("hub.pin"), "4b1d".repeat(16)).unwrap();
        let uplink = json!({
            "registrar_url": base,
            "tunnel_endpoint": "hub.example:2333",
            "id": "acme",
            "token_file": dir.path_str("uplink.token"),
            "pin_file": dir.path_str("hub.pin"),
        });
        std::fs::write(dir.join("uplink.json"), uplink.to_string()).unwrap();
        opts.set_uplink(Some(
            UplinkOpts::build()
                .file(dir.path_str("uplink.json"))
                .tunnel_config(dir.path_str("uplink-tunnel.json"))
                .interval(Duration::from_millis(50))
                .done(),
        ));
    });
    let spoke = spoke.await;
    let (status, body) = spoke
        .register("mattbox", "mattbox.example", GOOD_TOKEN)
        .await;
    assert_eq!(status, 200, "{body}");
    spoke
}

/// The boxes the last `/relay` in `calls` listed.
pub(crate) fn relayed(calls: &[(String, Value)]) -> usize {
    let last = calls.iter().rfind(|(path, _)| path == "/relay");
    last.map_or(0, |(_, body)| body["tenants"].as_array().unwrap().len())
}
