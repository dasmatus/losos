//! The answers every route shares: a command's result, or why not.

use crate::http::Api;
use crate::io_backend::IoLosos;
use actix_web::HttpResponse;
use anyhow::Context;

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
        crate::http::refusal::Refusal::new(error).response()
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
