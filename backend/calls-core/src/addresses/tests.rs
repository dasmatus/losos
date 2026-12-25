use super::*;

impl Addresses {
    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }
}

#[test]
fn one_address_is_bound_and_offered() {
    let (lan, seen) = (Addresses::ip("192.168.1.5"), Addresses::ip("203.0.113.9"));
    let read = Addresses::bind_and_offered;
    assert_eq!(read("192.168.1.5"), Ok((lan, lan)));
    assert_eq!(read("192.168.1.5=203.0.113.9"), Ok((lan, seen)));
    let six = Addresses::ip("2001:db8::7");
    assert_eq!(read("2001:db8::7=203.0.113.9"), Ok((six, seen)));
}

#[test]
fn a_wrong_address_is_named() {
    let read = |text| Addresses::bind_and_offered(text).unwrap_err();
    assert_eq!(read("box"), "box: invalid IP address syntax");
    assert_eq!(read("192.168.1.5="), ": invalid IP address syntax");
    assert_eq!(read("192.168.1.5=1=2"), "1=2: invalid IP address syntax");
    assert!(Addresses::bind_and_offered("192.168.1.5:7882").is_err());
}

#[test]
fn a_persons_token_goes_to_loopback_only() {
    let read = Addresses::loopback;
    assert_eq!(read("127.0.0.1:8008"), Ok("127.0.0.1:8008".into()));
    assert_eq!(read("[::1]:8008"), Ok("[::1]:8008".into()));
    for text in ["192.168.1.5:8008", "127.0.0.1", "localhost:8008"] {
        let error = format!("{text}: not a loopback address and port");
        assert_eq!(read(text), Err(error));
    }
}

#[test]
fn the_clusters_interfaces_are_not_offered() {
    for name in ["lo", "docker0", "veth1a2b", "cni0", "vxlan.calico"] {
        assert!(!Addresses::reachable(name), "{name}");
    }
    for name in ["enp3s0", "eth0", "wlan0", "wg0"] {
        assert!(Addresses::reachable(name), "{name}");
    }
}
