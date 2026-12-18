//! What the second-factor suites share: a request as nginx forwards it
//! from a page of `box.local`, and its answer read as JSON.

use actix_web::dev::ServiceResponse;
use actix_web::http::StatusCode;
use actix_web::test::{call_service, read_body_json, TestRequest};
use serde_json::Value;

/// A request as nginx forwards it from a page on `box.local`.
pub(crate) fn ask(req: TestRequest, cookie: &str) -> TestRequest {
    req.insert_header(("host", "box.local"))
        .insert_header(("x-forwarded-for", "192.0.2.7"))
        .insert_header(("cookie", cookie))
}

pub(crate) fn cookie_of(r: &ServiceResponse) -> String {
    let set = r
        .headers()
        .get("set-cookie")
        .map(|v| v.to_str().unwrap_or_default())
        .unwrap_or_default();
    set.split(';').next().unwrap_or_default().to_owned()
}

pub(crate) async fn call<S, Req>(app: &S, req: Req) -> (StatusCode, Value, String)
where
    S: actix_web::dev::Service<Req, Response = ServiceResponse, Error = actix_web::Error>,
{
    let answer = call_service(app, req).await;
    let (status, cookie) = (answer.status(), cookie_of(&answer));
    let body: Value = read_body_json(answer).await;
    (status, body, cookie)
}

pub(crate) fn authz_request(cookie: &str) -> TestRequest {
    ask(
        TestRequest::get().uri("/auth/api/authz/auth-request"),
        cookie,
    )
    .insert_header(("x-original-url", "https://box.local/cloud/"))
}
