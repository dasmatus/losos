//! One HTTP exchange with the mail server: its bytes, and where they go.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::Value;

use crate::{Login, Refused};

/// One HTTP request to the mail server.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get(method, path, user, secret, body), build)]
pub struct Request {
    method: &'static str,
    path: String,
    /// Basic credentials: the user and the secret.
    user: String,
    secret: String,
    body: Option<Vec<u8>>,
    /// The body's type; `None` is JSON, which every call but an upload is.
    content_type: Option<String>,
}

/// Its answer.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, take(content_type, body), new, build)]
pub struct Response {
    status: u16,
    content_type: String,
    body: Vec<u8>,
}

/// Where requests go: the server over loopback, or a fake in the tests.
pub trait Transport: Send + Sync {
    /// Send `req` and read the whole answer.
    /// # Errors
    /// `Refused` when nothing answered.
    fn send(&self, req: &Request) -> Result<Response, Refused>;
}

impl Request {
    fn get(login: &Login, path: String) -> Request {
        Request {
            method: "GET",
            path,
            user: login.user().clone(),
            secret: login.secret().clone(),
            body: None,
            content_type: None,
        }
    }

    /// A JMAP request: `doc` is the envelope of its calls.
    #[must_use]
    pub fn jmap(login: &Login, doc: &Value) -> Request {
        Request {
            method: "POST",
            body: Some(serde_json::to_vec(doc).unwrap_or_default()),
            ..Request::get(login, "/jmap/".to_string())
        }
    }

    /// The document that names the login's account.
    #[must_use]
    pub fn session(login: &Login) -> Request {
        Request::get(login, "/jmap/session".to_string())
    }

    /// Hand the server a file or a whole message, for a call to point at.
    #[must_use]
    pub fn upload(login: &Login, account: &str, kind: &str, bytes: Vec<u8>) -> Request {
        Request {
            method: "POST",
            body: Some(bytes),
            content_type: Some(kind.to_string()),
            ..Request::get(login, format!("/jmap/upload/{account}/"))
        }
    }

    #[must_use]
    pub fn download(login: &Login, account: &str, blob: &str) -> Request {
        Request::get(login, format!("/jmap/download/{account}/{blob}/file"))
    }

    /// The bytes of the request, HTTP/1.0 to `host`. The credentials go in
    /// a header, never a URL.
    #[must_use]
    pub fn to_bytes(&self, host: &str) -> Vec<u8> {
        let auth = STANDARD.encode(format!("{}:{}", self.user, self.secret));
        let mut out = format!(
            "{} {} HTTP/1.0\r\nHost: {host}\r\nAuthorization: Basic {auth}\r\nAccept: application/json\r\n",
            self.method, self.path
        )
        .into_bytes();
        if let Some(body) = &self.body {
            out.extend_from_slice(
                format!(
                    "Content-Type: {}\r\nContent-Length: {}\r\n",
                    self.content_type.as_deref().unwrap_or("application/json"),
                    body.len()
                )
                .as_bytes(),
            );
        }
        out.extend_from_slice(b"\r\n");
        if let Some(body) = &self.body {
            out.extend_from_slice(body);
        }
        out
    }
}

impl Response {
    /// Status, content type and body of a whole HTTP/1.x answer.
    #[must_use]
    pub fn parse(raw: &[u8]) -> Option<Response> {
        let at = raw.windows(4).position(|w| w == b"\r\n\r\n")?;
        let head = core::str::from_utf8(&raw[..at]).ok()?;
        let mut lines = head.split("\r\n");
        let status = lines.next()?.split(' ').nth(1)?.parse().ok()?;
        let content_type = lines
            .filter_map(|l| l.split_once(':'))
            .find(|(k, _)| k.trim().eq_ignore_ascii_case("content-type"))
            .map_or_default(|(_, v)| v.trim().to_string());
        Some(Response {
            status,
            content_type,
            body: raw[at + 4..].to_vec(),
        })
    }

    /// The body as JSON; `what` names it in the log when it is not.
    pub(crate) fn json(&self, what: &str) -> Result<Value, Refused> {
        serde_json::from_slice(&self.body).map_err(|_| Refused::odd(what))
    }
}
