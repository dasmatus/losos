//! Adding a passkey in `losos-login`, then signing in with it alone and
//! using it as the second step after a password.

use actix_web::dev::Service as _;
use actix_web::http::StatusCode;
use actix_web::test::{init_service, TestRequest};
use actix_web::App;
use authenticator::SoftKey;
use calls::{ask, authz_request, call};
use losos_ctl::signon::http::Route;
use serde_json::json;
use signon_common::Eva;

#[path = "signon_common/authenticator.rs"]
mod authenticator;
#[path = "signon_common/calls.rs"]
mod calls;
mod signon_common;

#[actix_web::test]
async fn a_passkey_is_added_then_signs_in_alone_and_as_a_second_step() {
    let dir = tempfile::tempdir().expect("dir");
    let eva = Eva::on(&dir, &[]);
    let app =
        init_service(App::new().configure(|c| Route::register(c, eva.service().clone()))).await;
    let first = json!({ "username": "eva", "password": eva.password() });
    let (_, _, cookie) = call(
        &app,
        ask(TestRequest::post().uri("/auth/api/firstfactor"), "")
            .set_json(&first)
            .to_request(),
    )
    .await;
    let right = json!({ "password": eva.password() });
    call(
        &app,
        ask(
            TestRequest::post().uri("/auth/api/user/session/elevation"),
            &cookie,
        )
        .set_json(&right)
        .to_request(),
    )
    .await;

    let mut key = SoftKey::new();
    let (status, options, _) = call(
        &app,
        ask(
            TestRequest::get().uri("/auth/api/secondfactor/webauthn/credential/register"),
            &cookie,
        )
        .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let made = key.create(&options["data"], "https://box.local");
    let new = json!({ "description": "Laptop", "response": made });
    let (status, _, _) = call(
        &app,
        ask(
            TestRequest::post().uri("/auth/api/secondfactor/webauthn/credential/register"),
            &cookie,
        )
        .set_json(&new)
        .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, listed, _) = call(
        &app,
        ask(TestRequest::get().uri("/auth/api/user/factors"), &cookie).to_request(),
    )
    .await;
    assert_eq!(listed["data"]["passkeys"][0]["label"], "Laptop");
    let id = listed["data"]["passkeys"][0]["id"]
        .as_str()
        .expect("id")
        .to_owned();

    let (_, options, _) = call(
        &app,
        ask(TestRequest::get().uri("/auth/api/firstfactor/passkey"), "").to_request(),
    )
    .await;
    let signed =
        json!({ "response": key.get(&options["data"], "https://box.local"), "targetURL": "/" });
    let (status, _, alone) = call(
        &app,
        ask(TestRequest::post().uri("/auth/api/firstfactor/passkey"), "")
            .set_json(&signed)
            .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        app.call(authz_request(&alone).to_request())
            .await
            .expect("answer")
            .status(),
        StatusCode::OK,
        "a passkey alone is two factors"
    );
    let (status, _, _) = call(
        &app,
        ask(TestRequest::post().uri("/auth/api/firstfactor/passkey"), "")
            .set_json(&signed)
            .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "a challenge is good once");

    let (_, _, again) = call(
        &app,
        ask(TestRequest::post().uri("/auth/api/firstfactor"), "")
            .set_json(&first)
            .to_request(),
    )
    .await;
    assert_eq!(
        app.call(authz_request(&again).to_request())
            .await
            .expect("answer")
            .status(),
        StatusCode::UNAUTHORIZED
    );
    let (_, options, _) = call(
        &app,
        ask(
            TestRequest::get().uri("/auth/api/secondfactor/webauthn"),
            &again,
        )
        .to_request(),
    )
    .await;
    let second = json!({ "response": key.get(&options["data"], "https://box.local") });
    let (status, _, _) = call(
        &app,
        ask(
            TestRequest::post().uri("/auth/api/secondfactor/webauthn"),
            &again,
        )
        .set_json(&second)
        .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        app.call(authz_request(&again).to_request())
            .await
            .expect("answer")
            .status(),
        StatusCode::OK
    );

    let foreign = ask(
        TestRequest::post().uri("/auth/api/user/session/elevation"),
        &again,
    )
    .insert_header(("sec-fetch-site", "cross-site"))
    .set_json(&right);
    assert_eq!(
        call(&app, foreign.to_request()).await.0,
        StatusCode::BAD_REQUEST
    );
    call(
        &app,
        ask(
            TestRequest::post().uri("/auth/api/user/session/elevation"),
            &again,
        )
        .set_json(&right)
        .to_request(),
    )
    .await;
    let path = format!("/auth/api/secondfactor/webauthn/credential/{id}");
    let (status, _, _) = call(
        &app,
        ask(TestRequest::delete().uri(&path), &again).to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, listed, _) = call(
        &app,
        ask(TestRequest::get().uri("/auth/api/user/factors"), &again).to_request(),
    )
    .await;
    assert_eq!(listed["data"]["passkeys"], json!([]));
}
