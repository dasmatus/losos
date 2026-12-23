use super::Network;
use serde_json::json;

#[test]
fn reads_the_services_and_the_boxes() {
    let seen = json!({
        "Id": "zec2olnr8abcdef", "Name": "plain", "Ingress": false,
        "Peers": [{"Name": "x", "IP": "192.168.1.1"}, {"Name": "y", "IP": "fe80::1"}],
        "Services": {
            "web": {"VIP": "10.0.1.2", "LocalLBIndex": 257, "Ports": [], "Tasks": [
                {"Name": "web.2", "EndpointIP": "10.0.1.4"},
                {"Name": "web.1", "EndpointIP": "10.0.1.3/24"}
            ]},
            "by-name-only": {"VIP": "", "LocalLBIndex": 258, "Tasks": []}
        }
    });
    let network = Network::parse(&seen).unwrap();
    assert_eq!(network.sandbox(), "lb_zec2olnr8");
    assert_eq!(network.boxes.len(), 2);
    assert_eq!(
        network.services.len(),
        1,
        "a service without a VIP is DNS only"
    );
    let web = &network.services[0];
    assert_eq!((web.mark, web.vip.to_string()), (257, "10.0.1.2".into()));
    let tasks: Vec<String> = web.tasks.iter().map(ToString::to_string).collect();
    assert_eq!(tasks, ["10.0.1.3", "10.0.1.4"]);
}

#[test]
fn the_ingress_network_is_balanced_in_its_own_sandbox() {
    let seen = json!({"Id": "abcdefghijkl", "Name": "ingress", "Ingress": true});
    assert_eq!(Network::parse(&seen).unwrap().sandbox(), "ingress_sbox");
}

#[test]
fn an_id_that_is_a_path_is_refused() {
    let seen = json!({"Id": "../../../etc/passwd", "Name": "x"});
    assert_eq!(Network::parse(&seen), None);
}
