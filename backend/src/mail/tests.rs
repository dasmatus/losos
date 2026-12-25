//! The service over a scripted server: accounts, holding, and ids.

use super::*;
use std::path::PathBuf;

use serde_json::{json, Value};
use std::sync::Arc;

fn person(name: &str) -> crate::people::Person {
    crate::people::Person {
        name: name.into(),
        display_name: name.to_uppercase(),
        groups: vec![],
    }
}

/// A server that answers from a script and records what it was asked.
#[derive(Default)]
struct Fake {
    seen: Arc<Mutex<Vec<Request>>>,
    answers: Mutex<Vec<Response>>,
}

fn ok(body: &Value) -> Response {
    Response {
        status: 200,
        content_type: "application/json".into(),
        body: serde_json::to_vec(body).unwrap(),
    }
}

impl Transport for Fake {
    fn send(&self, req: &Request) -> Result<Response, Refused> {
        self.seen.lock().unwrap().push(req.clone());
        let mut answers = self.answers.lock().unwrap();
        if answers.is_empty() {
            return Err(Refused::not_up());
        }
        Ok(answers.remove(0))
    }
}

fn config(dir: &std::path::Path) -> Config {
    let secret_file = dir.join("secret");
    std::fs::write(&secret_file, "s3cret\n").unwrap();
    Config {
        addr: "127.0.0.1:1".into(),
        secret_file,
        domain: "mattbox.home.arpa".into(),
    }
}

fn tempdir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "losos-mail-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn mailboxes_answer() -> Value {
    json!({ "methodResponses": [["Mailbox/get", { "list": [
        { "id": "c", "name": "Junk Mail", "role": "junk", "totalEmails": 0, "unreadEmails": 0 },
        { "id": "b", "name": "Deleted Items", "role": "trash", "totalEmails": 1, "unreadEmails": 0 },
        { "id": "z", "name": "Receipts", "role": null, "totalEmails": 2, "unreadEmails": 1 },
        { "id": "y", "name": "2026", "role": null, "parentId": "z", "totalEmails": 0, "unreadEmails": 0 },
        { "id": "d", "name": "Drafts", "role": "drafts", "totalEmails": 0, "unreadEmails": 0 },
        { "id": "e", "name": "Sent Items", "role": "sent", "totalEmails": 3, "unreadEmails": 0 },
        { "id": "a", "name": "Inbox", "role": "inbox", "totalEmails": 5, "unreadEmails": 2 },
    ]}, "m"]]})
}

/// The same folders after the Archive was made, as Stalwart answers
/// [Mailbox/set, Mailbox/get].
fn archived_answer() -> Value {
    let mut answer = mailboxes_answer();
    let get = answer["methodResponses"][0].clone();
    answer["methodResponses"][0] =
        json!(["Mailbox/set", { "created": { "a": { "id": "f" } } }, "s"]);
    answer["methodResponses"].as_array_mut().unwrap().push(get);
    answer["methodResponses"][1][1]["list"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": "f", "name": "Archive", "role": "archive", "totalEmails": 0, "unreadEmails": 0 }));
    answer
}

#[test]
fn without_mail_on_this_box_every_call_is_not_found() {
    let mail = Mail::new(None, Box::new(Fake::default()));
    assert!(mail.open().is_none());
    let r = mail.mailboxes(&person("eva")).unwrap_err();
    assert_eq!(
        (r.status, r.message.as_str()),
        (404, "there is no mail on this box")
    );
}

#[test]
fn the_first_call_makes_the_account_and_acts_as_the_person() {
    let dir = tempdir();
    let fake = Fake::default();
    let seen = fake.seen.clone();
    *fake.answers.lock().unwrap() = vec![
        ok(&json!({ "methodResponses": [["x:Domain/get",
            { "list": [{ "id": "dom", "name": "mattbox.home.arpa" }] }, "d"]] })),
        ok(&json!({ "methodResponses": [["x:Account/set",
            { "notCreated": { "a": { "type": "alreadyExists" } } }, "a"]] })),
        ok(&json!({ "primaryAccounts": { "urn:ietf:params:jmap:mail": "d" } })),
        ok(&mailboxes_answer()),
        ok(&archived_answer()),
        ok(&archived_answer()),
    ];
    let mail = Mail::new(Some(config(&dir)), Box::new(fake));
    let boxes = mail.mailboxes(&person("eva")).unwrap();
    // Stalwart had no Archive; there is one now, after Sent.
    assert_eq!(boxes.len(), 8);
    assert_eq!(boxes[3].role.as_deref(), Some("archive"));
    mail.mailboxes(&person("eva")).unwrap();

    let seen = seen.lock().unwrap();
    assert_eq!(
        seen.len(),
        6,
        "the account and the Archive are made once: {seen:#?}"
    );
    let make: Value = serde_json::from_slice(seen[4].body.as_ref().unwrap()).unwrap();
    assert_eq!(make["methodCalls"][0][0], "Mailbox/set");
    assert_eq!(make["methodCalls"][0][1]["create"]["a"]["role"], "archive");
    for req in &seen[..2] {
        assert_eq!(
            (req.method, req.path.as_str(), req.user.as_str()),
            ("POST", "/jmap/", Admin::Master.name())
        );
    }
    let domain: Value = serde_json::from_slice(seen[0].body.as_ref().unwrap()).unwrap();
    assert_eq!(domain["methodCalls"][0][0], "x:Domain/get");
    assert_eq!(domain["using"][1], "urn:stalwart:jmap");
    let account: Value = serde_json::from_slice(seen[1].body.as_ref().unwrap()).unwrap();
    assert_eq!(
        account["methodCalls"][0][1]["create"]["a"],
        json!({ "@type": "User", "name": "eva", "domainId": "dom", "description": "EVA" })
    );
    assert_eq!(seen[2].path, "/jmap/session");
    for req in &seen[2..] {
        assert_eq!(req.user, "eva@mattbox.home.arpa%losos");
        assert_eq!(req.secret, "s3cret");
    }
    let jmap: Value = serde_json::from_slice(seen[3].body.as_ref().unwrap()).unwrap();
    assert_eq!(jmap["methodCalls"][0][1]["accountId"], "d");
}

#[test]
fn a_server_that_does_not_answer_is_starting() {
    let dir = tempdir();
    let mail = Mail::new(Some(config(&dir)), Box::new(Fake::default()));
    let r = mail.mailboxes(&person("eva")).unwrap_err();
    assert_eq!(r.status, 503);
}

#[test]
fn ids_from_the_page_are_checked_before_any_request() {
    let dir = tempdir();
    let fake = Fake::default();
    let seen = fake.seen.clone();
    let mail = Mail::new(Some(config(&dir)), Box::new(fake));
    assert_eq!(
        mail.message(&person("eva"), "../../api", true)
            .unwrap_err()
            .status,
        400
    );
    assert_eq!(
        mail.download(&person("eva"), "x y").unwrap_err().status,
        400
    );
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn neighbours_are_the_people_who_can_sign_in() {
    let dir = tempdir();
    let mail = Mail::new(Some(config(&dir)), Box::new(Fake::default()));
    let listed = |name: &str, disabled| crate::people::Listed {
        name: name.into(),
        display_name: name.into(),
        email: String::new(),
        groups: vec![],
        disabled,
    };
    let n = mail.neighbours(&[listed("eva", false), listed("bob", true)]);
    assert_eq!(n.len(), 1);
    assert_eq!(n[0].address, "eva@mattbox.home.arpa");
}

mod holding;
mod together;
