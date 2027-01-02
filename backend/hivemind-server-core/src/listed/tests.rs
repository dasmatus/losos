use alloc::string::String;
use alloc::vec;

use losos_hivemind::hybrid::SignPublic;

use super::Listed;
use crate::control::Command;
use crate::hex::Hex;
use crate::public::PublicBytes;

struct Key;

impl Key {
    fn hex() -> String {
        Hex::encode(&PublicBytes::encode(&SignPublic::new(
            vec![1; 133],
            vec![2; 2592],
        )))
    }
}

#[test]
fn a_gateways_list_becomes_boxes_of_its_network() {
    let key = Key::hex();
    let line = alloc::format!("pool\t{}\tkitchen.local\t2334\t{key}", "ab".repeat(16));
    let Ok(Command::Pool { gateway, boxes }) = Command::parse(&line) else {
        panic!("pool");
    };
    assert_eq!(gateway, "ab".repeat(16));
    assert_eq!(boxes[0].name(), "kitchen.local");
    assert_eq!(boxes[0].url(), "ws://kitchen.local:2334");
    let nobody = alloc::format!("pool\t{}", "ab".repeat(16));
    assert!(Command::parse(&nobody).is_ok(), "a list may be empty");
}

#[test]
fn a_list_leads_nowhere_else() {
    let key = Key::hex();
    for name in [
        "example.com",
        "a.b.local",
        "local",
        "a/b.local",
        "Kitchen.local",
        "192.168.1.4",
    ] {
        assert!(Listed::parse(&[name, "2334", &key]).is_err(), "{name}");
    }
    assert!(Listed::parse(&["a.local", "0", &key]).is_err());
    assert!(Listed::parse(&["a.local", "80@x", &key]).is_err());
    assert!(Listed::parse(&["a.local", "2334", "00"]).is_err());
    assert!(Listed::parse(&["a.local", "2334"]).is_err());
    let words = ["a.local", "2334", key.as_str()].repeat(65);
    assert!(Listed::parse(&words).is_err(), "too many");
    assert!(Listed::gateway("../x").is_err() && Listed::gateway("").is_err());
}
