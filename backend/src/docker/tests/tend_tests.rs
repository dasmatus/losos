//! What a manager keeps true of each node ([`NodeWish`]).

use crate::docker::{NodeWish, Offer};
use serde_json::json;

fn offer(node: &str, drain: bool) -> Offer {
    Offer {
        node: Some(node.into()),
        labels: [
            ("losos.box".to_owned(), node.to_owned()),
            ("other".to_owned(), "dropped".to_owned()),
        ]
        .into_iter()
        .collect(),
        drain,
        ..Offer::default()
    }
}

#[test]
fn every_offer_naming_a_node_is_a_wish_and_only_losos_labels_ride() {
    let heard = vec![
        ("b".to_owned(), offer("node-b", true)),
        ("c".to_owned(), Offer::default()),
    ];
    let wishes = NodeWish::from_offers(&offer("node-a", false), &heard);
    assert_eq!(wishes.len(), 2);
    assert_eq!(wishes[0].availability, "active");
    assert_eq!(wishes[1].availability, "drain");
    assert_eq!(wishes[1].labels.keys().collect::<Vec<_>>(), ["losos.box"]);
}

#[test]
fn a_node_already_as_wished_is_left_alone() {
    let wish = &NodeWish::from_offers(&offer("node-a", false), &[])[0];
    let spec = json!({"Role": "manager", "Availability": "active",
        "Labels": {"losos.box": "node-a"}});
    assert_eq!(wish.apply(&spec), None);
}

#[test]
fn a_wish_drains_and_relabels_but_keeps_labels_it_does_not_set() {
    let wish = &NodeWish::from_offers(&offer("node-a", true), &[])[0];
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
    let wish = &NodeWish::from_offers(&offer("node-a", false), &[])[0];
    let wanted = wish
        .apply(&json!({"Availability": "active"}))
        .expect("a change");
    assert_eq!(wanted["Labels"], json!({"losos.box": "node-a"}));
}

#[test]
fn a_pause_and_a_hand_made_drain_stay_but_our_drain_is_undone() {
    let wish = &NodeWish::from_offers(&offer("node-a", false), &[])[0];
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
    let mut fake = offer("node-a", true);
    fake.labels
        .insert("losos.drained".to_owned(), "1".to_owned());
    let wish = &NodeWish::from_offers(&fake, &[])[0];
    assert!(!wish.labels.contains_key("losos.drained"));
    let by_hand = json!({"Availability": "drain", "Labels": {"losos.box": "node-a"}});
    assert_eq!(wish.apply(&by_hand), None);
}
