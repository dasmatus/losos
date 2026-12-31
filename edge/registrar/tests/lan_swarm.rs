//! `/cluster/lan`: the boxes of a gateway's own network get its Swarm, and
//! only where the gateway opens it.

pub mod common;

use common::{Edge, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use serde_json::{json, Value};

/// A gateway that enrols its network's boxes, with its Swarm open or not.
async fn gateway(tag: &str, open: bool) -> Edge {
    Edge::start_custom(
        tag,
        &[TenantSpec::new("office", "office.losos.cfd", OTHER_TOKEN)],
        move |opts, dir| {
            opts.set_enrol_dir(Some(dir.path_str("enrolled")));
            if open {
                opts.set_lan_swarm_file(Some(dir.path_str("lan-swarm.json")));
            }
        },
    )
    .await
}

async fn ask(edge: &Edge, id: &str, token: &str) -> (u16, String) {
    let hostname = format!("{id}.losos.cfd");
    let body = json!({ "appliance_id": id, "hostname": hostname, "token": token });
    edge.post("/cluster/lan", body).await
}

#[tokio::test]
async fn a_box_of_the_network_gets_the_swarm() {
    let edge = gateway("lan-open", true).await;
    let (status, _) = ask(&edge, "kitchen", GOOD_TOKEN).await;
    assert_eq!(status, 503, "the Swarm is still starting");

    let swarm = json!({ "server_addr": "192.168.1.9:2377", "token": "SWMTKN-1-w" });
    std::fs::write(edge.dir().join("lan-swarm.json"), swarm.to_string()).expect("swarm");
    let (status, body) = ask(&edge, "kitchen", GOOD_TOKEN).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(serde_json::from_str::<Value>(&body).expect("JSON"), swarm);

    // The name is the first box's from now on.
    let (status, body) = ask(&edge, "kitchen", OTHER_TOKEN).await;
    assert_eq!(status, 401, "{body}");
    // A box the operator listed for the proxy alone stays out of the mesh.
    let (status, body) = ask(&edge, "office", OTHER_TOKEN).await;
    assert_eq!(status, 403, "{body}");
    assert!(!body.contains("SWMTKN"), "{body}");
    edge.shutdown().await;
}

#[tokio::test]
async fn an_edge_that_keeps_its_swarm_closed_enrols_nobody_for_it() {
    let edge = gateway("lan-closed", false).await;
    let (status, _) = ask(&edge, "kitchen", GOOD_TOKEN).await;
    assert_eq!(status, 403);
    assert!(!edge.dir().join("enrolled/tenants.json").exists());
    edge.shutdown().await;
}

/// A box says it shares its storage, or with no name that it stops.
async fn pool(edge: &Edge, id: &str, token: &str, name: Option<&str>) -> (u16, Value) {
    let member = name.map(|name| json!({ "name": name, "port": 4791, "key": id_key(id) }));
    let body = json!({
        "appliance_id": id,
        "hostname": format!("{id}.losos.cfd"),
        "token": token,
        "member": member,
    });
    let (status, body) = edge.post("/cluster/pool", body).await;
    (status, serde_json::from_str(&body).unwrap_or(Value::Null))
}

fn id_key(id: &str) -> String {
    let hex = |hex: String, byte| format!("{hex}{byte:02x}");
    id.bytes().fold(String::new(), hex).repeat(400)
}

#[tokio::test]
async fn boxes_of_one_network_hear_of_each_other() {
    let edge = gateway("pool-open", true).await;
    let (status, first) = pool(&edge, "kitchen", GOOD_TOKEN, Some("kitchen.local")).await;
    assert_eq!(
        (status, first["boxes"].as_array().map(Vec::len)),
        (200, Some(1))
    );
    let (status, both) = pool(&edge, "attic", OTHER_TOKEN, Some("attic.local")).await;
    assert_eq!(status, 200, "{both}");
    assert_eq!(both["id"], first["id"]);
    let names = [&both["boxes"][0]["name"], &both["boxes"][1]["name"]];
    assert_eq!(names, ["attic.local", "kitchen.local"]);
    assert_eq!(both["boxes"][1]["key"], id_key("kitchen"));

    // Another box's name, a wrong token, an address, and a box the operator
    // listed for the proxy alone.
    let (status, _) = pool(&edge, "sly", OTHER_TOKEN, Some("attic.local")).await;
    assert_eq!(status, 409);
    let (status, _) = pool(&edge, "attic", GOOD_TOKEN, Some("attic.local")).await;
    assert_eq!(status, 401);
    let (status, _) = pool(&edge, "sly", OTHER_TOKEN, Some("far.example")).await;
    assert_eq!(status, 422);
    let (status, _) = pool(&edge, "office", OTHER_TOKEN, Some("office.local")).await;
    assert_eq!(status, 403);

    let (status, left) = pool(&edge, "attic", OTHER_TOKEN, None).await;
    assert_eq!((status, &left["boxes"]), (200, &json!([])));
    let (_, alone) = pool(&edge, "kitchen", GOOD_TOKEN, Some("kitchen.local")).await;
    assert_eq!(alone["boxes"].as_array().map(Vec::len), Some(1));
    edge.shutdown().await;
}

#[tokio::test]
async fn a_box_the_gateway_forgot_is_off_the_list() {
    let edge = gateway("pool-forgot", true).await;
    pool(&edge, "kitchen", GOOD_TOKEN, Some("kitchen.local")).await;
    pool(&edge, "attic", OTHER_TOKEN, Some("attic.local")).await;
    let enrolled = edge.dir().join("enrolled/tenants.json");
    let text = std::fs::read(&enrolled).expect("tenants");
    let mut tenants: Value = serde_json::from_slice(&text).expect("JSON");
    tenants.as_object_mut().expect("rows").remove("attic");
    std::fs::write(&enrolled, tenants.to_string()).expect("written");
    let (_, left) = pool(&edge, "kitchen", GOOD_TOKEN, Some("kitchen.local")).await;
    assert_eq!(left["boxes"].as_array().map(Vec::len), Some(1), "{left}");
    edge.shutdown().await;
}

#[tokio::test]
async fn an_edge_that_keeps_its_swarm_closed_has_no_pool() {
    let edge = gateway("pool-closed", false).await;
    let (status, _) = pool(&edge, "kitchen", GOOD_TOKEN, Some("kitchen.local")).await;
    assert_eq!(status, 403);
    assert!(!edge.dir().join("enrolled/tenants.json").exists());
    edge.shutdown().await;
}
