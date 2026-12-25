//! The approval page's rules, and a denial as the device sees it.

use actix_web::http::StatusCode;
use actix_web::test::{call_service, read_body, read_body_json, TestRequest};
use losos_ctl::signon::rules::Level;
use serde_json::Value;
use signon_oauth_common::{Fixture, Someone};
use web::{cookie, device_grant, form, from_box, header};

mod signon_oauth_common;
#[macro_use]
#[path = "signon_oauth_common/web.rs"]
mod web;

#[actix_web::test]
async fn the_page_holds_each_person_to_their_marks() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(
        &dir,
        &[
            Someone::new("ada", &["losos-locked"], Level::OneFactor),
            Someone::new("ben", &["losos-two-factor"], Level::OneFactor),
            Someone::new("cy", &["losos-two-factor"], Level::TwoFactor),
        ],
    );
    let app = app!(box_);
    let page = "/auth/device?user_code=BCDFGHJK";
    let open = |at: usize| {
        from_box(TestRequest::get().uri(page))
            .insert_header(("cookie", cookie(&box_.sessions()[at])))
            .to_request()
    };
    let locked = call_service(&app, open(0)).await;
    assert_eq!(locked.status(), StatusCode::FORBIDDEN);
    let second = call_service(&app, open(1)).await;
    assert_eq!(second.status(), StatusCode::SEE_OTHER);
    assert!(header(&second, "location").ends_with("&step=second"));
    let passed = call_service(&app, open(2)).await;
    assert_eq!(passed.status(), StatusCode::OK);
    let html = String::from_utf8(read_body(passed).await.to_vec()).expect("utf-8");
    assert!(
        html.contains("not waiting for an answer"),
        "an unknown code asks for another"
    );
}

#[actix_web::test]
async fn a_denial_reaches_the_device() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let app = app!(box_);
    let started: Value = read_body_json(
        call_service(
            &app,
            form(
                "/auth/api/oidc/device-authorization",
                &[("client_id", "losos-companion")],
            )
            .to_request(),
        )
        .await,
    )
    .await;
    let user_code = started["user_code"].as_str().expect("code");
    let deny = form(
        "/auth/device",
        &[("user_code", user_code), ("verdict", "deny")],
    )
    .insert_header(("cookie", cookie(&box_.sessions()[0])));
    assert_eq!(
        call_service(&app, deny.to_request()).await.status(),
        StatusCode::OK
    );
    let poll = [
        ("grant_type", device_grant()),
        (
            "device_code",
            started["device_code"].as_str().expect("device"),
        ),
        ("client_id", "losos-companion"),
    ];
    let answer: Value =
        read_body_json(call_service(&app, form("/auth/api/oidc/token", &poll).to_request()).await)
            .await;
    assert_eq!(answer["error"], "access_denied");
    let device_code = started["device_code"].as_str().expect("device");
    let probe = form("/auth/api/oidc/introspection", &[("token", device_code)])
        .insert_header(("authorization", box_.basic()));
    let probe: Value = read_body_json(call_service(&app, probe.to_request()).await).await;
    assert_eq!(probe["active"], false, "a device code is never a token");
    let odd = form(
        "/auth/api/oidc/token",
        &[("grant_type", "password"), ("client_id", "losos-companion")],
    );
    let odd: Value = read_body_json(call_service(&app, odd.to_request()).await).await;
    assert_eq!(odd["error"], "unsupported_grant_type");
    let stranger = form(
        "/auth/api/oidc/device-authorization",
        &[("client_id", "gitlab")],
    );
    assert_eq!(
        call_service(&app, stranger.to_request()).await.status(),
        StatusCode::UNAUTHORIZED
    );
}
