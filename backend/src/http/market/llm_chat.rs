//! One request to a rented model.

use crate::http::asked::Asked;
use crate::http::guard::Guard;
use crate::http::identity::Identity;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// One request to a rented model.
pub(in crate::http) struct ModelChat;

impl ModelChat {
    /// The chat body as the page sends it, or `None` when a field is missing or
    /// of the wrong kind. The limits are checked by `ChatAsk::validate`.
    pub(in crate::http) fn chat_ask(doc: &serde_json::Value) -> Option<crate::market::ChatAsk> {
        let messages = doc
            .get("messages")?
            .as_array()?
            .iter()
            .map(|m| {
                Some((
                    Asked::field_str(m, "role")?,
                    Asked::field_str(m, "content")?,
                ))
            })
            .collect::<Option<Vec<_>>>()?;
        let number = |key: &str| match doc.get(key) {
            None | Some(serde_json::Value::Null) => Some(None),
            Some(v) => v.as_f64().map(Some),
        };
        let stop = match doc.get("stop") {
            None | Some(serde_json::Value::Null) => Vec::new(),
            Some(serde_json::Value::String(s)) => vec![s.clone()],
            Some(serde_json::Value::Array(a)) => a
                .iter()
                .map(|s| s.as_str().map(str::to_string))
                .collect::<Option<Vec<_>>>()?,
            Some(_) => return None,
        };
        let max_tokens = match doc.get("maxTokens") {
            None | Some(serde_json::Value::Null) => None,
            Some(v) => Some(v.as_u64()?),
        };
        Some(
            crate::market::ChatAsk::build()
                .meter(Asked::field_str(doc, "meter")?)
                .messages(messages)
                .max_tokens(max_tokens)
                .temperature(number("temperature")?)
                .top_p(number("topP")?)
                .stop(stop)
                .done(),
        )
    }

    /// `POST /api/market/llm/chat`: one request to a running model, billed on
    /// its meter: `{meter, messages: [{role, content}], maxTokens?,
    /// temperature?, topP?, stop?}`.
    // An answer can take a quarter of an hour, so this runs off the HTTP worker
    // and without the state lock every other command takes: it touches no
    // state of the box, and holding the lock would stall the whole API while a
    // model thinks. The audit record is written when the answer is back.
    pub(in crate::http) async fn post_market_llm_chat(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let route = "/api/market/llm/chat";
        if crate::ai::disable() {
            return Guard::guarded(&api, &req, route, false, || {
                Reply::err(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "AI is off. Turn the master switch off under Settings → AI.",
                )
            })
            .await;
        }
        let mut who: Option<String> = None;
        let gate = Guard::guarded_as(&api, &req, route, false, |p| {
            who = Some(p.audit_name().to_string());
            HttpResponse::Ok().finish()
        })
        .await;
        let Some(who) = who else {
            return gate;
        };
        let remote = Identity::remote_addr(&req);
        let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
        let resp = match Self::chat_ask(&doc) {
            None => Reply::err(
                StatusCode::BAD_REQUEST,
                "the request body is missing a required field",
            ),
            Some(ask) => {
                let worker = api.clone();
                let answer = web::block(move || {
                    let mut backend = worker.backend.clone();
                    crate::losos::cmd_market_op(&mut backend, &crate::market::Op::LlmChat(ask))
                })
                .await;
                match answer {
                    Ok(Ok(v)) => HttpResponse::Ok().json(v),
                    Ok(Err(e)) => Reply::error_response(&e),
                    Err(e) => {
                        tracing::error!(error = %e, "the model request did not finish");
                        Reply::err(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
                    }
                }
            }
        };
        let status = resp.status();
        let outcome = if status.is_success() {
            "ok"
        } else if status.is_client_error() {
            "rejected"
        } else {
            "error"
        };
        api.audit.record_as(route, outcome, &remote, Some(&who));
        resp
    }
}
