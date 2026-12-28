use super::*;
use serde_json::json;

#[test]
fn containers_publish_what_docker_ps_shows() {
    let listed = json!([
        { "Ports": [
            { "IP": "0.0.0.0", "PrivatePort": 80, "PublicPort": 8080, "Type": "tcp" },
            { "IP": "::", "PrivatePort": 80, "PublicPort": 8080, "Type": "tcp" },
            { "IP": "127.0.0.1", "PrivatePort": 5432, "PublicPort": 5432, "Type": "tcp" },
            { "PrivatePort": 443, "Type": "tcp" },
        ] },
        { "Ports": [{ "IP": "192.168.1.4", "PrivatePort": 53, "PublicPort": 5300, "Type": "udp" }] },
        { "Ports": null },
    ]);
    assert_eq!(
        Published::by_containers(&listed).to_string(),
        "tcp/8080 udp/5300"
    );
}

#[test]
fn services_publish_with_the_protocol_that_listens() {
    let network = json!({ "Services": {
        "": { "Ports": [], "Tasks": [] },
        "web": { "Ports": ["Target: 80, Publish: 8080"] },
        "names": { "Ports": ["Target: 53, Publish: 5300"] },
        "gone": { "Ports": ["Target: 80, Publish: 9090"] },
    } });
    let sockets = Sockets::of(&[("tcp/8080", 0), ("udp/5300", 0), ("tcp/22", 0)]);
    let ports: Ports = Published::by_services(&network, &sockets)
        .into_iter()
        .collect();
    assert_eq!(ports.to_string(), "tcp/8080 udp/5300");
}

#[test]
fn finds_the_ingress_network_by_its_flag() {
    let listed = json!([
        { "Id": "a1", "Name": "losos-mesh", "Ingress": false },
        { "Id": "b2", "Name": "front", "Ingress": true },
    ]);
    assert_eq!(Published::ingress(&listed), ["b2"]);
    assert_eq!(Published::ingress(&json!([])), [""; 0]);
}
