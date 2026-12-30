//! A GraphQL field's call to the box's own route: what stops it before it
//! is made, and how its answer is read.

use alloc::string::String;

use serde_json::Value;

use crate::answer::Answer;

/// The rules of one call.
#[derive(Debug, Clone, Copy)]
pub struct Loopback;

impl Loopback {
    /// What the terminal's own call and a GET of the route would be refused:
    /// the inner call no longer shows either.
    // `kept` is a terminal token on a route it does not reach, `reads` a
    // request that came as a GET.
    #[must_use]
    pub fn refusal(kept: bool, reads: bool, method: &str) -> Option<Answer> {
        if kept {
            return Some(Answer::said(403, "a terminal token does not reach this"));
        }
        (reads && method != "GET")
            .then(|| Answer::said(405, "a GET reaches only what reads: ask for this with POST"))
    }

    /// The text of a document or a download, which is one string whatever it
    /// happens to say; `None` for an answer to read as JSON.
    #[must_use]
    pub fn document(status: u16, content_type: Option<&str>, body: &[u8]) -> Option<Value> {
        let document = content_type.is_some_and(|kind| {
            kind.starts_with("text/html") || kind == "application/octet-stream"
        });
        (document && status == 200).then(|| String::from_utf8_lossy(body).into())
    }

    /// No answer. A write nobody waited out may still have been made.
    #[must_use]
    pub fn failed(method: &str, timed_out: bool) -> Answer {
        let why = if method != "GET" && timed_out {
            "the call took too long on the box and its outcome is unknown: \
             check before trying again"
        } else {
            "the call failed on the box"
        };
        Answer::said(502, why)
    }
}
