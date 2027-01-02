//! `POST /api/edge/approval`: the box tells the gateway it joined who is at
//! the page, so that an admin signs in there with the passkey they have here
//! (`losos_sign_in_core::approval`). The answer is the gateway's own address
//! with the approval behind its `#`, which no server sees.

use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_sign_in_core::approval::Approval;
use losos_sign_in_core::token::Token;
use serde::Deserialize;

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;

/// The approval for the gateway.
pub(in crate::http) struct EdgeApproval;

#[derive(Deserialize)]
struct Asked {
    /// The gateway's token for this one sign-in.
    ask: String,
}

impl EdgeApproval {
    pub(in crate::http) async fn post(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/edge/approval", true, |who| {
            let person = who.person().map(|person| person.name().as_str());
            Self::answer(&api, &req, person, &body).unwrap_or_else(|refused| *refused)
        })
        .await
    }

    fn answer(
        api: &Api,
        req: &HttpRequest,
        person: Option<&str>,
        body: &[u8],
    ) -> Result<HttpResponse, Box<HttpResponse>> {
        let asked: Option<Asked> = serde_json::from_slice(body).ok();
        let ask = asked
            .and_then(|asked| Token::parse(&asked.ask))
            .ok_or_else(|| Reply::err(StatusCode::BAD_REQUEST, "no gateway asked this"))?;
        let gateway = api
            .backend
            .managed_by()
            .ok_or_else(|| Self::closed("notJoined", "this box joined no edge gateway"))?;
        let cookies = req
            .headers()
            .get("cookie")
            .and_then(|sent| sent.to_str().ok());
        // A tool or an app with a token of the person's is not the person.
        let sure = |name: &&str| {
            api.companion
                .signed_in_twice(name, cookies.unwrap_or_default())
        };
        let account = person.filter(sure).ok_or_else(|| {
            Self::closed(
                "secondStep",
                "sign in with a passkey or a second step first",
            )
        })?;
        let approval = Self::secret()
            .and_then(|secret| Approval::sign(&secret, &ask, account))
            .ok_or_else(|| Self::closed("notJoined", "this box has no token of the gateway"))?;
        Ok(HttpResponse::Ok().json(serde_json::json!({
            "url": Self::back(&gateway, &ask, account, &approval),
        })))
    }

    fn closed(code: &str, message: &str) -> HttpResponse {
        HttpResponse::Conflict().json(serde_json::json!({ "error": message, "code": code }))
    }

    /// What this box enrolled with its gateway by.
    fn secret() -> Option<String> {
        let file = std::env::var("LOSOS_PROXY_TOKEN_FILE").ok()?;
        std::fs::read_to_string(file).ok()
    }

    /// The gateway's page, with the approval. An account's name has only
    /// letters, digits and `-_.`, so nothing here needs escaping but the dot.
    fn back(gateway: &str, ask: &Token, account: &str, approval: &str) -> String {
        let gateway = gateway.trim_end_matches('/');
        let ask = ask.expose();
        format!("{gateway}/manage/#box/{ask}/{approval}/{account}")
    }
}

#[cfg(test)]
mod tests;
