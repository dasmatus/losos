//! Stalwart's answers, and a server that gives them.

use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

use serde_json::{json, Value};

use crate::{Login, Refused, Request, Response, Session, Transport};

/// Answers more than one test reads.
pub(super) struct Answer;

impl Answer {
    pub(super) fn folders() -> Value {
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

    pub(super) fn ok(body: &Value) -> Response {
        Response::build()
            .status(200)
            .content_type("application/json".into())
            .body(serde_json::to_vec(body).unwrap())
            .done()
    }
}

/// A server that answers from a script and records what it was asked.
pub(super) struct Script {
    asked: Mutex<Vec<Request>>,
    answers: Mutex<Vec<Response>>,
}

impl Script {
    pub(super) fn of(answers: &[Value]) -> Script {
        Script {
            asked: Mutex::new(Vec::new()),
            answers: Mutex::new(answers.iter().map(Answer::ok).collect()),
        }
    }

    pub(super) fn session(&self) -> Session<'_> {
        let login = Login::person("matus", "mattbox.home.arpa", "s3cret".into());
        Session::new(self, login, "c".into())
    }

    pub(super) fn paths(&self) -> Vec<String> {
        let asked = self.asked.lock().unwrap();
        asked.iter().map(|req| req.path().clone()).collect()
    }

    pub(super) fn body(&self, at: usize) -> String {
        let asked = self.asked.lock().unwrap();
        String::from_utf8(asked[at].body().clone().unwrap()).unwrap()
    }

    pub(super) fn calls(&self, at: usize) -> Value {
        serde_json::from_str::<Value>(&self.body(at)).unwrap()["methodCalls"].clone()
    }
}

impl Transport for Script {
    fn send(&self, req: &Request) -> Result<Response, Refused> {
        self.asked.lock().unwrap().push(req.clone());
        let mut answers = self.answers.lock().unwrap();
        if answers.is_empty() {
            return Err(Refused::not_up());
        }
        Ok(answers.remove(0))
    }
}
