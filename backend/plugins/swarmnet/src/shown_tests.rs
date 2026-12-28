use super::Shown;
use crate::key::Key;
use crate::peers::Peers;
use base64::prelude::{Engine as _, BASE64_STANDARD};

fn key(seed: u8) -> Key {
    Key::parse(&BASE64_STANDARD.encode([seed; 32])).unwrap()
}

#[test]
fn a_box_that_asks_itself_does_not_lose_its_turn() {
    let endpoint = "192.168.1.3:4790".parse().unwrap();
    let own = Some(key(3).address());
    let wanted = [key(1).address()];
    let mut peers = Peers::default();
    let shown = Shown::take(Some(key(3)), endpoint, own, &wanted, &mut peers);
    assert_eq!(shown, Shown::Own);
    assert_eq!(peers, Peers::default());
}

#[test]
fn only_a_waited_for_box_becomes_a_peer() {
    let endpoint = "192.168.1.1:4790".parse().unwrap();
    let own = Some(key(3).address());
    let wanted = [key(1).address()];
    let mut peers = Peers::default();
    let mut take = |key| Shown::take(key, endpoint, own, &wanted, &mut peers);
    assert_eq!(take(None), Shown::Nothing);
    assert_eq!(take(Some(key(9))), Shown::Nothing);
    assert_eq!(take(Some(key(1))), Shown::Peer);
    assert_eq!(peers.list().len(), 1);
}
