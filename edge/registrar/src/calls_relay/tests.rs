use super::*;

#[test]
fn frames_round_trip_for_both_families() {
    for peer in ["192.0.2.7:51234", "[2001:db8::7]:40000"] {
        let peer: SocketAddr = peer.parse().unwrap();
        assert_eq!(
            unframe(&frame(9, peer, b"dtls")),
            Some((9, peer, &b"dtls"[..]))
        );
    }
}

#[test]
fn malformed_frames_are_dropped() {
    let peer: SocketAddr = "192.0.2.7:1".parse().unwrap();
    let f = frame(0, peer, b"x");
    for n in 0..f.len() {
        assert_eq!(unframe(&f[..n]), None, "cut at {n}");
    }
    assert_eq!(unframe(&frame(0, peer, &[0; MAX_PACKET + 1])), None);
}

#[test]
fn the_peer_list_stays_bounded() {
    let peers = Mutex::new(HashMap::new());
    for port in 0..(u16::try_from(MAX_PEERS).unwrap() + 10) {
        remember(&peers, 0, SocketAddr::new(Ipv4Addr::LOCALHOST.into(), port));
    }
    assert_eq!(peers.lock().unwrap().len(), MAX_PEERS);
}
