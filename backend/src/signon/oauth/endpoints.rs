//! The handlers of the four endpoints: what each reads from the form and
//! how its answer is written.

use super::clients::GrantType;
use super::http::{Fields, OauthRoute};
use super::problem::Problem;
use super::{Issued, Oauth};
use crate::signon::http::Asked;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::{json, Value};

impl OauthRoute {
    pub(super) async fn device_authorization(
        req: HttpRequest,
        form: web::Form<Fields>,
        oauth: web::Data<Oauth>,
    ) -> HttpResponse {
        let Some(host) = Self::host(&req) else {
            return Self::problem(Problem::InvalidRequest);
        };
        let fields = form.into_inner();
        let client = fields.client_id().clone().unwrap_or_default();
        let at = host.clone();
        let started = Self::run(move || {
            oauth.authorize(&client, fields.scope().as_deref(), &at, Asked::now())
        })
        .await;
        match started {
            Ok(started) => {
                let page = format!("https://{host}/auth/device");
                Self::json(
                    200,
                    &json!({
                        "device_code": started.device_code(),
                        "user_code": started.user_code(),
                        "verification_uri": page,
                        "verification_uri_complete": format!("{page}?user_code={}", started.user_code()),
                        "expires_in": started.expires_in(),
                        "interval": started.interval(),
                    }),
                )
            }
            Err(problem) => Self::problem(problem),
        }
    }

    fn issued(issued: &Issued) -> HttpResponse {
        let mut body = json!({
            "access_token": issued.access_token(),
            "token_type": "bearer",
            "expires_in": issued.expires_in(),
            "scope": issued.scope(),
        });
        if let (Some(refresh), Some(map)) = (issued.refresh_token().clone(), body.as_object_mut()) {
            map.insert("refresh_token".to_owned(), Value::String(refresh));
        }
        Self::json(200, &body)
    }

    pub(super) async fn token(
        req: HttpRequest,
        form: web::Form<Fields>,
        oauth: web::Data<Oauth>,
    ) -> HttpResponse {
        let host = Self::host(&req).unwrap_or_default();
        let fields = form.into_inner();
        let client = fields.client_id().clone().unwrap_or_default();
        let grant = fields.grant_type().as_deref().and_then(GrantType::parse);
        let shown = match grant {
            Some(GrantType::DeviceCode) => fields.device_code().clone(),
            Some(GrantType::RefreshToken) => fields.refresh_token().clone(),
            Some(GrantType::Exchange) => fields.subject_token().clone(),
            None => None,
        };
        let answer = match (grant, shown) {
            (Some(GrantType::DeviceCode), Some(code)) => {
                Self::run(move || oauth.poll(&client, &code, Asked::now())).await
            }
            (Some(GrantType::RefreshToken), Some(token)) => {
                Self::run(move || oauth.refresh(&client, &token, Asked::now())).await
            }
            (Some(GrantType::Exchange), Some(token)) => {
                Self::run(move || oauth.exchange(&client, &token, &host, Asked::now())).await
            }
            (Some(_), None) => Err(Problem::InvalidRequest),
            (None, _) => Err(Problem::UnsupportedGrantType),
        };
        answer.map_or_else(Self::problem, |issued| Self::issued(&issued))
    }

    pub(super) async fn revocation(
        form: web::Form<Fields>,
        oauth: web::Data<Oauth>,
    ) -> HttpResponse {
        let fields = form.into_inner();
        let (Some(client), Some(token)) = (fields.client_id().clone(), fields.token().clone())
        else {
            return Self::problem(Problem::InvalidRequest);
        };
        match Self::run(move || oauth.revoke(&client, &token)).await {
            Ok(()) => Self::json(200, &json!({})),
            Err(problem) => Self::problem(problem),
        }
    }

    pub(super) async fn introspection(
        req: HttpRequest,
        form: web::Form<Fields>,
        oauth: web::Data<Oauth>,
    ) -> HttpResponse {
        let header = req
            .headers()
            .get(actix_web::http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let host = Self::host(&req).unwrap_or_default();
        let token = form.into_inner().token().clone().unwrap_or_default();
        let answer =
            Self::run(move || oauth.introspect(header.as_deref(), &token, &host, Asked::now()))
                .await;
        match answer {
            Ok(body) => Self::json(200, &body),
            Err(problem) => Self::problem(problem),
        }
    }
}
