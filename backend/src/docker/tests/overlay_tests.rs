use crate::docker::overlay::Overlay;

#[test]
fn a_box_with_a_data_path_tells_swarm_its_address() {
    let overlay = Overlay("fd66::1".parse().ok());
    assert_eq!(overlay.addresses("192.168.1.2")["DataPathAddr"], "fd66::1");
    assert!(overlay.mesh_network()["Options"].is_null());
}

#[test]
fn a_machine_without_one_leaves_it_to_swarm() {
    let sent = Overlay(None).addresses("192.168.1.2");
    assert!(sent.get("DataPathAddr").is_none(), "{sent}");
    assert_eq!(Overlay(None).mesh_network()["Options"]["encrypted"], "true");
}
