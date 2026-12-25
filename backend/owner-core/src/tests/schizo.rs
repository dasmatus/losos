use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec;
use alloc::vec::Vec;

use crate::schizo::{Document, Policy, Reported};

/// A stand-in for lososd's argon2id hash.
fn hash(code: &str) -> String {
    format!("hash of {code}")
}

fn armed(now: u64) -> Document {
    let mut doc = Document::default();
    doc.set(true, true, Some(hash("482916")), now);
    doc
}

fn check_in(doc: &mut Document, id: &str, now: u64) -> Policy {
    doc.policy(id, id, None, None, now)
}

fn report(doc: &mut Document, id: &str, code: &str, now: u64) -> Reported {
    let nonce = || Ok::<_, ()>("0a1b".to_string());
    doc.report(id, |kept| kept == hash(code), nonce, now)
        .unwrap()
}

#[test]
fn only_the_first_right_code_asks_for_a_nonce() {
    let mut doc = armed(5);
    let none = || Err::<String, _>("no random bytes");
    let mut typed = |code: &str| doc.report("a", |kept| kept == hash(code), none, 6);
    assert_eq!(typed("000000"), Ok(Reported::Wrong));
    assert_eq!(typed("482916"), Err("no random bytes"));
    assert_eq!(report(&mut doc, "a", "482916", 6), Reported::Wipe);
    let again = doc.report("b", |kept| kept == hash("482916"), none, 7);
    assert_eq!(again, Ok(Reported::Already));
}

#[test]
fn off_by_default_and_nothing_to_hand_out() {
    let mut doc = Document::default();
    assert!(!doc.is_on());
    let told = check_in(&mut doc, "a", 2);
    assert!(!told.on() && !told.full());
    assert_eq!((told.duress(), told.wipe()), (&None, &None));
}

#[test]
fn every_computer_hears_of_it_and_off_takes_the_code_back() {
    let mut doc = armed(5);
    for id in ["a", "b"] {
        let told = check_in(&mut doc, id, 6);
        assert!(told.on() && told.full());
        assert_eq!(*told.duress(), Some(hash("482916")));
    }
    doc.set(true, false, None, 7);
    let told = check_in(&mut doc, "a", 8);
    assert!(told.on() && !told.full() && told.duress().is_none());
    doc.set(false, true, None, 9);
    let told = check_in(&mut doc, "a", 10);
    assert!(
        !told.on() && !told.full() && told.duress().is_none(),
        "off is off, code or not"
    );
}

#[test]
fn a_wrong_code_does_nothing() {
    let mut doc = armed(5);
    check_in(&mut doc, "a", 5);
    assert_eq!(report(&mut doc, "a", "000000", 6), Reported::Wrong);
    assert_eq!(*check_in(&mut doc, "a", 7).wipe(), None);
}

#[test]
fn without_the_full_form_the_code_starts_nothing() {
    let mut doc = armed(5);
    doc.set(true, false, None, 6);
    assert_eq!(report(&mut doc, "a", "482916", 7), Reported::Wrong);
}

#[test]
fn the_order_waits_for_every_other_computer_until_it_confirms() {
    let mut doc = armed(5);
    for id in ["a", "b", "c"] {
        check_in(&mut doc, id, 5);
    }
    assert_eq!(report(&mut doc, "a", "482916", 6), Reported::Wipe);
    assert_eq!(report(&mut doc, "b", "482916", 6), Reported::Already);
    // a typed it and b reported it too: both are wiping already.
    assert_eq!(*check_in(&mut doc, "a", 7).wipe(), None);
    assert_eq!(*check_in(&mut doc, "b", 7).wipe(), None);
    // c was off. Days later it checks in and hears of it.
    let order = check_in(&mut doc, "c", 900_000)
        .into_wipe()
        .expect("the order waited");
    assert_eq!(order, "wipe_0a1b");
    assert_eq!(doc.waiting(), vec!["c".to_string()]);
    assert!(!doc.ack("c", "wipe_other", 900_001), "only this order");
    assert!(!doc.ack("nobody", &order, 900_001), "only a known computer");
    assert!(doc.ack("c", &order, 900_001));
    assert_eq!(*check_in(&mut doc, "c", 900_002).wipe(), None);
    assert_eq!(doc.waiting(), Vec::<String>::new());
    // d joined later and never confirmed: it hears of it too.
    assert!(check_in(&mut doc, "d", 900_003).wipe().is_some());
}

#[test]
fn onion_addresses_go_round_while_it_is_on() {
    let mut doc = Document::default();
    let onion_a = format!("{}.onion", "a".repeat(56));
    let onion_box = format!("{}.onion", "b".repeat(56));
    let told = doc.policy("a", "a", Some(&onion_a), Some(&onion_box), 2);
    assert_eq!(*told.peers(), []);
    doc.set(true, false, None, 3);
    let told = doc.policy("b", "b", Some("not an onion"), Some(&onion_box), 4);
    let peers: Vec<_> = told
        .peers()
        .iter()
        .map(|peer| (peer.id().as_str(), peer.onion().as_str()))
        .collect();
    assert_eq!(
        peers,
        [("box", onion_box.as_str()), ("a", onion_a.as_str())]
    );
    let told = check_in(&mut doc, "a", 5);
    assert!(
        told.peers().is_empty(),
        "b gave no address, and the box none this time"
    );
}

#[test]
fn the_file_keeps_its_shape() {
    let mut doc = armed(5);
    check_in(&mut doc, "a", 6);
    let text = r#"{"on":true,"full":true,"since":5,"duress":"hash of 482916","devices":{"a":{"name":"a","seen":6,"wiped":null,"onion":null}},"wipe":null}"#;
    assert_eq!(serde_json::to_string(&doc).unwrap(), text);
    assert_eq!(serde_json::from_str::<Document>(text).unwrap(), doc);
    assert_eq!(
        serde_json::from_str::<Document>("{}").unwrap(),
        Document::default()
    );
}
