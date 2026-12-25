//! Making and listing access tokens.

use super::super::AppState;
use super::{gated, plain, token_error, NewToken};
use crate::action::Action;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::Json;

/// Making and listing access tokens.
pub(crate) struct Tokens;

impl Tokens {
    /// `POST /operator/tokens`: `{name, fingerprint, scope, expiresInDays}` to
    /// `{token, record}`, as the box's `/api/access/tokens`.
    pub(crate) async fn create_token(
        State(st): State<AppState>,
        headers: HeaderMap,
        body: Bytes,
    ) -> Response {
        let req: NewToken = match serde_json::from_slice(&body) {
            Ok(r) => r,
            Err(e) => {
                return plain(
                    400,
                    format!("expected {{name, fingerprint, scope, expiresInDays}}: {e}"),
                )
            }
        };
        gated(&st, &headers, "token create", |op, login| {
            let new = losos_access::NewToken::build()
                .name(&req.name)
                .fingerprint(&req.fingerprint)
                .scope(req.scope)
                .expires_in_days(req.expires_in_days)
                .owner(None)
                .done();
            match op
                .tokens()
                .create(op.ring(), &new, losos_access::now_secs())
            {
                Ok((token, record)) => {
                    tracing::info!(
                        target: Action::Authenticate.target(),
                        "terminal token {} ({}) made by {login}",
                        record.id(), record.name()
                    );
                    Json(serde_json::json!({ "token": token, "record": record })).into_response()
                }
                Err(e) => token_error(e),
            }
        })
        .await
    }

    /// `POST /operator/tokens/list`: `{tokens, keys, hostKey}`, no hashes. A
    /// POST so the GitHub token never sits in a GET a proxy might log.
    pub(crate) async fn list_tokens(State(st): State<AppState>, headers: HeaderMap) -> Response {
        gated(&st, &headers, "token list", |op, _| {
            match op.tokens().list() {
                Ok(tokens) => Json(serde_json::json!({
                    "hostKey": { "fingerprint": op.host().fingerprint() },
                    "keys": op.ring().keys().iter().map(|k| serde_json::json!({
                        "fingerprint": k.fingerprint(),
                        "userIds": k.user_ids(),
                        "created": k.created(),
                    })).collect::<Vec<_>>(),
                    "tokens": tokens,
                }))
                .into_response(),
                Err(e) => token_error(e),
            }
        })
        .await
    }
}
