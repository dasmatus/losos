//! Every key a box and a local edge can send is in the edge's schema. An
//! edge answers a key it does not know with a 400, and the client then
//! quietly goes back to the old routes.

use std::collections::BTreeSet;
use std::time::Duration;

use losos_edge_graph::EdgeGraph;
use losos_registrar::relay::UplinkOpts;
use losos_registrar::secondary::SecondaryOpts;
use losos_registrar::sign_in::SignInOpts;
use losos_registrar::{announce, join};
use serde_json::json;

use crate::boxes::{announce_opts, join_opts};
use crate::common::{Edge, MeshFixture, TempDir, TenantSpec, GOOD_TOKEN};
use crate::passing::Passing;

/// The keys between `head`'s braces, in Rust or in the schema's language.
/// The credentials are left out: GraphQL carries them beside the input.
fn declared(text: &str, head: &str) -> BTreeSet<String> {
    let (_, after) = text.split_once(head).expect(head);
    let (_, body) = after.split_once("{\n").expect(head);
    let (body, _) = body.split_once("\n}").expect(head);
    body.lines()
        .map(str::trim)
        .filter(|line| !line.starts_with(['/', '#', '"']))
        .filter_map(|line| line.split_once(": "))
        .map(|(name, _)| name.rsplit(' ').next().unwrap_or(name).to_string())
        .filter(|name| name != "appliance_id" && name != "token")
        .collect()
}

fn schema(input: &str) -> BTreeSet<String> {
    declared(EdgeGraph::text(), &format!("input {input} "))
}

/// A relay pass as an official edge writes one.
fn pass() -> String {
    format!("v1.1.{}", "ab".repeat(32))
}

fn file(dir: &TempDir, name: &str, text: &str) -> String {
    std::fs::write(dir.join(name), text).unwrap();
    dir.path_str(name)
}

/// A local edge in the cluster `office`, which relays through `hub`.
async fn gateway_of(hub: &str) -> Edge {
    let hub = hub.to_string();
    let boxes = [TenantSpec::new("mattbox", "mattbox.example", GOOD_TOKEN)];
    Edge::start_custom("keys-gateway", &boxes, move |opts, dir| {
        let uplink = json!({
            "registrar_url": hub,
            "tunnel_endpoint": "hub.example:2333",
            "id": "acme",
            "token_file": file(dir, "uplink.token", GOOD_TOKEN),
            "pin_file": file(dir, "hub.pin", &"4b1d".repeat(16)),
        });
        opts.set_uplink(Some(
            UplinkOpts::build()
                .file(file(dir, "uplink.json", &uplink.to_string()))
                .tunnel_config(dir.path_str("uplink-tunnel.json"))
                .interval(Duration::from_millis(50))
                .done(),
        ));
        let cluster = json!({ "name": "office", "member": "gw-a", "secret": "0a".repeat(32) });
        opts.set_enrol_dir(Some(dir.path_str("enrolled")));
        opts.set_secondary(Some(
            SecondaryOpts::build()
                .file(file(dir, "cluster.json", &cluster.to_string()))
                .self_url("http://127.0.0.1:9".to_string())
                .self_tunnel("gw-a.local:2333".to_string())
                .interval(Duration::from_millis(50))
                .done(),
        ));
    })
    .await
}

// The request types are private, so their source is read. This finds a new
// key that the tests below leave unset, which is then never sent.
#[test]
fn the_requests_declare_the_keys_of_the_schema() {
    let announced = include_str!("../../src/announce/requests.rs");
    let joined = include_str!("../../src/join.rs");
    let relayed = include_str!("../../src/relay.rs");
    let served = include_str!("../../src/server.rs");
    let beaten = include_str!("../../src/server/heartbeat.rs");
    let hive = include_str!("../../src/failover/hive.rs");
    let people = include_str!("../../src/sign_in/report.rs");
    for (text, request, input) in [
        (announced, "struct RegisterReq", "RegisterInput"),
        (served, "struct RegisterReq", "RegisterInput"),
        (announced, "struct HeartbeatReq", "HeartbeatInput"),
        (beaten, "struct HeartbeatReq", "HeartbeatInput"),
        (hive, "struct Hive", "HiveInput"),
        (people, "struct Report", "SignInInput"),
        (joined, "struct ClusterJoinReq", "ClusterJoinInput"),
        (served, "struct ClusterJoinReq", "ClusterJoinInput"),
        (relayed, "struct RelayReq", "RelayInput"),
        (relayed, "struct RelayTenant", "RelayTenantInput"),
    ] {
        let keys = declared(text, request);
        assert_ne!(keys.len(), 0, "{request}");
        assert_eq!(keys, schema(input), "{request} and {input}");
    }
}

