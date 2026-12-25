//! Mail a moderator holds, and lets go.

use super::*;

#[test]
fn held_mail_goes_to_a_quarantine_the_page_never_lists() {
    let dir = tempdir();
    let fake = Fake::default();
    let seen = fake.seen.clone();
    let folders = |extra: &[Value]| {
        let mut list = mailboxes_answer()["methodResponses"][0][1]["list"].clone();
        let all = list.as_array_mut().unwrap();
        all.push(json!({ "id": "f", "name": "Archive", "role": "archive", "totalEmails": 0, "unreadEmails": 0 }));
        all.extend(extra.iter().cloned());
        list
    };
    let quarantine = json!({ "id": "q", "name": Mailbox::quarantine_name(), "role": null, "totalEmails": 1, "unreadEmails": 1 });
    let moved = json!({ "methodResponses": [["Email/set", { "updated": { "m1": null } }, "s"]] });
    *fake.answers.lock().unwrap() = vec![
        ok(&json!({ "methodResponses": [["x:Domain/get",
            { "list": [{ "id": "dom", "name": "mattbox.home.arpa" }] }, "d"]] })),
        ok(&json!({ "methodResponses": [["x:Account/set",
            { "created": { "a": { "id": "e" } } }, "a"]] })),
        ok(&json!({ "primaryAccounts": { "urn:ietf:params:jmap:mail": "d" } })),
        ok(&json!({ "methodResponses": [["Mailbox/get", { "list": folders(&[]) }, "m"]] })),
        ok(&json!({ "methodResponses": [
            ["Mailbox/set", { "created": { "q": { "id": "q" } } }, "s"],
            ["Mailbox/get", { "list": folders(std::slice::from_ref(&quarantine)) }, "m"],
        ]})),
        ok(&moved.clone()),
        ok(
            &json!({ "methodResponses": [["Mailbox/get", { "list": folders(std::slice::from_ref(&quarantine)) }, "m"]] }),
        ),
        ok(
            &json!({ "methodResponses": [["Mailbox/get", { "list": folders(&[quarantine]) }, "m"]] }),
        ),
        ok(&moved),
    ];
    let mail = Mail::new(Some(config(&dir)), Box::new(fake));
    mail.hold(&person("eva"), "m1").unwrap();
    let boxes = mail.mailboxes(&person("eva")).unwrap();
    assert!(
        boxes
            .iter()
            .all(|b| *b.name() != Mailbox::quarantine_name()),
        "{boxes:?}"
    );
    mail.release(&person("eva"), "m1").unwrap();

    let seen = seen.lock().unwrap();
    let body =
        |i: usize| -> Value { serde_json::from_slice(seen[i].body().as_ref().unwrap()).unwrap() };
    assert_eq!(
        body(4)["methodCalls"][0][1]["create"]["q"]["name"],
        Mailbox::quarantine_name()
    );
    assert_eq!(
        body(5)["methodCalls"][0][1]["update"]["m1"]["mailboxIds"],
        json!({ "q": true })
    );
    // Nothing of the message was read on the way.
    for i in 3..seen.len() {
        let calls = body(i)["methodCalls"].to_string();
        assert!(!calls.contains("Email/get"), "{calls}");
    }
    assert_eq!(
        body(8)["methodCalls"][0][1]["update"]["m1"]["mailboxIds"],
        json!({ "a": true })
    );
}
