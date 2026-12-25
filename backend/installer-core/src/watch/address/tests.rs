use super::Address;
use alloc::borrow::ToOwned;

#[test]
fn the_asked_port_wins_and_the_medium_defaults_to_80() {
    assert_eq!(Address::port(Some("8080"), true), Some(8080));
    assert_eq!(Address::port(None, true), Some(80));
    assert_eq!(Address::port(None, false), None);
    assert_eq!(Address::port(Some("0"), true), None);
    assert_eq!(Address::port(Some("web"), true), None);
}

#[test]
fn a_missing_or_empty_host_name_falls_back() {
    assert_eq!(Address::host_name(Some("box\n")), "box");
    assert_eq!(Address::host_name(Some(" \n")), "losos-installer");
    assert_eq!(Address::host_name(None), "losos-installer");
}

#[test]
fn urls_start_with_mdns_and_repeat_none() {
    let lan = ["192.168.1.7".to_owned(), "192.168.1.7".to_owned()];
    assert_eq!(
        Address::browser_urls("box", &lan, 80),
        ["http://box.local", "http://192.168.1.7"]
    );
    assert_eq!(
        Address::browser_urls("box", &lan, 8080),
        ["http://box.local:8080", "http://192.168.1.7:8080"]
    );
}

#[test]
fn addresses_are_read_from_ip() {
    let printed = "1: lo    inet 127.0.0.1/8 scope host lo\n\
        2: eth0    inet 192.168.1.7/24 brd 192.168.1.255 scope global eth0\n\
        3: tun0    inet 10.0.0.2 peer 10.0.0.1/32 scope global tun0\n\
        4: eth1    link/ether 00:11:22:33:44:55\n";
    assert_eq!(Address::lan_ipv4(printed), ["192.168.1.7", "10.0.0.2"]);
}
