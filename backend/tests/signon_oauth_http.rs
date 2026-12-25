//! The device code flow over HTTP, as the terminal sends it and as a
//! person answers it on `/auth/device`.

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
#[path = "signon_oauth_common/session.rs"]
mod session;

#[actix_web::test]
async fn the_terminal_signs_in_refreshes_and_signs_out() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let app = app!(box_);
    let scope = "openid profile offline_access";
    let asked = form(
        "/auth/api/oidc/device-authorization",
        &[("client_id", "losos-tui"), ("scope", scope)],
    );
    let started = call_service(&app, asked.to_request()).await;
    assert_eq!(started.status(), StatusCode::OK);
    let code: Value = read_body_json(started).await;
    let user_code = code["user_code"].as_str().expect("user code").to_owned();
    let device_code = code["device_code"]
        .as_str()
        .expect("device code")
        .to_owned();
    assert_eq!(code["verification_uri"], "https://box.local/auth/device");
    assert_eq!(
        code["verification_uri_complete"],
        format!("https://box.local/auth/device?user_code={user_code}")
    );
    assert_eq!(
        (code["interval"].as_u64(), code["expires_in"].as_u64()),
        (Some(5), Some(600))
    );

    let poll = [
        ("grant_type", device_grant()),
        ("device_code", device_code.as_str()),
        ("client_id", "losos-tui"),
    ];
    for want in ["authorization_pending", "slow_down"] {
        let r = call_service(&app, form("/auth/api/oidc/token", &poll).to_request()).await;
        assert_eq!(r.status(), StatusCode::BAD_REQUEST);
        let body: Value = read_body_json(r).await;
        assert_eq!(body["error"], want);
    }

    let page = format!("/auth/device?user_code={user_code}");
    let away = call_service(&app, from_box(TestRequest::get().uri(&page)).to_request()).await;
    assert_eq!(away.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        header(&away, "location"),
        format!("/auth/?rd=%2Fauth%2Fdevice%3Fuser_code%3D{user_code}")
    );

    let session = cookie(&box_.sessions()[0]);
    let shown = call_service(
        &app,
        from_box(TestRequest::get().uri(&page))
            .insert_header(("cookie", session.as_str()))
            .to_request(),
    )
    .await;
    assert_eq!(shown.status(), StatusCode::OK);
    assert!(header(&shown, "content-security-policy").contains("form-action 'self'"));
    let html = String::from_utf8(read_body(shown).await.to_vec()).expect("utf-8");
    assert!(
        html.contains("LosOS terminal")
            && html.contains(&format!("{}-{}", &user_code[..4], &user_code[4..]))
    );

    let choice = [("user_code", user_code.as_str()), ("verdict", "approve")];
    let foreign = form("/auth/device", &choice)
        .insert_header(("cookie", session.as_str()))
        .insert_header(("sec-fetch-site", "cross-site"));
    assert_eq!(
        call_service(&app, foreign.to_request()).await.status(),
        StatusCode::FORBIDDEN
    );
    let mine = form("/auth/device", &choice)
        .insert_header(("cookie", session.as_str()))
        .insert_header(("sec-fetch-site", "same-origin"));
    let done = call_service(&app, mine.to_request()).await;
    assert_eq!(done.status(), StatusCode::OK);
    assert!(String::from_utf8(read_body(done).await.to_vec())
        .expect("utf-8")
        .contains("Access allowed"));

    let granted = call_service(&app, form("/auth/api/oidc/token", &poll).to_request()).await;
    assert_eq!(granted.status(), StatusCode::OK);
    assert_eq!(header(&granted, "cache-control"), "no-store");
    let tokens: Value = read_body_json(granted).await;
    assert_eq!(
        (tokens["token_type"].as_str(), tokens["expires_in"].as_u64()),
        (Some("bearer"), Some(3600))
    );
    let access = tokens["access_token"].as_str().expect("access").to_owned();
    let refresh = tokens["refresh_token"]
        .as_str()
        .expect("refresh")
        .to_owned();
    assert!(access.starts_with("losos_at_") && refresh.starts_with("losos_rt_"));

    let inspect = |token: &str| {
        form(
            "/auth/api/oidc/introspection",
            &[("token", token), ("token_type_hint", "access_token")],
        )
        .insert_header(("x-forwarded-host", "box.local"))
    };
    let nobody = call_service(&app, inspect(&access).to_request()).await;
    assert_eq!(nobody.status(), StatusCode::UNAUTHORIZED);
    assert!(header(&nobody, "www-authenticate").starts_with("Basic"));
    let answer = call_service(
        &app,
        inspect(&access)
            .insert_header(("authorization", box_.basic()))
            .to_request(),
    )
    .await;
    let answer: Value = read_body_json(answer).await;
    assert_eq!(
        (
            answer["active"].as_bool(),
            answer["client_id"].as_str(),
            answer["username"].as_str()
        ),
        (Some(true), Some("losos-tui"), Some("eva"))
    );

    let again = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh.as_str()),
        ("client_id", "losos-tui"),
    ];
    let renewed: Value =
        read_body_json(call_service(&app, form("/auth/api/oidc/token", &again).to_request()).await)
            .await;
    let next = renewed["refresh_token"]
        .as_str()
        .expect("rotated")
        .to_owned();
    assert_ne!(next, refresh);
    for (token, hint) in [
        (next.as_str(), "refresh_token"),
        (
            renewed["access_token"].as_str().expect("access"),
            "access_token",
        ),
    ] {
        let revoke = form(
            "/auth/api/oidc/revocation",
            &[
                ("token", token),
                ("token_type_hint", hint),
                ("client_id", "losos-tui"),
            ],
        );
        assert_eq!(
            call_service(&app, revoke.to_request()).await.status(),
            StatusCode::OK
        );
    }
    let last = [
        ("grant_type", "refresh_token"),
        ("refresh_token", next.as_str()),
        ("client_id", "losos-tui"),
    ];
    let refused: Value =
        read_body_json(call_service(&app, form("/auth/api/oidc/token", &last).to_request()).await)
            .await;
    assert_eq!(refused["error"], "invalid_grant");
}
