//! What a manager keeps true of each node ([`NodeWish`]).

use crate::{NodeWish, Offer};
use alloc::borrow::ToOwned as _;
use alloc::vec;
use alloc::vec::Vec;
use serde_json::json;

fn offer(node: &str, drain: bool) -> Offer {
    Offer::default()
        .with_node(Some(node.into()))
        .with_labels(
            [
                ("losos.box".to_owned(), "another's".to_owned()),
                ("losos.window".to_owned(), "open".to_owned()),
                ("other".to_owned(), "dropped".to_owned()),
            ]
            .into_iter()
            .collect(),
        )
        .with_drain(drain)
}

#[test]
fn every_offer_naming_a_node_is_a_wish_under_the_name_that_signed_it() {
    let heard = vec![
        ("b".to_owned(), offer("nodeb", true)),
        ("c".to_owned(), Offer::default()),
    ];
    let wishes = NodeWish::from_offers("node-a", &offer("nodea", false), &heard);
    assert_eq!(wishes.len(), 2);
    assert_eq!(wishes[0].availability(), "active");
    assert_eq!(wishes[1].availability(), "drain");
    let labels: Vec<_> = wishes[1].labels().iter().collect();
    assert_eq!(labels, [(&"losos.box".to_owned(), &"b".to_owned())]);
}

#[test]
fn a_box_only_has_a_say_over_its_own_node() {
    let heard = vec![("thief".to_owned(), offer("nodea", true))];
    let wishes = NodeWish::from_offers("a", &offer("nodea", false), &heard);
    let node = json!({"Description": {"Engine": {"Labels": {"losos.box": "a"}}}});
    assert!(wishes[0].is_for(&node));
    assert!(!wishes[1].is_for(&node));
    assert!(!wishes[0].is_for(&json!({"Description": {}})));
}

#[test]
fn an_offer_cannot_splice_a_request_with_its_node_id() {
    let own = offer("nodea", false);
    for id in ["", "b/update", "b HTTP/1.1\r\nHost: x", "../containers"] {
        let heard = vec![("b".to_owned(), offer(id, true))];
        assert_eq!(NodeWish::from_offers("a", &own, &heard).len(), 1, "{id:?}");
    }
}

#[test]
fn a_node_already_as_wished_is_left_alone() {
    let wish = &NodeWish::from_offers("node-a", &offer("nodea", false), &[])[0];
    let spec = json!({"Role": "manager", "Availability": "active",
        "Labels": {"losos.box": "node-a"}});
    assert_eq!(wish.apply(&spec), None);
}

#[test]
fn a_wish_drains_and_relabels_but_keeps_labels_it_does_not_set() {
    let wish = &NodeWish::from_offers("node-a", &offer("nodea", true), &[])[0];
    let spec = json!({"Role": "worker", "Availability": "active",
        "Labels": {"losos.box": "old", "losos.window": "open", "owner": "kept"}});
    let wanted = wish.apply(&spec).expect("a change");
    assert_eq!(wanted["Availability"], "drain");
    assert_eq!(wanted["Role"], "worker");
    assert_eq!(
        wanted["Labels"],
        json!({"losos.box": "node-a", "losos.drained": "1", "losos.window": "open", "owner": "kept"})
    );
}

#[test]
fn a_node_with_no_labels_gets_them() {
    let wish = &NodeWish::from_offers("node-a", &offer("nodea", false), &[])[0];
    let wanted = wish
        .apply(&json!({"Availability": "active"}))
        .expect("a change");
    assert_eq!(wanted["Labels"], json!({"losos.box": "node-a"}));
}

#[test]
fn a_pause_and_a_hand_made_drain_stay_but_our_drain_is_undone() {
    let wish = &NodeWish::from_offers("node-a", &offer("nodea", false), &[])[0];
    let paused = json!({"Availability": "pause", "Labels": {"losos.box": "node-a"}});
    assert_eq!(wish.apply(&paused), None);
    let by_hand = json!({"Availability": "drain", "Labels": {"losos.box": "node-a"}});
    assert_eq!(wish.apply(&by_hand), None);
    let ours = json!({"Availability": "drain",
        "Labels": {"losos.box": "node-a", "losos.drained": "1"}});
    let wanted = wish.apply(&ours).expect("a change");
    assert_eq!(wanted["Availability"], "active");
    assert_eq!(wanted["Labels"], json!({"losos.box": "node-a"}));
}

#[test]
fn a_drain_wish_does_not_claim_a_drain_made_by_hand() {
    let mut fake = offer("nodea", true);
    fake.labels_mut()
        .insert("losos.drained".to_owned(), "1".to_owned());
    let wish = &NodeWish::from_offers("node-a", &fake, &[])[0];
    assert!(!wish.labels().contains_key("losos.drained"));
    let by_hand = json!({"Availability": "drain", "Labels": {"losos.box": "node-a"}});
    assert_eq!(wish.apply(&by_hand), None);
}
