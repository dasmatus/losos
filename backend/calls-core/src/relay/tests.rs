//! Frames, the pin and the edge's answer.

use std::vec;

use super::*;

impl Relay {
    fn peer(text: &str) -> SocketAddr {
        text.parse().unwrap()
    }

    fn answer(json: &str) -> Result<Vec<SocketAddr>, String> {
        serde_json::from_str::<Answer>(json).unwrap().addresses()
    }
}

#[test]
fn frames_round_trip_for_both_families() {
    for peer in ["192.0.2.7:51234", "[2001:db8::7]:40000"] {
        let sent = Frame {
            index: 3,
            peer: Relay::peer(peer),
            packet: b"stun",
        };
        assert_eq!(Frame::decode(&sent.encode()), Some(sent));
    }
}

#[test]
fn malformed_frames_are_dropped() {
    let peer = Relay::peer("192.0.2.7:1");
    let encode = |packet: &[u8]| {
        Frame {
            index: 0,
            peer,
            packet,
        }
        .encode()
    };
    let good = encode(b"x");
    // Every truncation before the packet, an unknown family, no packet.
    for n in 0..good.len() {
        assert_eq!(Frame::decode(&good[..n]), None, "cut at {n}");
    }
    let mut bad = good.clone();
    bad[1] = 5;
    assert_eq!(Frame::decode(&bad), None);
    let long = vec![0; Relay::max_packet() + 1];
    assert_eq!(Frame::decode(&encode(&long)), None);
}

#[test]
fn the_pin_is_hex() {
    let hex = "00ff".repeat(16);
    assert_eq!(Relay::parse_sha256(&hex).unwrap()[..2], [0x00, 0xff]);
    assert!(Relay::parse_sha256("abc").is_err());
    assert!(Relay::parse_sha256(&"zz".repeat(32)).is_err());
}

#[test]
fn the_hello_and_its_answer_keep_their_shape() {
    let hello = Hello {
        id: "mattbox",
        token: "t",
    };
    let sent = serde_json::to_string(&hello).unwrap();
    assert_eq!(sent, r#"{"id":"mattbox","token":"t"}"#);
    let taken = Relay::answer(r#"{"addresses":["192.0.2.7:1","[2001:db8::7]:2"]}"#);
    let offered = vec![Relay::peer("192.0.2.7:1"), Relay::peer("[2001:db8::7]:2")];
    assert_eq!(taken, Ok(offered));
    let none = Relay::answer(r#"{"addresses":[]}"#).unwrap_err();
    assert_eq!(none, "the edge offered no address");
    let refused = Relay::answer(r#"{"error":"who?"}"#).unwrap_err();
    assert_eq!(refused, "the edge refused this box: who?");
    let many = Answer::Welcome {
        addresses: vec![Relay::peer("192.0.2.7:1"); 257],
    };
    let many = many.addresses().unwrap_err();
    assert_eq!(many, "the edge offered too many addresses");
}
