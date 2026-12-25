//! What the sockets answer with, and blocking work off their threads.

use actix_web::http::StatusCode;
use actix_web::{web, HttpResponse};
use losos_ci_core::page::Denied;
use serde_json::{json, Value};

/// What a page asked for, or why it does not get it.
pub(super) type Asked<T = Value> = anyhow::Result<Result<T, Denied>>;

/// Makes the answers.
pub(super) struct Answer;

impl Answer {
    pub(super) fn say(status: StatusCode, message: &str) -> HttpResponse {
        HttpResponse::build(status).json(json!({ "error": message }))
    }

    pub(super) fn failed(error: &anyhow::Error) -> HttpResponse {
        tracing::warn!(target: "ci", "{error:#}");
        Self::say(StatusCode::INTERNAL_SERVER_ERROR, &format!("{error:#}"))
    }

    pub(super) fn denied(why: Denied) -> HttpResponse {
        let status = StatusCode::from_u16(why.status()).unwrap_or(StatusCode::FORBIDDEN);
        Self::say(status, why.message())
    }

    pub(super) fn json(done: anyhow::Result<Value>) -> HttpResponse {
        Self::asked(done.map(Ok))
    }

    pub(super) fn asked(asked: Asked) -> HttpResponse {
        match asked {
            Ok(Ok(value)) => HttpResponse::Ok().json(value),
            Ok(Err(why)) => Self::denied(why),
            Err(error) => Self::failed(&error),
        }
    }

    /// Runs `work` off the server's threads.
    pub(super) async fn blocking<T: Send + 'static>(
        work: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
    ) -> anyhow::Result<T> {
        let done = web::block(work).await;
        done.map_err(|busy| anyhow::anyhow!("{busy}"))?
    }
}