#[tokio::test]
async fn a_real_edge_takes_every_key_of_a_register_and_a_heartbeat() {
    let boxes = [TenantSpec::new("mattbox", "mattbox.example", GOOD_TOKEN)];
    let edge = Edge::start_custom("keys-announce", &boxes, |opts, _| {
        opts.set_sign_in(Some(SignInOpts::default()));
    })
    .await;
    let front = Passing::before(&edge).await;
    let dir = TempDir::new("keys");
    let hive = json!({ "key": "home-key", "standby": true, "peers": ["standby-key"] });
    let mut opts = announce_opts(&dir, front.base());
    opts.set_relay_pass_file(Some(file(&dir, "pass", &pass())));
    opts.set_managed_file(Some(file(&dir, "managed", "")));
    opts.set_llm_lend_file(Some(file(&dir, "llm", "2048\n")));
    opts.set_tls_ready_file(Some(file(&dir, "tls", "mattbox.example\n")));
    opts.set_hive_file(Some(file(&dir, "hive", &hive.to_string())));
    opts.set_people_file(Some(file(&dir, "people", r#"{"users":{"anna":{}}}"#)));
    opts.set_lan_name(Some("mattbox".to_string()));
    let task = tokio::spawn(announce::run(opts));
    // The accounts go only to an edge whose first answer asked for them.
    let told = || front.input("heartbeat")["sign_in"].is_object();
    assert!(edge.wait_for(told).await);
    task.abort();

    let register = front.input("register");
    assert_eq!(Passing::keys(&register), schema("RegisterInput"));
    let beat = front.input("heartbeat");
    assert_eq!(Passing::keys(&beat), schema("HeartbeatInput"));
    assert_eq!(Passing::keys(&beat["hive"]), schema("HiveInput"));
    assert_eq!(Passing::keys(&beat["sign_in"]), schema("SignInInput"));
    front.only_graphql();
    edge.shutdown().await;
}

#[tokio::test]
async fn a_real_edge_takes_every_key_of_a_join() {
    let boxes = [TenantSpec::new("mattbox", "mattbox.example", GOOD_TOKEN).with_cluster()];
    let mesh = MeshFixture::enabled();
    let edge = Edge::start_with_mesh("keys-join", &boxes, mesh).await;
    let front = Passing::before(&edge).await;
    let dir = TempDir::new("keys");
    let mut opts = join_opts(&dir, front.base());
    opts.set_host_vms(true);
    opts.set_host_storage(true);
    opts.set_node_id(Some("mattboxnode".to_string()));
    join::run(opts).await.unwrap();

    let joined = front.input("clusterJoin");
    assert_eq!(Passing::keys(&joined), schema("ClusterJoinInput"));
    front.only_graphql();
    edge.shutdown().await;
}

#[tokio::test]
async fn a_real_edge_takes_every_key_of_a_relay() {
    let sites = [TenantSpec::new("acme", "acme.example", GOOD_TOKEN).with_relay_zone("example")];
    let hub = Edge::start("keys-hub", &sites).await;
    let front = Passing::before(&hub).await;
    let gateway = gateway_of(front.base()).await;
    let (status, said) = gateway
        .register("mattbox", "mattbox.example", GOOD_TOKEN)
        .await;
    assert_eq!(status, 200, "{said}");
    let beat = json!({
        "appliance_id": "mattbox", "token": GOOD_TOKEN,
        "relay_pass": pass(), "tls": ["mattbox.example"],
    });
    let (status, said) = gateway.post("/heartbeat", beat).await;
    assert!(status < 300, "{status} {said}");

    let whole = || Passing::keys(&front.input("relay")["tenants"][0]) == schema("RelayTenantInput");
    assert!(hub.wait_for(whole).await, "{}", front.input("relay"));
    let relay = front.input("relay");
    assert_eq!(Passing::keys(&relay), schema("RelayInput"));
    front.only_graphql();
    gateway.shutdown().await;
    hub.shutdown().await;
}
