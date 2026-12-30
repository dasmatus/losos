//! The answers every route shares: a command's result, or why not.

use crate::http::Api;
use crate::io_backend::IoLosos;
use actix_web::http::{header, StatusCode};
use actix_web::HttpResponse;
use anyhow::Context;
use losos_admission_core::throttle::Wait;
use losos_admission_core::turned::Turned;
use losos_wire_core::answer::Answer;
use losos_wire_core::refusal::Refusal;

/// The answers every route shares: a command's result, or why not.
pub(in crate::http) struct Reply;

impl Reply {
    /// `{"error": "..."}` at the given status: the shape the SPA expects.
    pub(in crate::http) fn err(status: actix_web::http::StatusCode, msg: &str) -> HttpResponse {
        HttpResponse::build(status).json(serde_json::json!({ "error": msg }))
    }

    /// Run a command, or report it as a 500.
    ///
    /// The client is told only that the command failed. The context chain names
    /// filesystem paths and half the appliance's layout, and it goes to the journal
    /// instead: the operator can read that, an HTTP caller has no business with it.
    pub(in crate::http) fn run(
        api: &Api,
        command: impl FnOnce(&mut IoLosos) -> anyhow::Result<serde_json::Value>,
    ) -> HttpResponse {
        match api.backend.serialized(command) {
            Ok(v) => HttpResponse::Ok().json(v),
            Err(e) => Self::error_response(&e),
        }
    }

    /// The answer to a command that failed: a typed refusal keeps its words and
    /// its status, anything else is a 500 whose detail goes to the journal.
    pub(in crate::http) fn error_response(error: &anyhow::Error) -> HttpResponse {
        // An agent add-on with no accountable edge: 409 with the gate's
        // reason, which the store pages and the Forum read alike.
        if let Some(closed) = error.downcast_ref::<crate::store::Closed>() {
            return HttpResponse::Conflict().json(serde_json::json!({
                "error": closed.to_string(),
                "reason": closed.reason(),
            }));
        }
        // A bucket or recovery code that is not one. The type is common's,
        // which has the standard library.
        if let Some(why) = error.downcast_ref::<crate::backup::Invalid>() {
            return Self::err(StatusCode::BAD_REQUEST, &why.to_string());
        }
        Self::said(Refusal::new(error).answer())
    }

    /// An answer worked out without the web server, as its response.
    pub(in crate::http) fn said(answer: Answer) -> HttpResponse {
        let status =
            StatusCode::from_u16(answer.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let mut response = HttpResponse::build(status);
        if let Some(secs) = answer.retry_after() {
            response.insert_header((header::RETRY_AFTER, secs));
        }
        response.json(answer.into_body())
    }

    /// A caller sent too many wrong secrets has `wait` to go.
    pub(in crate::http) fn slow_down(wait: std::time::Duration) -> HttpResponse {
        Self::said(Turned::Throttled(Wait::secs(wait)).answer())
    }

    pub(in crate::http) fn not_standalone() -> HttpResponse {
        HttpResponse::Conflict().json(serde_json::json!({
            "error": "this box does not run its own sign-in",
            "standalone": false,
        }))
    }

    /// A command answer as the JSON `run` reports it.
    pub(in crate::http) fn store_value<T: serde::Serialize>(
        value: anyhow::Result<T>,
    ) -> anyhow::Result<serde_json::Value> {
        value.and_then(|v| serde_json::to_value(v).context("encoding the store answer"))
    }
}
