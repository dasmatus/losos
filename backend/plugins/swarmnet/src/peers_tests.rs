use super::{Peer, Peers};
use crate::key::Key;
use alloc::{string::ToString, vec, vec::Vec};
use base64::prelude::{Engine as _, BASE64_STANDARD};

fn key(seed: u8) -> Key {
    Key::parse(&BASE64_STANDARD.encode([seed; 32])).unwrap()
}

fn peer(seed: u8, endpoint: &str) -> Peer {
    Peer {
        key: key(seed),
        endpoint: endpoint.parse().unwrap(),
    }
}

#[test]
fn an_address_is_the_keys_hash_as_the_module_makes_it() {
    // head -c32 /dev/zero | sha256sum | cut -c1-30
    let zero = Key::parse("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=").unwrap();
    assert_eq!(
        zero.address().to_string(),
        "fd66:687a:adf8:62bd:776c:8fc1:8b8e:9f8e"
    );
    assert_eq!(Key::parse("c2hvcnQ="), None);
}

#[test]
fn the_file_reads_back() {
    let peers = Peers(vec![peer(1, "192.168.1.2:4790"), peer(2, "[fe80::2]:4790")]);
    assert_eq!(Peers::parse(&peers.render()), peers);
    assert_eq!(Peers::parse("nonsense\nAAAA fd00::1\n"), Peers::default());
}

#[test]
fn only_a_key_swarm_knows_the_address_of_is_admitted() {
    let wanted = [key(1).address()];
    let endpoint = "192.168.1.2:4790".parse().unwrap();
    let mut peers = Peers::default();
    assert!(!peers.admit(key(9), endpoint, &wanted), "a stranger's key");
    assert!(peers.admit(key(1), endpoint, &wanted));
    assert!(!peers.admit(key(1), endpoint, &wanted), "twice");
    assert_eq!(peers.missing(&wanted), Vec::<core::net::Ipv6Addr>::new());
}

#[test]
fn a_box_that_left_or_moved_is_let_go() {
    let peers = Peers(vec![
        peer(1, "192.168.1.2:4790"),
        peer(2, "192.168.1.3:4790"),
        peer(3, "192.168.1.4:4790"),
    ]);
    let wanted = [key(1).address(), key(3).address()];
    let boxes = [
        "192.168.1.2".parse().unwrap(),
        "192.168.1.9".parse().unwrap(),
    ];
    let kept = peers.kept(&wanted, &boxes);
    assert_eq!(kept.0, [peer(1, "192.168.1.2:4790")]);
    assert_eq!(kept.missing(&wanted), [key(3).address()]);
}
