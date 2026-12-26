//! Making and revoking access tokens.

use crate::http::access::view::AccessView;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

#[derive(serde::Deserialize, losos_fields::Fields)]
#[fields(build)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in crate::http) struct NewToken {
    name: String,
    fingerprint: String,
    scope: losos_access::Scope,
    expires_in_days: Option<u32>,
}

/// Making and revoking access tokens.
pub(in crate::http) struct AccessTokens;

impl AccessTokens {
    fn token_error(error: losos_access::TokenError) -> HttpResponse {
        use losos_access::TokenError;
        match error {
            TokenError::Invalid(why) => Reply::err(StatusCode::BAD_REQUEST, &why),
            TokenError::Full => Reply::err(StatusCode::CONFLICT, &TokenError::Full.to_string()),
            TokenError::NotFound => {
                Reply::err(StatusCode::NOT_FOUND, &TokenError::NotFound.to_string())
            }
            error @ TokenError::Io { .. } => Reply::error_response(&anyhow::Error::new(error)),
        }
    }

    /// `POST /api/access/tokens`: make a token; the answer is the only time
    /// the token itself leaves the box.
    pub(in crate::http) async fn post_access_token(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(
            &api,
            &req,
            "/api/access/tokens",
            true,
            |who| {
                let ready = match AccessView::access_ready(&api) {
                    Ok(r) => r,
                    Err(why) => return AccessView::access_off(why),
                };
                let new: NewToken = match serde_json::from_slice(&body) {
                    Ok(n) => n,
                    Err(_) => {
                        return Reply::err(
                            StatusCode::BAD_REQUEST,
                            r#"body must be JSON: {"name", "fingerprint", "scope": "read"|"full", "expiresInDays": number|null}"#,
                        )
                    }
                };
                let made = losos_access::NewToken::build()
                    .name(&new.name)
                    .fingerprint(&new.fingerprint)
                    .scope(new.scope)
                    .expires_in_days(new.expires_in_days)
                    // The token acts as whoever made it.
                    .owner(who.person().map(|p| p.name().as_str()))
                    .done();
                match ready
                    .tokens()
                    .create(ready.ring(), &made, losos_access::now_secs())
                {
                    Ok((token, record)) => HttpResponse::Ok()
                        .json(serde_json::json!({ "token": token, "record": record })),
                    Err(e) => Self::token_error(e),
                }
            },
        ).await
    }

    /// `POST /api/access/tokens/revoke`: `{"id"}`.
    pub(in crate::http) async fn post_access_revoke(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/access/tokens/revoke", true, |who| {
            let ready = match AccessView::access_ready(&api) {
                Ok(r) => r,
                Err(why) => return AccessView::access_off(why),
            };
            let id = serde_json::from_slice::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("id").and_then(|i| i.as_str()).map(str::to_string));
            let Some(id) = id else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"id": "..."}"#,
                );
            };
            // A person revokes their own tokens; an administrator anyone's.
            if !who.is_admin() {
                let me = who.person().map(|p| p.name().clone());
                let theirs = ready
                    .tokens()
                    .list()
                    .is_ok_and(|all| all.iter().any(|t| *t.id() == id && *t.owner() == me));
                if !theirs {
                    return Self::token_error(losos_access::TokenError::NotFound);
                }
            }
            match ready.tokens().revoke(&id) {
                Ok(()) => HttpResponse::Ok().json(serde_json::json!({ "revoked": true })),
                Err(e) => Self::token_error(e),
            }
        })
        .await
    }
}
