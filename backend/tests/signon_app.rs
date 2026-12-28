//! Adding an authenticator app in `losos-login` behind the password typed
//! again, then the second step it asks for at the next sign-in.

use actix_web::dev::Service as _;
use actix_web::http::StatusCode;
use actix_web::test::{init_service, TestRequest};
use actix_web::App;
use calls::{ask, authz_request, call};
use losos_ctl::signon::factor::totp::Totp;
use losos_ctl::signon::http::{Asked, Route};
use serde_json::json;
use signon_common::Eva;

#[path = "signon_common/calls.rs"]
mod calls;
mod signon_common;

/// RFC 4648 base32 without padding, read back into bytes.
fn unbase32(text: &str) -> Vec<u8> {
    let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let (mut out, mut buffer, mut bits) = (Vec::new(), 0_u32, 0_u32);
    for letter in text.chars() {
        let value = u32::try_from(alphabet.find(letter).expect("base32")).expect("small");
        buffer = (buffer << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((buffer >> bits) & 0xff).expect("a byte"));
        }
    }
    out
}

#[actix_web::test]
async fn an_app_is_added_behind_the_password_then_asked_for_at_sign_in() {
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

    let (status, body, _) = call(
        &app,
        ask(
            TestRequest::put().uri("/auth/api/secondfactor/totp/register"),
            &cookie,
        )
        .to_request(),
    )
    .await;
    assert_eq!(
        (status, body["data"]["reason"].as_str()),
        (StatusCode::FORBIDDEN, Some("elevation"))
    );
    let wrong = json!({ "password": "not her password at all" });
    let (status, _, _) = call(
        &app,
        ask(
            TestRequest::post().uri("/auth/api/user/session/elevation"),
            &cookie,
        )
        .set_json(&wrong)
        .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let right = json!({ "password": eva.password() });
    let (status, _, _) = call(
        &app,
        ask(
            TestRequest::post().uri("/auth/api/user/session/elevation"),
            &cookie,
        )
        .set_json(&right)
        .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body, _) = call(
        &app,
        ask(
            TestRequest::put().uri("/auth/api/secondfactor/totp/register"),
            &cookie,
        )
        .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let secret = body["data"]["base32_secret"]
        .as_str()
        .expect("secret")
        .to_owned();
    assert!(body["data"]["otpauth_url"]
        .as_str()
        .expect("uri")
        .starts_with("otpauth://totp/LosOS%3Aeva%40box%2Elocal?"));
    let totp = Totp::from_bytes(unbase32(&secret));
    let step = Totp::step_of(Asked::now());
    let wrong_code = json!({ "token": "000000" });
    let (status, _, _) = call(
        &app,
        ask(
            TestRequest::post().uri("/auth/api/secondfactor/totp/register"),
            &cookie,
        )
        .set_json(&wrong_code)
        .to_request(),
    )
    .await;
    assert!(status == StatusCode::BAD_REQUEST || totp.code_at(step) == "000000");
    let code = json!({ "token": totp.code_at(step) });
    let (status, _, _) = call(
        &app,
        ask(
            TestRequest::post().uri("/auth/api/secondfactor/totp/register"),
            &cookie,
        )
        .set_json(&code)
        .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        app.call(authz_request(&cookie).to_request())
            .await
            .expect("answer")
            .status(),
        StatusCode::OK,
        "adding it raised the session"
    );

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
        StatusCode::UNAUTHORIZED,
        "a second step is due"
    );
    let used = json!({ "token": totp.code_at(step), "targetURL": "/cloud/" });
    let (status, _, _) = call(
        &app,
        ask(
            TestRequest::post().uri("/auth/api/secondfactor/totp"),
            &again,
        )
        .set_json(&used)
        .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "a used code is refused");
    let next = json!({ "token": totp.code_at(step + 1), "targetURL": "/cloud/" });
    let (status, body, _) = call(
        &app,
        ask(
            TestRequest::post().uri("/auth/api/secondfactor/totp"),
            &again,
        )
        .set_json(&next)
        .to_request(),
    )
    .await;
    assert_eq!(
        (status, body["data"]["redirect"].as_str()),
        (StatusCode::OK, Some("/cloud/"))
    );
    assert_eq!(
        app.call(authz_request(&again).to_request())
            .await
            .expect("answer")
            .status(),
        StatusCode::OK
    );

    let (status, body, _) = call(
        &app,
        ask(TestRequest::get().uri("/auth/api/user/factors"), &again).to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["data"]["app"].is_u64() && body["data"]["elevatedUntil"].is_null());
}
