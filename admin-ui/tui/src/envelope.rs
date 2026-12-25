//! One call through the signed and encrypted endpoint. The contract is
//! docs/terminal-access.md, "One call".
//!
//! The request's plaintext is `{v, host, token, method, path, ts, nonce,
//! body}`. It is signed by the user's key and encrypted to the pinned host
//! key in one `OpenPGP` message, `POSTed` as `application/pgp-encrypted`. A
//! sealed answer must decrypt with the user's key, carry a signature by the
//! pinned host key and echo the nonce. Anything else is a plain JSON error
//! the server gave before it could trust anyone.

use serde_json::Value;

use crate::graph::{Ask, Question};
use crate::http::HttpError;
use crate::problem::{Problem, Result};
use crate::tr;
use crate::vault::HostKind;

mod session;
pub use session::Session;

pub const PGP_TYPE: &str = "application/pgp-encrypted";

/// What came back.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, edit(body), take(body), parts, build)]
pub struct Answer {
    /// The inner call's status, or the HTTP status of a plain refusal.
    status: u16,
    /// The inner answer's JSON (a string when it was not JSON), or the plain
    /// refusal's `{error}`.
    body: Value,
    /// True when the answer was sealed and checked.
    sealed: bool,
}

impl Answer {
    #[must_use]
    pub fn ok(&self) -> bool {
        self.status < 400
    }

    /// The error sentence of a refusal, plain or sealed.
    pub fn error_text(&self) -> String {
        if let Some(e) = self.body.get("error").and_then(Value::as_str) {
            return e.to_string();
        }
        if let Some(s) = self.body.as_str().map(str::trim).filter(|s| !s.is_empty()) {
            return s.chars().take(300).collect();
        }
        format!("HTTP {}", self.status)
    }

    /// The body of a success, or a problem carrying the host's own sentence.
    /// # Errors
    /// The host's problem when the status is not a success.
    pub fn into_result(self) -> Result<Value> {
        if self.ok() {
            Ok(self.body)
        } else {
            Err(Problem::new("losos::refused", self.error_text()))
        }
    }
}

/// One request, ready to send: a JSON body, or the text a route reads raw,
/// and for a destructive call the tool's name the person agreed to.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, edit(body), build)]
pub struct Call {
    method: String,
    path: String,
    body: Value,
    raw: bool,
    confirm: Option<String>,
}

/// Anything that can carry a call: the envelope, or a table of answers in
/// tests and the screenshots.
pub trait Transport: Send + Sync {
    /// # Errors
    /// When the host cannot be reached or its answer cannot be opened.
    fn request(&self, method: &str, path: &str, body: Value) -> Result<Answer>;

    /// # Errors
    /// When the call fails or the host answers with a problem.
    fn get(&self, path: &str) -> Result<Value> {
        self.request("GET", path, Value::Null)?.into_result()
    }

    /// # Errors
    /// When the call fails or the host answers with a problem.
    fn post(&self, path: &str, body: Value) -> Result<Value> {
        self.request("POST", path, body)?.into_result()
    }

    /// Put a question to the box's GraphQL API and take the field's answer.
    /// # Errors
    /// When the box cannot be reached or has no such API yet.
    fn ask(&self, question: &Question) -> Result<Answer> {
        Question::answered(self.call(&question.posted())?)
    }

    /// What `ask` answers.
    /// # Errors
    /// When the question fails or the box refuses it.
    fn query(&self, ask: Ask) -> Result<Value> {
        self.ask(&ask.with(Value::Null))?.into_result()
    }

    /// What `ask` answers for `variables`.
    /// # Errors
    /// When the question fails or the box refuses it.
    fn mutate(&self, ask: Ask, variables: Value) -> Result<Value> {
        self.ask(&ask.with(variables))?.into_result()
    }

    /// A whole call. Only a carrier that can say so passes on the raw text
    /// and the confirmation; the rest send the body as JSON.
    /// # Errors
    /// When the host cannot be reached or its answer cannot be opened.
    fn call(&self, call: &Call) -> Result<Answer> {
        self.request(&call.method, &call.path, call.body.clone())
    }
}

#[must_use]
pub fn call_url(url: &str, kind: HostKind) -> String {
    match kind {
        HostKind::Edge => format!("{url}/operator/call"),
        HostKind::Box => format!("{url}/api/access/call"),
    }
}

#[must_use]
pub fn host_key_url(url: &str, kind: HostKind) -> String {
    match kind {
        HostKind::Edge => format!("{url}/operator/host-key"),
        HostKind::Box => format!("{url}/api/access/host-key"),
    }
}

#[must_use]
pub fn new_nonce() -> String {
    hex::encode(rand::random::<[u8; 16]>())
}

#[must_use]
pub fn unreachable(url: &str, error: HttpError) -> Problem {
    match error {
        HttpError::Unreachable(detail) | HttpError::NoConnection(detail) => Problem::new(
            "losos::unreachable",
            tr!("tui.envelope.unreachable", url = url, detail = detail),
        ),
        HttpError::CertificateChanged => Problem::new(
            "losos::certificate_changed",
            tr!("tui.host.certificateChanged", url = url),
        )
        .help(tr!("tui.host.certificateHelp", url = url)),
    }
}
