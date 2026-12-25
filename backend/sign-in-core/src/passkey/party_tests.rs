//! The name a passkey belongs to, and the pages that may ask.

use super::party::Party;

#[test]
fn the_party_is_the_name_without_its_port() {
    let party = Party::of("Box.Local:8443").expect("a name");
    assert_eq!(*party.id(), "box.local");
    assert!(party.allows("https://box.local:8443"));
    assert!(!party.allows("http://box.local:8443"));
    assert!(Party::of("192.168.1.4").is_none());
    assert!(Party::of("[::1]:443").is_none());
    let onion = Party::of("abc.onion").expect("onion");
    assert!(onion.allows("http://abc.onion"));
}
