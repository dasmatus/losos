use crate::Overlay;

#[test]
fn a_box_with_a_data_path_tells_swarm_its_address() {
    let overlay = Overlay::read("fd66::1\n");
    assert_eq!(overlay.addresses("192.168.1.2")["DataPathAddr"], "fd66::1");
    assert!(overlay.mesh_network()["Options"].is_null());
}

#[test]
fn a_machine_without_one_leaves_it_to_swarm() {
    let sent = Overlay::new(None).addresses("192.168.1.2");
    assert!(sent.get("DataPathAddr").is_none(), "{sent}");
    assert_eq!(
        Overlay::new(None).mesh_network()["Options"]["encrypted"],
        "true"
    );
}

#[test]
fn only_an_address_other_boxes_reach_is_advertised() {
    let advertised = |text: &str| Overlay::advertised(text.parse().unwrap());
    assert_eq!(advertised("192.168.1.2").as_deref(), Some("192.168.1.2"));
    assert_eq!(advertised("127.0.0.1"), None);
    assert_eq!(advertised("0.0.0.0"), None);
}
