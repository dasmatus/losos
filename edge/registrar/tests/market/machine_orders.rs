//! From a listing of machines to replicas running on the seller's box.

use std::time::Duration;

use serde_json::{json, Value};

use super::common::engine_stub::EngineStub;
use super::common::{GOOD_TOKEN, OTHER_TOKEN};
use super::rig::{told, Rig};
use super::{auth, list, order, parse, pay_order, ready_seller, with};

#[tokio::test]
async fn only_a_box_that_hosts_machines_can_list_them() {
    let rig = Rig::start("vm-list-gate", 1 << 30).await;
    let edge = rig.edge();
    ready_seller(edge).await;

    rig.join(false).await;
    let (status, body) = list(edge, "vm", 900, 4).await;
    assert_eq!(status, 409, "{body}");
    assert!(body.contains("sharing its storage"), "{body}");

    rig.join(true).await;
    let (status, body) = list(edge, "vm", 900, 4).await;
    assert_eq!(status, 201, "{body}");
    // A box has sixteen places.
    let (status, body) = list(edge, "vm", 900, 17).await;
    assert_eq!(status, 400, "{body}");

    let (_, body) = edge
        .post("/market/account", auth("seller-box", GOOD_TOKEN))
        .await;
    let seller = parse(&body);
    assert_eq!(seller["can_host_vms"], true);
    assert_eq!(seller["vm_fee_bps"], 5000);
    rig.end().await;
}

/// The two replicas the hosting box was asked for: pinned to it, with the
/// buyer's cloud-init as a secret, and with none of the box's own powers.
fn replicas_made(engine: &EngineStub, stem: &str) {
    let state = engine.state();
    assert_eq!(state.secrets().len(), 1);
    assert_eq!(state.secrets()[0]["Name"], stem);
    // Two nodes say they are the seller's box; the edge named the real one.
    let named = |node: usize| state.nodes()[node]["Spec"]["Labels"]["losos.appliance"].clone();
    assert_eq!((named(0), named(1)), (json!("seller-box"), Value::Null));
    let made = state.services();
    assert_eq!(made.len(), 2);
    for (n, spec) in made.iter().enumerate() {
        assert_eq!(spec["Name"], format!("{stem}-{n}").as_str());
        assert_eq!(told(spec)["port"], 22200 + n);
        let task = &spec["TaskTemplate"];
        assert_eq!(
            task["Placement"]["Constraints"],
            json!(["node.labels.losos.appliance==seller-box"])
        );
        let container = &task["ContainerSpec"];
        assert_eq!(container["CapabilityDrop"], json!(["ALL"]));
        assert_eq!(container["ReadOnly"], true);
        assert_eq!(container["Secrets"][0]["SecretName"], stem);
        assert!(!spec.to_string().contains("nginx"), "cloud-init is secret");
    }
    let source = told(&made[0])["source"]["http"].clone();
    let source = source.as_str().expect("an http source");
    assert!(source.starts_with("https://cloud-images.ubuntu.com/"));
}

#[tokio::test]
async fn a_machine_order_is_split_in_half_and_becomes_replicas_on_the_hosting_box() {
    let rig = Rig::start("vm-order", 1 << 30).await;
    let edge = rig.edge();
    let seller = ready_seller(edge).await;
    rig.join(true).await;
    let (status, body) = list(edge, "vm", 900, 4).await;
    assert_eq!(status, 201, "{body}");
    let listing_id = parse(&body)["listing_id"].as_str().expect("id").to_string();

    // A machine order needs an image and a name.
    assert_eq!(order(edge, &listing_id, 2).await.0, 400);
    let machine = |image: &str| {
        with(
            auth("buyer-box", OTHER_TOKEN),
            json!({
                "listing_id": listing_id,
                "quantity": 2,
                "image": image,
                "name": "web",
                "user_data": "#cloud-config\npackages: [nginx]\n",
            }),
        )
    };
    let (status, _) = edge.post("/market/orders", machine("no-such-os")).await;
    assert_eq!(status, 400);
    let (status, body) = edge.post("/market/orders", machine("ubuntu-24.04")).await;
    assert_eq!(status, 201, "{body}");
    let checkout = parse(&body);
    assert_eq!(checkout["amount"], 1800);
    assert_eq!(
        checkout["fee"], 900,
        "half to the platform, half to the host"
    );
    // The invoice the buyer's wallet pays says the same, in USDC.
    assert_eq!(checkout["stablecoin"]["gross"], "18000000");
    assert_eq!(checkout["stablecoin"]["fee"], "9000000");
    let order_id = checkout["order_id"].as_str().expect("order id");
    pay_order(edge, rig.net(), &checkout, &seller, 1).await;

    let account = rig.made().await;
    let vm = &account["purchases"][0]["vm"];
    assert_eq!(vm["image"], "ubuntu-24.04");
    assert_eq!(vm["name"], "web");
    let stem = format!("vm-{}", &order_id["ord_".len().."ord_".len() + 12]);
    let host = format!("{stem}.{}", Rig::domain());
    assert_eq!(vm["address"], format!("https://{host}").as_str());
    assert_eq!(account["entitlements"]["vm_replicas"], 2);
    replicas_made(rig.engine(), &stem);
    published(&rig, &host).await;
    seen_by_its_buyer(&rig, order_id).await;

    // Created once.
    let writes = rig.engine().writes();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(rig.engine().writes(), writes);
    rig.end().await;
}

/// Traefik is pointed at the edge's end of each replica's tunnel.
async fn published(rig: &Rig, host: &str) {
    let rule = format!("Host(`{host}`)");
    let on = || rig.edge().traefik_yaml().is_some_and(|d| d.contains(&rule));
    assert!(rig.edge().wait_for(on).await);
    let routes = rig.edge().traefik_yaml().expect("the machine's route");
    for port in [24000, 24001] {
        assert!(
            routes.contains(&format!("http://127.0.0.1:{port}")),
            "{routes}"
        );
    }
}

/// The buyer sees each replica; the seller sees none.
async fn seen_by_its_buyer(rig: &Rig, order_id: &str) {
    let ask = |id, token| rig.edge().post("/market/vms/status", auth(id, token));
    let (status, body) = ask("buyer-box", OTHER_TOKEN).await;
    assert_eq!(status, 200, "{body}");
    let view = parse(&body);
    assert_eq!(view[0]["order_id"], order_id);
    assert_eq!(view[0]["replicas"][0]["status"], "Running");
    assert_eq!(view[0]["replicas"][1]["status"], "Running");
    let (status, body) = ask("seller-box", GOOD_TOKEN).await;
    assert_eq!(status, 200);
    assert_eq!(parse(&body), json!([]));
}
