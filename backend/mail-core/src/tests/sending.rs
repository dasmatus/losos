//! Sending a draft from its first call to its last.

use std::format;
use std::string::{String, ToString};
use std::vec;

use serde_json::{json, Value};

use super::answer::{Answer, Script};
use crate::setup::Plan;
use crate::{Address, Draft, Login, Outgoing, PgpBody, Stamp, Upload};

fn from() -> Address {
    Address::new(Some("Matus".into()), "matus@mattbox.home.arpa".into())
}

fn prepared(identities: &Value) -> Value {
    json!({ "methodResponses": [
        ["Identity/get", { "list": identities }, "i"],
        Answer::folders()["methodResponses"][0].clone(),
    ]})
}

fn stamp() -> Stamp {
    Stamp::new([7; 16], [9; 16], "mattbox.home.arpa", "Thu".into())
}

#[test]
fn a_written_message_hands_its_files_over_first_and_needs_no_stamp() {
    let server = Script::of(&[
        prepared(&json!([{ "id": "i7", "email": "matus@mattbox.home.arpa" }])),
        json!({ "blobId": "b9", "size": 3 }),
        json!({ "methodResponses": [
            ["Email/set", { "created": { "draft": { "id": "x" } } }, "e"],
            ["EmailSubmission/set", { "created": { "send": { "id": "s" } } }, "s"],
        ]}),
    ]);
    let draft = Draft::default()
        .with_to(vec!["eva@mattbox.home.arpa".into()])
        .with_files(vec![Upload::build()
            .name("plan.txt".into())
            .kind("text/plain".into())
            .data(b"abc".to_vec())
            .done()]);
    let outgoing = Outgoing::build()
        .from(from())
        .draft(&draft)
        .autocrypt(Some(" addr=x"))
        .done();
    server
        .session()
        .send(&outgoing, || panic!("the server stamps it"))
        .unwrap();
    assert_eq!(server.paths(), ["/jmap/", "/jmap/upload/c/", "/jmap/"]);
    assert_eq!(server.body(1), "abc");
    let email = &server.calls(2)[0][1]["create"]["draft"];
    assert_eq!(email["attachments"][0]["blobId"], "b9");
    assert_eq!(email["header:Autocrypt:asRaw"], " addr=x");
}

#[test]
fn an_openpgp_message_is_built_uploaded_imported_and_submitted() {
    let answers = [
        prepared(&json!([])),
        json!({ "methodResponses": [["Identity/set", { "created": { "me": { "id": "i1" } } }, "i"]] }),
        json!({ "blobId": "b1" }),
        json!({ "methodResponses": [["Email/import", { "created": { "m": { "id": "e9" } } }, "e"]] }),
        json!({ "methodResponses": [["EmailSubmission/set", { "created": { "send": { "id": "s" } } }, "s"]] }),
    ];
    let server = Script::of(&answers);
    let signed = |part: String| {
        Draft::default()
            .with_to(vec!["eva@mattbox.home.arpa".into()])
            .with_pgp(Some(PgpBody::Signed {
                part,
                signature: "SIG".into(),
                micalg: "pgp-sha256",
            }))
    };
    let draft = signed("Content-Type: text/plain\r\n\r\nAhoj".into());
    let outgoing = |draft| {
        Outgoing::build()
            .from(from())
            .draft(draft)
            .autocrypt(None)
            .done()
    };
    server.session().send(&outgoing(&draft), stamp).unwrap();
    assert_eq!(
        server.paths(),
        ["/jmap/", "/jmap/", "/jmap/upload/c/", "/jmap/", "/jmap/"]
    );
    let raw = server.body(2);
    assert!(raw.contains("From: Matus <matus@mattbox.home.arpa>\r\n"));
    assert!(raw.contains(&format!(
        "Message-ID: <{}@mattbox.home.arpa>\r\n",
        "09".repeat(16)
    )));
    let boundary = format!("losos-{}", "07".repeat(16));
    assert!(raw.contains(&boundary), "{raw}");
    let sent = &server.calls(4)[0][1]["create"]["send"];
    assert_eq!(*sent, json!({ "identityId": "i1", "emailId": "e9" }));

    // A part that holds the boundary would end early: refused, not uploaded.
    let server = Script::of(&answers);
    let draft = signed(boundary);
    let refused = server.session().send(&outgoing(&draft), stamp).unwrap_err();
    assert_eq!(refused.status(), 400);
    assert_eq!(server.paths().len(), 2);
}

#[test]
fn a_plan_is_applied_entry_by_entry_and_only_where_it_differs() {
    let plan = json!({ "entries": [
        { "type": "x:Domain", "key": "name", "items": [{ "name": "box.home.arpa" }] },
        { "type": "x:SystemSettings", "singleton": true,
          "value": { "defaultDomainId": { "$ref": ["x:Domain", "name", "box.home.arpa"] } } },
    ]});
    let plan = Plan::parse(&plan.to_string()).unwrap();
    let server = Script::of(&[
        json!({ "methodResponses": [["x:Domain/get", { "list": [] }, "g"]] }),
        json!({ "methodResponses": [["x:Domain/set", { "created": { "i0": { "id": "d1" } } }, "s"]] }),
        json!({ "methodResponses": [["x:SystemSettings/get",
            { "list": [{ "id": "singleton", "defaultDomainId": "d1" }] }, "g"]] }),
    ]);
    let login = Login::admin("s3cret".into());
    assert_eq!(plan.apply(&server, &login), Ok(1));
    assert_eq!(server.calls(1)[0][0], "x:Domain/set");
    let gone = plan.apply(&server, &login).unwrap_err();
    assert_eq!(
        gone,
        "the mail server is starting; try again in a minute".to_string()
    );
}
