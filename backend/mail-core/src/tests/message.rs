//! Opening one message.

use crate::{Message, Openpgp, Summary};
use serde_json::json;

#[test]
fn opening_a_message_marks_it_read_and_reads_its_parts() {
    let calls = Message::calls("c", "m1", true);
    assert_eq!(
        calls[1],
        json!(["Email/set", { "accountId": "c", "update": { "m1": { "keywords/$seen": true } } }, "s"])
    );
    let resp = json!({ "methodResponses": [
        ["Email/get", { "list": [{
            "id": "m1", "threadId": "t", "subject": "S", "from": [], "to": [], "cc": [{ "email": "c@x.org" }],
            "receivedAt": "2026-10-21T10:00:00Z", "preview": "", "keywords": {}, "hasAttachment": true,
            "mailboxIds": { "a": true },
            "textBody": [{ "partId": "1", "type": "text/plain" }, { "partId": "3", "type": "text/plain" }],
            "htmlBody": [{ "partId": "2", "type": "text/html" }],
            "attachments": [{ "blobId": "b1", "name": "plan.pdf", "type": "application/pdf", "size": 1200 },
                             { "blobId": "b2", "name": null, "size": 4 }],
            "bodyValues": { "1": { "value": "line one" }, "3": { "value": "line two" } },
        }]}, "g"],
        ["Email/set", { "updated": { "m1": null } }, "s"],
    ]});
    let m = Message::read(&resp, true).unwrap();
    assert!(m.summary().seen());
    assert_eq!(*m.text(), "line one\nline two");
    assert!(m.has_html());
    assert_eq!(*m.mailbox_ids(), ["a"]);
    assert_eq!(*m.cc()[0].email(), "c@x.org");
    assert_eq!(*m.attachments()[1].name(), "attachment");
    assert_eq!(*m.attachments()[1].kind(), "application/octet-stream");

    let missing =
        json!({ "methodResponses": [["Email/get", { "list": [], "notFound": ["m9"] }, "g"]] });
    assert_eq!(Message::read(&missing, true).unwrap_err().status(), 404);
}

#[test]
fn the_companion_opens_a_message_and_leaves_it_unread() {
    let calls = Message::calls("c", "m1", false);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0][0], "Email/get");
    let resp = json!({ "methodResponses": [["Email/get", { "list": [{
        "id": "m1", "threadId": "t", "subject": "S", "from": [], "to": [],
        "receivedAt": "2026-10-21T10:00:00Z", "preview": "", "keywords": {},
        "hasAttachment": false, "mailboxIds": { "a": true },
        "textBody": [], "htmlBody": [], "attachments": [], "bodyValues": {},
    }] }, "g"]] });
    assert!(!Message::read(&resp, false).unwrap().summary().seen());
}

#[test]
fn html_opens_links_in_a_new_tab() {
    let resp = json!({ "methodResponses": [["Email/get", { "list": [{
        "id": "m1", "htmlBody": [{ "partId": "2", "type": "text/html" }],
        "bodyValues": { "2": { "value": "<p><a href=\"https://x.org\">x</a></p>" } },
    }]}, "g"]]});
    let html = Message::read_html(&resp).unwrap();
    assert!(html.starts_with("<!doctype html><meta charset=\"utf-8\"><base target=\"_blank\">"));
    assert!(html.ends_with("<p><a href=\"https://x.org\">x</a></p>"));
}

#[test]
fn a_raw_header_is_read_as_stalwart_names_it() {
    // Stalwart answers header:Content-Type:asRaw under header:Content-Type.
    let stalwart = json!({ "header:Content-Type": " multipart/signed; micalg=pgp-sha256" });
    assert_eq!(
        Summary::raw_header(&stalwart, "Content-Type"),
        Some(" multipart/signed; micalg=pgp-sha256")
    );
    let spec = json!({ "header:Autocrypt:asRaw": " addr=x" });
    assert_eq!(Summary::raw_header(&spec, "Autocrypt"), Some(" addr=x"));
    assert_eq!(Summary::raw_header(&spec, "Content-Type"), None);
}

#[test]
fn openpgp_mail_is_told_apart_by_its_type_or_its_armour() {
    assert_eq!(
        Openpgp::kind(
            "multipart/encrypted; protocol=\"application/pgp-encrypted\"; boundary=x",
            ""
        ),
        Some("encrypted")
    );
    assert_eq!(
        Openpgp::kind(
            "multipart/signed; micalg=pgp-sha256;\r\n protocol=\"application/pgp-signature\"",
            ""
        ),
        Some("signed")
    );
    assert_eq!(
        Openpgp::kind(
            "multipart/signed; protocol=\"application/pkcs7-signature\"",
            ""
        ),
        None
    );
    assert_eq!(
        Openpgp::kind("text/plain", "hi\n-----BEGIN PGP MESSAGE-----\n"),
        Some("encrypted")
    );
    assert_eq!(
        Openpgp::kind("", "-----BEGIN PGP SIGNED MESSAGE-----"),
        Some("signed")
    );
    assert_eq!(Openpgp::kind("text/plain", "hello"), None);
}
