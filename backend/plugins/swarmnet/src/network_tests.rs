use super::Network;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::json;

#[test]
fn reads_the_boxes() {
    let seen = json!({
        "Name": "plain",
        "Peers": [{"Name": "x", "IP": "192.168.1.1"}, {"Name": "y", "IP": "fe80::1"}, {"IP": ""}]
    });
    let network = Network::parse(&seen);
    let boxes: Vec<String> = network.boxes.iter().map(ToString::to_string).collect();
    assert_eq!(
        (network.name.as_str(), boxes.join(" ")),
        ("plain", "192.168.1.1 fe80::1".into())
    );
}

#[test]
fn a_network_on_this_box_alone_has_no_boxes() {
    let network = Network::parse(&json!({"Name": "ingress", "Peers": null}));
    assert_eq!(network.boxes, Vec::<core::net::IpAddr>::new());
}
