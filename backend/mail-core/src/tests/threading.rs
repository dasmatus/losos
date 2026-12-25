//! A reply, and the first message a person ever sends.

use super::answer::Answer;
use crate::{Address, Draft, Prepared, Written};
use serde_json::json;
use std::vec;

#[test]
fn a_reply_carries_the_threading_headers_and_a_first_send_makes_an_identity() {
    let resp = json!({ "methodResponses": [
        ["Identity/get", { "list": [] }, "i"],
        Answer::folders()["methodResponses"][0].clone(),
        ["Email/get", { "list": [{ "id": "m1", "messageId": ["abc@x.org"], "references": ["root@x.org"] }] }, "r"],
    ]});
    let prep = Prepared::read(&resp, "matus@mattbox.home.arpa").unwrap();
    assert_eq!(prep.identity, None);
    assert_eq!((prep.drafts.as_str(), prep.sent.as_str()), ("d", "e"));
    let from = Address {
        name: Some("Matus".into()),
        email: "matus@mattbox.home.arpa".into(),
    };
    let draft = Draft {
        to: vec!["eva@mattbox.home.arpa".into()],
        cc: vec![],
        subject: "Re: plan".into(),
        text: "Yes.".into(),
        in_reply_to: Some("m1".into()),
        ..Draft::default()
    };
    let written = |draft: &Draft, prep: &Prepared| {
        Written {
            from: &from,
            draft,
            autocrypt: None,
        }
        .calls("c", prep)
    };
    let calls = written(&draft, &prep);
    assert_eq!(calls[0][0], "Identity/set");
    let email = &calls[1][1]["create"]["draft"];
    assert_eq!(email["mailboxIds"], json!({ "d": true }));
    assert_eq!(email["inReplyTo"], json!(["abc@x.org"]));
    assert_eq!(email["references"], json!(["root@x.org", "abc@x.org"]));
    assert!(email.get("cc").is_none());
    let sub = &calls[2][1];
    assert_eq!(
        sub["create"]["send"],
        json!({ "identityId": "#me", "emailId": "#draft" })
    );
    assert_eq!(
        sub["onSuccessUpdateEmail"]["#send"],
        json!({ "mailboxIds/d": null, "mailboxIds/e": true, "keywords/$draft": null })
    );

    let known = json!({ "methodResponses": [
        ["Identity/get", { "list": [{ "id": "i7", "email": "MATUS@mattbox.home.arpa" }] }, "i"],
        Answer::folders()["methodResponses"][0].clone(),
    ]});
    let prep = Prepared::read(&known, "matus@mattbox.home.arpa").unwrap();
    assert_eq!(prep.identity.as_deref(), Some("i7"));
    let calls = written(
        &Draft {
            in_reply_to: None,
            ..draft
        },
        &prep,
    );
    assert_eq!(calls[0][0], "Email/set");
    assert_eq!(calls[1][1]["create"]["send"]["identityId"], "i7");
}
