//! A homeserver for tests that gives one answer and keeps what it was asked.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use std::sync::Mutex;

use serde_json::{json, Value};

use super::{ChatError, Homeserver, Reply, Service};

/// One call as it was made.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get, take(path))]
pub(super) struct Call {
    method: String,
    path: String,
    body: Value,
}

/// The homeserver: its answer to everything, and the calls so far.
pub(super) struct Scripted {
    status: u16,
    body: Value,
    calls: Mutex<Vec<Call>>,
}

impl Scripted {
    pub(super) fn always(body: Value) -> Self {
        Self::answering(200, body)
    }

    pub(super) fn refusing(status: u16, errcode: &str) -> Self {
        Self::answering(status, json!({ "errcode": errcode }))
    }

    fn answering(status: u16, body: Value) -> Self {
        let calls = Mutex::new(Vec::new());
        Self {
            status,
            body,
            calls,
        }
    }

    pub(super) fn service(&self) -> Service<'_> {
        Service::new(self, "mattbox.local", "as-token".to_string())
    }

    pub(super) fn first(&self) -> Call {
        self.calls.lock().unwrap().first().unwrap().clone()
    }

    pub(super) fn last(&self) -> Call {
        self.calls.lock().unwrap().last().unwrap().clone()
    }
}

impl Homeserver for Scripted {
    fn call(
        &self,
        method: &str,
        path: &str,
        token: &str,
        body: Option<&Value>,
    ) -> Result<Reply, ChatError> {
        assert_eq!(token, "as-token");
        self.calls.lock().unwrap().push(Call {
            method: method.to_string(),
            path: path.to_string(),
            body: body.cloned().unwrap_or(Value::Null),
        });
        Ok(Reply::build()
            .status(self.status)
            .headers(Vec::new())
            .body(self.body.clone())
            .done())
    }
}
