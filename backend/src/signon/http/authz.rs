//! `authz/auth-request`: nginx's question before each request. 200 names
//! the person in `Remote-User`, `Remote-Groups` (comma-separated),
//! `Remote-Name` and `Remote-Email`; 401 asks for a sign-in; 403 is a rule.

use super::super::rules::Decision;
use super::super::service::Service;
use super::Asked;
use actix_web::http::header::HeaderValue;
use actix_web::{web, HttpRequest, HttpResponse};

/// The handler.
pub(super) struct Api;

impl Api {
    /// Answer nginx about the request in `X-Original-URL`.
    pub(super) async fn auth_request(
        req: HttpRequest,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let verdict =
            web::block(move || service.check(asked.token().as_ref(), asked.path(), Asked::now()))
                .await
                .ok();
        let Some(verdict) = verdict else {
            return HttpResponse::ServiceUnavailable().finish();
        };
        match (verdict.decision(), verdict.person()) {
            (Decision::Allow, Some(person)) => HttpResponse::Ok()
                .insert_header(("Remote-User", person.name().as_str()))
                .insert_header(("Remote-Groups", person.groups().join(",")))
                .insert_header(("Remote-Name", Self::header_safe(person.display_name())))
                .insert_header(("Remote-Email", Self::header_safe(verdict.email())))
                .insert_header(("Cache-Control", "no-store"))
                .finish(),
            (Decision::Deny, Some(_)) => HttpResponse::Forbidden().finish(),
            _ => HttpResponse::Unauthorized().finish(),
        }
    }

    /// `text` as a header value, UTF-8 bytes as they are (as Authelia sent
    /// them), with control characters dropped so it cannot break the header.
    #[must_use]
    pub(super) fn header_safe(text: &str) -> HeaderValue {
        let clean: String = text.chars().filter(|c| !c.is_control()).collect();
        HeaderValue::from_bytes(clean.as_bytes()).unwrap_or_else(|_| HeaderValue::from_static(""))
    }
}
