//! An error from a command as the answer the page reads: a typed
//! refusal keeps its words and its status.

use crate::http::reply::Reply;
use actix_web::http::StatusCode;
use actix_web::HttpResponse;

/// A failed command's error, to be answered.
#[derive(losos_fields::Fields)]
#[fields(names(value), get, new)]
pub(super) struct Refusal<'a>(&'a anyhow::Error);

impl Refusal<'_> {
    /// The answer: the first refusal that names this error, else a 500
    /// whose detail goes to the journal.
    pub(super) fn response(&self) -> HttpResponse {
        let error = self.0;
        if let Some(answer) = self
            .typed()
            .or_else(|| self.plain())
            .or_else(|| self.waits())
            .or_else(|| self.edge())
        {
            return answer;
        }
        // A second owner, or the first one again after the grace window:
        // the sentence, as a 409 the wizard already knows how to show.
        if let Some(why) = error.downcast_ref::<crate::setup::AlreadyClaimed>() {
            tracing::warn!("claim refused: the box already has an owner");
            return Reply::err(StatusCode::CONFLICT, &why.to_string());
        }
        tracing::error!(error = ?error, "admin API command failed");
        Reply::err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "command failed; see the lososd journal",
        )
    }

    /// The refusals of one module each: people, market, the store.
    fn typed(&self) -> Option<HttpResponse> {
        let error = self.0;
        // A market answer the owner can act on keeps its words; it is the
        // registrar's own sentence, vetted by `market::classify`.
        // A change to the people the Users pane cannot make: who and why.
        if let Some(refused) = error.downcast_ref::<crate::people::Refused>() {
            return Some(Reply::err(
                StatusCode::from_u16(refused.status()).unwrap_or(StatusCode::CONFLICT),
                &refused.to_string(),
            ));
        }
        if let Some(refused) = error.downcast_ref::<crate::schizo::Refused>() {
            return Some(Reply::err(
                StatusCode::from_u16(refused.status()).unwrap_or(StatusCode::BAD_REQUEST),
                &refused.to_string(),
            ));
        }
        if let Some(refused) = error.downcast_ref::<crate::moderation::Refused>() {
            return Some(Reply::err(
                StatusCode::from_u16(refused.status()).unwrap_or(StatusCode::BAD_REQUEST),
                refused.message(),
            ));
        }
        if let Some(refused) = error.downcast_ref::<crate::market::Refused>() {
            return Some(Reply::err(
                StatusCode::from_u16(refused.status()).unwrap_or(StatusCode::BAD_REQUEST),
                refused.message(),
            ));
        }
        // An agent add-on with no accountable edge: 409 with the gate's reason,
        // which the store pages and the Forum read alike.
        if let Some(closed) = error.downcast_ref::<crate::store::Closed>() {
            return Some(
                HttpResponse::build(StatusCode::CONFLICT).json(serde_json::json!({
                    "error": closed.to_string(),
                    "reason": closed.reason(),
                })),
            );
        }
        // Store requests the caller can fix, and ids/tokens that are not here.
        if let Some(why) = error
            .downcast_ref::<crate::store::Forbidden>()
            .map(ToString::to_string)
        {
            return Some(Reply::err(StatusCode::FORBIDDEN, &why));
        }
        if let Some(why) = error
            .downcast_ref::<crate::store::Invalid>()
            .map(ToString::to_string)
        {
            return Some(Reply::err(StatusCode::BAD_REQUEST, &why));
        }
        if let Some(why) = error
            .downcast_ref::<crate::store::Missing>()
            .map(ToString::to_string)
        {
            return Some(Reply::err(StatusCode::NOT_FOUND, &why));
        }
        None
    }

    /// Sentences the owner can act on, as 400s and 409s.
    fn plain(&self) -> Option<HttpResponse> {
        let error = self.0;
        // Sentences the owner can act on, as 400s: an apply the option document
        // turned down (the pane puts it beside the field), a look request that is
        // not one, an install with a bad name or a chart the box will not run, a
        // bucket or recovery code that is not one.
        if let Some(why) = error
            .downcast_ref::<crate::options::Rejected>()
            .map(ToString::to_string)
            .or_else(|| {
                error
                    .downcast_ref::<crate::apps::Invalid>()
                    .map(ToString::to_string)
            })
            .or_else(|| {
                error
                    .downcast_ref::<crate::add_disk::Invalid>()
                    .map(ToString::to_string)
            })
            .or_else(|| {
                error
                    .downcast_ref::<crate::pins::Invalid>()
                    .map(ToString::to_string)
            })
            .or_else(|| {
                error
                    .downcast_ref::<losos_documents_core::user_apps::Invalid>()
                    .map(ToString::to_string)
            })
            .or_else(|| {
                error
                    .downcast_ref::<crate::backup::Invalid>()
                    .map(ToString::to_string)
            })
            .or_else(|| {
                error
                    .downcast_ref::<crate::people::BadDetails>()
                    .map(ToString::to_string)
            })
        {
            return Some(Reply::err(StatusCode::BAD_REQUEST, &why));
        }
        // Things that cannot happen right now, as 409s: an install while the
        // shared side is locked or a job still runs, a backup, restore or erase
        // that would collide with one running.
        if let Some(why) = error
            .downcast_ref::<crate::apps::Conflict>()
            .map(ToString::to_string)
            .or_else(|| {
                error
                    .downcast_ref::<crate::backup::Busy>()
                    .map(ToString::to_string)
            })
        {
            return Some(Reply::err(StatusCode::CONFLICT, &why));
        }
        None
    }

    /// Not now: something still starting, or a sign-in to wait out.
    fn waits(&self) -> Option<HttpResponse> {
        let error = self.0;
        // Something the request needs is still starting (LosOS Cloud, LosOS
        // Git). 503 with the reason and a Retry-After, so the page waits and
        // says why, instead of an opaque 500.
        if let Some(refused) = error.downcast_ref::<crate::setup::NotReady>() {
            let why = refused.why();
            tracing::info!(reason = why.as_str(), "refused: not ready yet");
            return Some(
                HttpResponse::build(StatusCode::SERVICE_UNAVAILABLE)
                    .insert_header(("Retry-After", "10"))
                    .json(serde_json::json!({ "error": why, "ready": false, "waitingFor": why })),
            );
        }
        // A password sign-in that LosOS Cloud turned down: 401, which the
        // dialog shows as "try again" and the caller counts as a failure for
        // the per-address throttle, exactly like a wrong token.
        if let Some(why) = error.downcast_ref::<crate::signin::WrongPassword>() {
            tracing::info!("sign-in refused: wrong password");
            return Some(Reply::err(StatusCode::UNAUTHORIZED, &why.to_string()));
        }
        // Too many wrong passwords from this address; the page says "wait"
        // rather than "wrong".
        if let Some(why) = error.downcast_ref::<crate::signin::Throttled>() {
            tracing::warn!("password refused: this address is waiting out its wrong guesses");
            let mut resp = Reply::err(StatusCode::TOO_MANY_REQUESTS, &why.to_string());
            resp.headers_mut().insert(
                actix_web::http::header::RETRY_AFTER,
                "30".parse().expect("digits"),
            );
            return Some(resp);
        }
        None
    }
}
