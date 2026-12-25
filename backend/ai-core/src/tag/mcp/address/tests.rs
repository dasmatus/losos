use super::*;

#[test]
fn loopback_is_told_by_name_and_by_address() {
    for here in [
        "127.0.0.1",
        "[::1]",
        "::1",
        "localhost",
        "foo.localhost",
        "::ffff:127.0.0.1",
    ] {
        assert!(HostName(here).is_loopback(), "{here}");
    }
    for elsewhere in ["mcp.example.org", "192.168.1.4", "notlocalhost"] {
        assert!(!HostName(elsewhere).is_loopback(), "{elsewhere}");
    }
}

#[test]
fn one_public_address_refuses_the_host() {
    let ips = |list: &[&str]| Resolved(list.iter().map(|ip| ip.parse().unwrap()).collect());
    let host = HostName("mcp.lan");
    let pinned = ips(&["10.0.0.5", "fd12::1"]).pinned(host);
    assert_eq!(pinned, Ok("10.0.0.5".parse().unwrap()));
    let mixed = ips(&["10.0.0.5", "8.8.8.8"]).pinned(host).unwrap_err();
    assert!(mixed.contains("(8.8.8.8)"), "{mixed}");
    assert!(ips(&[]).pinned(host).is_err());
    let own = ips(&[]).pinned(HostName("app.localhost"));
    assert_eq!(own, Ok(IpAddr::V4(Ipv4Addr::LOCALHOST)));
}

#[test]
fn only_the_boxs_own_networks_are_local() {
    let local = |ip: &str| Resolved::is_local(ip.parse().unwrap());
    for ip in [
        "127.1.2.3",
        "172.31.0.1",
        "169.254.1.1",
        "fe80::1",
        "fc00::1",
        "::ffff:10.0.0.1",
    ] {
        assert!(local(ip), "{ip}");
    }
    for ip in [
        "0.0.0.0",
        "::",
        "100.64.0.1",
        "224.0.0.1",
        "192.0.2.1",
        "::ffff:8.8.8.8",
        "fec0::1",
    ] {
        assert!(!local(ip), "{ip}");
    }
}
