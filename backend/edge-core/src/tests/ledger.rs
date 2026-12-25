//! The gateways this box disabled.

use super::support::disabled_entry;
use crate::{Ledger, PathEnv};
use losos_edge_path::{Bans, EdgeStatus, PathRule};
use serde_json::json;
use std::vec::Vec;

#[test]
fn the_ledger_file_keeps_its_shape() {
    let ledger = Ledger {
        disabled: vec![disabled_entry()],
    };
    let text = serde_json::to_string(&ledger).unwrap();
    assert!(text.contains("\"ekId\""), "{text}");
    assert_eq!(serde_json::from_str::<Ledger>(&text).unwrap(), ledger);
    assert_eq!(
        serde_json::from_str::<Ledger>("{}").unwrap(),
        Ledger::default()
    );
}

#[test]
fn a_disabled_gateway_that_does_not_answer_is_not_dialled() {
    let ledger: Ledger = serde_json::from_value(json!({ "disabled": [{
        "url": "https://one.example", "ekId": "ek", "fingerprint": "f",
        "code": "tainted", "reason": "its image is not a published one", "since": 1,
    }] }))
    .unwrap();
    let env = |name: &str| {
        format!("LOSOS_EDGE_PATH_URL=https://{name}.example\nLOSOS_EDGE_PATH_TUNNEL={name}.example:2333\n")
    };
    for (name, stays) in [("one", false), ("two", true)] {
        let held = PathEnv::path(&env(name)).unwrap();
        let bans = ledger.banning_held(Bans::default(), Some(&held));
        let mut status = EdgeStatus::found(Vec::new(), true, None);
        status.route(&PathRule {
            hold: Some(&held),
            bans: Some(&bans),
            ..PathRule::default()
        });
        assert_eq!(status.path.is_some(), stays, "{name}");
        assert_eq!(status.held.is_some(), stays, "{name}");
    }
    assert_eq!(ledger.banning_held(Bans::default(), None), Bans::default());
}
