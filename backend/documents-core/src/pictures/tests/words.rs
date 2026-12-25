use std::string::ToString;

use serde_json::json;

use crate::pictures::{Blur, Change, Refused, Sender};

#[test]
fn only_chat_ids_and_addresses_can_be_trusted() {
    assert_eq!(
        Sender::valid(" @Bo:Box.local ").as_deref(),
        Some("@bo:box.local")
    );
    assert_eq!(
        Sender::valid("Eva@Example.org").as_deref(),
        Some("eva@example.org")
    );
    for bad in [
        "",
        "bo",
        "@bo",
        "@:box",
        "bo@",
        "bo@box",
        "a@b@c.d",
        "@bo:b\u{7}ox",
        "b o@x.org",
    ] {
        assert_eq!(Sender::valid(bad), None, "{bad:?}");
    }
    assert_eq!(
        Sender::checked("nobody").unwrap_err(),
        "id is a chat ID such as @ana:box.local or a mail address"
    );
}

#[test]
fn changes_are_read_strictly() {
    assert_eq!(
        Change::parse(&json!({"blur": "strangers", "nudityCheck": true})).unwrap(),
        Change::build()
            .blur(Some(Blur::Strangers))
            .nudity_check(Some(true))
            .details_check(None)
            .done()
    );
    let quiet = Change::parse(&json!({"detailsCheck": false, "blur": null})).unwrap();
    assert_eq!(quiet.details_check(), Some(false));
    for bad in [
        json!({"blur": "some"}),
        json!({"nudityCheck": "yes"}),
        json!({"age": "adult"}),
        json!([]),
    ] {
        assert!(Change::parse(&bad).is_err(), "{bad}");
    }
}

#[test]
fn a_refusal_carries_the_word_the_page_keys_on() {
    assert_eq!(Refused::NotAdult.code(), "adultRequired");
    assert_eq!(Refused::Child.code(), "childAccount");
    assert_eq!(
        Refused::Child.to_string(),
        "this account is marked as a child's, so the picture settings stay on"
    );
}
