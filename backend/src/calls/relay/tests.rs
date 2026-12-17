//! Tests of `relay`.

use super::*;

#[test]
fn frames_round_trip_for_both_families() {
    for peer in ["192.0.2.7:51234", "[2001:db8::7]:40000"] {
        let peer: SocketAddr = peer.parse().unwrap();
        let f = frame(3, peer, b"stun");
        assert_eq!(unframe(&f), Some((3, peer, &b"stun"[..])));
    }
}

#[test]
fn malformed_frames_are_dropped() {
    let peer: SocketAddr = "192.0.2.7:1".parse().unwrap();
    let f = frame(0, peer, b"x");
    // Every truncation before the packet, an unknown family, no packet.
    for n in 0..f.len() {
        assert_eq!(unframe(&f[..n]), None, "cut at {n}");
    }
    let mut bad = f.clone();
    bad[1] = 5;
    assert_eq!(unframe(&bad), None);
    assert_eq!(unframe(&frame(0, peer, &[0; MAX_PACKET + 1])), None);
}

#[test]
fn the_pin_is_hex() {
    let hex = "00ff".repeat(16);
    assert_eq!(parse_sha256(&hex).unwrap()[..2], [0x00, 0xff]);
    assert!(parse_sha256("abc").is_err());
    assert!(parse_sha256(&"zz".repeat(32)).is_err());
}
