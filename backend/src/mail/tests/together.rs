//! The mail between a person and one address.

use super::*;

#[test]
fn only_mail_with_that_very_address_is_listed_and_the_bin_stays_shut() {
    let mail_from = |id: &str, from: &str, to: &str| {
        json!({ "id": id, "threadId": id, "subject": id, "from": [{ "name": null, "email": from }],
            "to": [{ "name": null, "email": to }], "receivedAt": "2026-12-20T10:00:00Z",
            "preview": "", "keywords": {}, "hasAttachment": false })
    };
    let dir = tempdir();
    let fake = Fake::default();
    let seen = fake.seen.clone();
    let me = "matus@mattbox.home.arpa";
    let mut folders = archived_answer();
    folders["methodResponses"][1][1]["list"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": "h", "name": Mailbox::quarantine_name(), "role": null, "totalEmails": 1 }));
    folders["methodResponses"].as_array_mut().unwrap().remove(0);
    *fake.answers.lock().unwrap() = vec![
        ok(&folders),
        ok(&json!({ "methodResponses": [
            ["Email/query", { "ids": ["m3", "m2", "m1"] }, "q"],
            ["Email/get", { "list": [
                mail_from("m1", "Eva@mattbox.home.arpa", me),
                mail_from("m2", "eva.novak@mattbox.home.arpa", me),
                mail_from("m3", me, "eva@mattbox.home.arpa"),
            ]}, "g"],
        ]})),
    ];
    let mail = Mail::new(Some(config(&dir)), Box::new(fake));
    mail.accounts
        .lock()
        .unwrap()
        .insert("matus".into(), "c".into());

    let found = mail
        .between(&person("matus"), "eva@mattbox.home.arpa")
        .unwrap();
    let ids: Vec<&str> = found.iter().map(|m| m.id().as_str()).collect();
    assert_eq!(ids, ["m3", "m1"]);

    let asked: Value =
        serde_json::from_slice(seen.lock().unwrap()[1].body().as_ref().unwrap()).unwrap();
    let left_out = &asked["methodCalls"][0][1]["filter"]["conditions"][0]["inMailboxOtherThan"];
    let mut left_out: Vec<&str> = left_out
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect();
    left_out.sort_unstable();
    assert_eq!(left_out, ["b", "c", "d", "h"]);
    assert_eq!(
        mail.between(&person("matus"), "eva").unwrap_err().status(),
        400
    );
}
