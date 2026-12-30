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
