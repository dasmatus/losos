//! Answers for a request the mode refuses.

use actix_web::http::StatusCode;
use actix_web::HttpResponse;
use serde_json::Value;

use super::{err, No};
use crate::super_duper_secure::{ChatRef, Error};

impl Error {
    /// 400 for a refused request, 502 for SimpleX's own trouble.
    pub(super) fn answer(&self) -> HttpResponse {
        let status = match self {
            Error::Invalid(_) => StatusCode::BAD_REQUEST,
            _ => StatusCode::BAD_GATEWAY,
        };
        err(status, &self.to_string())
    }
}

/// Refusals of a request that never reaches SimpleX.
pub(super) struct Refusal;

impl Refusal {
    /// 400 with `msg`.
    pub(super) fn bad(msg: &str) -> No {
        Box::new(err(StatusCode::BAD_REQUEST, msg))
    }

    /// `kind` (`contact` or `group`) and `id` to a conversation.
    pub(super) fn chat(kind: Option<&str>, id: Option<i64>) -> Result<ChatRef, No> {
        let kind = kind.ok_or_else(|| Refusal::bad("kind must be contact or group"))?;
        let id = id.ok_or_else(|| Refusal::bad("id must be an integer"))?;
        ChatRef::from_kind(kind, id).map_err(|e| Box::new(e.answer()))
    }

    /// The JSON object in `bytes`, or 400 naming `shape`.
    pub(super) fn object(bytes: &[u8], shape: &str) -> Result<Value, No> {
        let doc = serde_json::from_slice::<Value>(bytes)
            .ok()
            .filter(Value::is_object);
        doc.ok_or_else(|| Refusal::bad(&format!("body must be JSON: {shape}")))
    }
}
