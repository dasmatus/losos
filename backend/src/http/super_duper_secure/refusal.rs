//! Answers for a request the mode refuses.

use crate::http::reply::Reply;
use actix_web::http::StatusCode;
use actix_web::HttpResponse;

use super::No;
use crate::super_duper_secure::{ChatRef, Error};

/// Answers to a request that `SimpleX` never sees, or that it fails.
pub(super) struct Refusal;

impl Refusal {
    /// 400 for a refused request, 502 for `SimpleX`'s own trouble.
    pub(super) fn of(why: &Error) -> HttpResponse {
        let status = match why {
            Error::Invalid(_) => StatusCode::BAD_REQUEST,
            _ => StatusCode::BAD_GATEWAY,
        };
        Reply::err(status, &why.to_string())
    }

    /// 400 with `msg`.
    pub(super) fn bad(msg: &str) -> HttpResponse {
        Reply::err(StatusCode::BAD_REQUEST, msg)
    }

    /// `kind` (`contact` or `group`) and `id` to a conversation.
    pub(super) fn chat(kind: Option<&str>, id: Option<i64>) -> Result<ChatRef, No> {
        let kind = kind.ok_or_else(|| Refusal::bad("kind must be contact or group"))?;
        let id = id.ok_or_else(|| Refusal::bad("id must be an integer"))?;
        ChatRef::from_kind(kind, id).map_err(|e| Box::new(Refusal::of(&e)))
    }
}
