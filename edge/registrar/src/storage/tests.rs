use base64::Engine as _;
use serde_json::{json, Value};

use super::{Berth, Bought, Stage, StorageOrder, StoreServer};
use crate::machines::Place;

fn berth(slot: u16, edge_port: u16) -> Berth {
    Berth::new(Place::new(slot, edge_port))
}

fn spec() -> Value {
    let order = Bought::build()
        .order_id("ord_0123456789abcdef01234567".to_string())
        .host("seller-box".to_string())
        .gib(1)
        .done();
    let server = StoreServer::build()
        .order(&order)
        .berth(berth(3, 25007))
        .secret("SECRET")
        .done();
    server.spec()
}

#[test]
fn the_server_runs_as_nobody_beside_its_volume() {
    let spec = spec();
    let task = &spec["TaskTemplate"];
    assert_eq!(
        task["Placement"]["Constraints"],
        json!(["node.labels.losos.appliance==seller-box"])
    );
    let container = &task["ContainerSpec"];
    assert_eq!(container["User"], "65534:65534");
    assert_eq!(container["ReadOnly"], true);
    assert_eq!(container["CapabilityDrop"], json!(["ALL"]));
    let args = container["Args"].as_array().expect("arguments");
    assert!(args.contains(&json!("0.0.0.0:22303")), "{args:?}");
    assert!(args.contains(&json!("/run/secrets/htpasswd")), "{args:?}");
    assert!(!args.contains(&json!("--no-auth")), "{args:?}");
}

#[test]
fn the_volume_is_as_large_as_what_was_bought() {
    let spec = spec();
    let mounts = &spec["TaskTemplate"]["ContainerSpec"]["Mounts"];
    assert_eq!(mounts[0]["Source"], "ord-0123456789abcdef01234567");
    let driver = &mounts[0]["VolumeOptions"]["DriverConfig"];
    assert_eq!(
        driver,
        &json!({ "Name": "losos", "Options": { "size": "1G", "copies": "1" } })
    );
}

/// That rest-server takes the line is shown by `nix/tests/mesh-backup`.
#[test]
fn the_password_is_in_rest_servers_sha_form() {
    let password = crate::identity::random_hex(32).expect("a password");
    let line = StoreServer::htpasswd(&password);
    let hash = line.strip_prefix("edge:{SHA}");
    let hash = hash.and_then(|rest| rest.strip_suffix('\n'));
    let engine = base64::engine::general_purpose::STANDARD;
    let digest = engine.decode(hash.expect("one account")).expect("base64");
    let form = &ring::digest::SHA1_FOR_LEGACY_USE_ONLY;
    let expected = ring::digest::digest(form, password.as_bytes());
    assert_eq!(digest, expected.as_ref());
}

#[test]
fn a_berth_is_free_on_the_box_and_on_the_edge() {
    let taken = |list: &[(&str, Berth)]| -> Vec<(String, Berth)> {
        let list = list
            .iter()
            .map(|(name, berth)| ((*name).to_string(), *berth));
        list.collect()
    };
    let one = taken(&[("other", berth(0, 25000))]);
    // Another box's slot is its own; its port on the edge is not.
    let free = Berth::free(one, "seller", (25000, 25001)).expect("free");
    assert_eq!(free, berth(0, 25001));
    assert_eq!(free.box_port(), 22300);
    assert_eq!(free.tunnel_service("seller"), "seller:store-0");

    let both = taken(&[("other", berth(0, 25000)), ("seller", berth(0, 25001))]);
    assert_eq!(Berth::free(both, "seller", (25000, 25001)), None);

    let full: Vec<(String, Berth)> = (0..16)
        .map(|slot| ("seller".to_string(), berth(slot, 25000 + slot)))
        .collect();
    assert_eq!(full.len(), Berth::per_box());
    assert_eq!(Berth::free(full, "seller", (25000, 25999)), None);
}

#[test]
fn a_stopped_server_gives_up_its_berth_and_keeps_its_room() {
    let at = |stage| {
        StorageOrder::build()
            .berth(berth(0, 25000))
            .stage(stage)
            .answered(true)
            .done()
    };
    let held = [Stage::Placed, Stage::Made, Stage::Stopped, Stage::Removed]
        .map(|stage| (at(stage).occupies(), at(stage).holds_room()));
    assert_eq!(
        held,
        [(true, true), (true, true), (false, true), (false, false)]
    );
}
