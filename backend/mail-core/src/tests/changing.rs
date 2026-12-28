//! Marking, moving and deleting, and what a refusal looks like.

use crate::{Change, Deletion, Folders, Written};
use serde_json::json;
use std::vec;

#[test]
fn a_refused_send_says_why() {
    let resp = json!({ "methodResponses": [
        ["Email/set", { "created": { "draft": { "id": "x" } } }, "e"],
        ["EmailSubmission/set", { "notCreated": { "send": { "type": "forbiddenFrom", "description": "You are not allowed to send from this address." } } }, "s"],
    ]});
    let r = Written::sent(&resp, false).unwrap_err();
    assert_eq!(r.status(), 422);
    assert_eq!(
        *r.message(),
        "the message was not sent: You are not allowed to send from this address."
    );
    let ok = json!({ "methodResponses": [
        ["Email/set", { "created": { "draft": { "id": "x" } } }, "e"],
        ["EmailSubmission/set", { "created": { "send": { "id": "s" } } }, "s"],
    ]});
    assert!(Written::sent(&ok, false).is_ok());
}

#[test]
fn a_call_the_server_refused_is_not_mistaken_for_an_answer() {
    let resp = json!({ "methodResponses": [["error", { "type": "serverFail" }, "m"]] });
    assert_eq!(Folders::read(&resp).unwrap_err().status(), 502);
    let resp = json!({ "methodResponses": [["error", { "type": "invalidArguments" }, "s"]] });
    assert_eq!(Change::made(&resp).unwrap_err().status(), 404);
}

#[test]
fn flags_are_set_and_cleared_and_a_move_replaces_the_folders() {
    let c = Change::build()
        .seen(Some(false))
        .flagged(Some(true))
        .mailbox(Some("b".into()))
        .done();
    let calls = c.calls("c", "m1");
    assert_eq!(
        calls[0][1]["update"]["m1"],
        json!({ "keywords/$seen": null, "keywords/$flagged": true, "mailboxIds": { "b": true } })
    );
}

#[test]
fn deleting_checks_only_mailbox_membership_without_marking_read() {
    let calls = Deletion::check_calls("c", "m1");
    assert_eq!(
        calls,
        vec![json!(["Email/get", {
            "accountId": "c",
            "ids": ["m1"],
            "properties": ["mailboxIds"],
        }, "g"])]
    );
    assert_eq!(
        Deletion::mailbox_ids(&json!({ "methodResponses": [
            ["Email/get", { "list": [{ "mailboxIds": { "inbox": true, "trash": true } }] }, "g"]
        ]}))
        .unwrap(),
        ["inbox", "trash"]
    );
    assert_eq!(
        Deletion::mailbox_ids(&json!({ "methodResponses": [
            ["Email/get", { "list": [] }, "g"]
        ]}))
        .unwrap_err()
        .status(),
        404
    );
}
