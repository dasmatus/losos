//! What the page may send.

use crate::{Address, Change, Draft};
use serde_json::json;
use std::{format, string::String, vec, vec::Vec};

#[test]
fn addresses_are_checked_before_they_reach_a_header() {
    for good in [
        "eva@mattbox.home.arpa",
        "a.b+c@example.org",
        "ján@príklad.sk",
    ] {
        assert!(Address::valid(good), "{good}");
    }
    for bad in [
        "eva",
        "@x.org",
        "eva@localhost",
        "eva@x..org",
        "eva@.org",
        "eva@x.org.",
        "a b@x.org",
        "eva@x.org\r\nBcc: all@x.org",
        "a\u{2028}@x.org",
        "eva@\u{2029}x.org",
        "a\u{00a0}@x.org",
        "<eva@x.org>",
        "eva@x.org,bob@y.org",
        "a@b@c.org",
    ] {
        assert!(!Address::valid(bad), "{bad}");
    }
}

#[test]
fn a_draft_needs_a_recipient_and_takes_lists_or_commas() {
    let d = Draft::parse(&json!({
        "to": "eva@mattbox.home.arpa, bob@example.org",
        "cc": ["ann@example.org"],
        "subject": " Hello ",
        "text": "Hi",
    }))
    .unwrap();
    assert_eq!(*d.to(), ["eva@mattbox.home.arpa", "bob@example.org"]);
    assert_eq!(*d.cc(), ["ann@example.org"]);
    assert_eq!(*d.subject(), "Hello");
    assert_eq!(*d.in_reply_to(), None);

    let r = Draft::parse(&json!({ "to": [], "text": "x" })).unwrap_err();
    assert_eq!(
        (r.status(), r.message().as_str()),
        (400, "add someone to send this to")
    );
    let r = Draft::parse(&json!({ "to": "nobody" })).unwrap_err();
    assert_eq!(*r.message(), "nobody is not an email address");
    let r = Draft::parse(&json!({ "to": "a@b.org", "subject": "a\r\nBcc: x@y.org" })).unwrap_err();
    assert_eq!(r.status(), 400);
    let many: Vec<String> = (0..51).map(|i| format!("p{i}@x.org")).collect();
    assert_eq!(
        Draft::parse(&json!({ "to": many })).unwrap_err().status(),
        400
    );
    let r = Draft::parse(&json!({ "to": "a@b.org", "inReplyTo": "../x" })).unwrap_err();
    assert_eq!(r.status(), 400);
}

#[test]
fn a_change_says_what_and_names_a_real_mailbox() {
    assert_eq!(
        Change::parse(&json!({ "seen": false })).unwrap(),
        Change::default().with_seen(Some(false))
    );
    assert_eq!(Change::parse(&json!({})).unwrap_err().status(), 400);
    assert_eq!(
        Change::parse(&json!({ "mailbox": "a/b" }))
            .unwrap_err()
            .status(),
        400
    );
}

#[test]
fn mail_stays_on_the_box_until_an_edge_carries_it() {
    let draft = |to: &str| {
        Draft::default()
            .with_to(vec![to.into()])
            .with_cc(vec![])
            .with_subject(String::new())
            .with_text(String::new())
            .with_in_reply_to(None)
    };
    assert!(draft("Eva@MattBox.home.arpa")
        .local_only("mattbox.home.arpa")
        .is_ok());
    let r = draft("eva@gmail.com")
        .local_only("mattbox.home.arpa")
        .unwrap_err();
    assert_eq!(r.status(), 422);
    assert!(r.message().starts_with("eva@gmail.com is not on this box"));
    assert!(draft("eva@evilmattbox.home.arpa")
        .local_only("mattbox.home.arpa")
        .is_err());
}
