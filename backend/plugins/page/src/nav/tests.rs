use super::super::shell::NavEntry;
use super::*;
use crate::i18n::Locale;
use alloc::{string::String, vec::Vec};
use serde_json::json;

#[test]
fn panes_and_addresses_agree() {
    assert_eq!(pane_path("storage"), "/storage");
    assert_eq!(pane_path("network"), "/settings/network");
    assert_eq!(pane_at("/settings/network"), Some("network"));
    assert_eq!(pane_at("/settings"), Some("network"));
    assert_eq!(pane_at("/mesh"), Some("mesh"));
    assert_eq!(pane_at("/settings/nope"), None);
}

#[test]
fn a_viewer_sees_their_sections_only() {
    let m = Messages::from_pairs(Locale::En, &[]);
    let me = Me::from_json(&json!({
        "name": "ann", "admin": false, "sections": ["storage", "network"],
        "standalone": true, "shared": ["mail"], "spareKey": false
    }));
    let keys: Vec<String> = nav(&me, &m, "/storage", false)
        .into_iter()
        .map(NavEntry::into_key)
        .collect();
    assert_eq!(keys, ["overview", "storage", "mail", "settings"]);
    let settings = nav(&me, &m, "/settings/network", false).pop().unwrap();
    let inner: Vec<&str> = settings
        .children()
        .iter()
        .map(|e| e.key().as_str())
        .collect();
    assert_eq!(inner, ["network"]);
    assert!(settings.holds_current());
}

#[test]
fn an_admin_sees_market_under_mesh() {
    let m = Messages::from_pairs(Locale::En, &[]);
    let me =
        Me::from_json(&json!({"name": "o", "admin": true, "sections": [], "standalone": true}));
    let tree = nav(&me, &m, "/settings/market", false);
    let mesh = tree.iter().find(|e| *e.key() == "mesh").unwrap();
    assert_eq!(mesh.children().len(), 2);
    assert!(mesh.holds_current());
    assert!(tree.iter().any(|e| *e.key() == "lab"));
}

#[test]
fn the_spare_key_has_no_account_and_no_picture() {
    let m = Messages::from_pairs(Locale::En, &[("shell.me.spareKey", "Spare admin key")]);
    let me = Me::from_json(&json!({"spareKey": true, "admin": true, "standalone": true}));
    let p = me.person(&m);
    assert_eq!(*p.label(), "Spare admin key");
    assert!(!p.account());
    assert!(p.initial().is_none());
    assert!(!me.pane_open("account"));
}

#[test]
fn a_picture_elsewhere_is_dropped() {
    let me =
        Me::from_json(&json!({"name": "x", "picture": "https://evil/x.png", "accent": "te\"al"}));
    assert!(me.picture().is_none());
    assert!(me.accent().is_none());
}
