//! The second step on LosOS Login's page: after the password, a person
//! with an authenticator app is sent to a form for its code, which works
//! without a script, and then on to where they were going.

use actix_web::dev::ServiceResponse;
use actix_web::http::StatusCode;
use actix_web::test::{call_service, init_service, read_body, read_body_json, TestRequest};
use actix_web::App;
use losos_ctl::signon::factor::totp::Totp;
use losos_ctl::signon::http::Route;
use losos_ctl::signon::page::{Assets, SignInPage};
use serde_json::{json, Value};
use signon_common::Eva;

mod signon_common;

fn on_box(req: TestRequest, cookie: &str) -> TestRequest {
    req.insert_header(("host", "box.local"))
        .insert_header(("cookie", cookie))
}

fn header(r: &ServiceResponse, name: &str) -> String {
    r.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned()
}

fn form(uri: &str, cookie: &str, body: &str) -> TestRequest {
    on_box(TestRequest::post().uri(uri), cookie)
        .insert_header(("origin", "https://box.local"))
        .insert_header(("content-type", "application/x-www-form-urlencoded"))
        .set_payload(body.to_owned())
}

/// The bytes of an `otpauth://` address's base32 secret.
fn secret_of(uri: &str) -> Vec<u8> {
    let text = uri
        .split("secret=")
        .nth(1)
        .and_then(|s| s.split('&').next())
        .expect("secret");
    let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let (mut out, mut buffer, mut bits) = (Vec::new(), 0_u32, 0_u32);
    for letter in text.chars() {
        buffer =
            (buffer << 5) | u32::try_from(alphabet.find(letter).expect("base32")).expect("small");
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((buffer >> bits) & 0xff).expect("byte"));
        }
    }
    out
}

#[actix_web::test]
async fn a_person_with_an_app_is_asked_for_its_code_on_the_page() {
    let dir = tempfile::tempdir().expect("dir");
    let eva = Eva::on(&dir, &[]);
    let s = eva.service();
    let app = init_service(
        App::new()
            .configure(|c| Route::register(c, s.clone()))
            .configure(|c| SignInPage::register(c, Assets::default())),
    )
    .await;
    let login = format!("username=eva&password={}&rd=%2Fcloud%2F", eva.password());
    let signed = call_service(&app, form("/auth/", "", &login).to_request()).await;
    let cookie = header(&signed, "set-cookie")
        .split(';')
        .next()
        .unwrap_or_default()
        .to_owned();
    assert_eq!(
        header(&signed, "location"),
        "/cloud/",
        "no factor yet: straight on"
    );

    let elevate = json!({ "password": eva.password() });
    let req = on_box(
        TestRequest::post().uri("/auth/api/user/session/elevation"),
        &cookie,
    )
    .set_json(&elevate);
    assert_eq!(
        call_service(&app, req.to_request()).await.status(),
        StatusCode::OK
    );
    let req = on_box(
        TestRequest::put().uri("/auth/api/secondfactor/totp/register"),
        &cookie,
    );
    let shown: Value = read_body_json(call_service(&app, req.to_request()).await).await;
    let totp = Totp::from_bytes(secret_of(
        shown["data"]["otpauth_url"].as_str().expect("uri"),
    ));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let step = Totp::step_of(now);
    let code = json!({ "token": totp.code_at(step - 1) });
    let req = on_box(
        TestRequest::post().uri("/auth/api/secondfactor/totp/register"),
        &cookie,
    )
    .set_json(&code);
    assert_eq!(
        call_service(&app, req.to_request()).await.status(),
        StatusCode::OK
    );

    let signed = call_service(&app, form("/auth/", "", &login).to_request()).await;
    assert_eq!(header(&signed, "location"), "/auth/?rd=%2Fcloud%2F");
    let cookie = header(&signed, "set-cookie")
        .split(';')
        .next()
        .unwrap_or_default()
        .to_owned();
    let page = call_service(
        &app,
        on_box(TestRequest::get().uri("/auth/?rd=%2Fcloud%2F"), &cookie).to_request(),
    )
    .await;
    assert_eq!(page.status(), StatusCode::OK);
    let html = String::from_utf8(read_body(page).await.to_vec()).expect("utf-8");
    assert!(html.contains("Second step") && html.contains("action=\"/auth/second\""));
    assert!(
        !html.contains("data-passkey=\"second\""),
        "she has no passkey"
    );

    let wrong = form("/auth/second", &cookie, "code=12345x&rd=%2Fcloud%2F");
    assert_eq!(
        call_service(&app, wrong.to_request()).await.status(),
        StatusCode::UNAUTHORIZED
    );
    let right = format!("code={}&rd=%2Fcloud%2F", totp.code_at(step));
    let passed = call_service(&app, form("/auth/second", &cookie, &right).to_request()).await;
    assert_eq!(
        (passed.status(), header(&passed, "location")),
        (StatusCode::SEE_OTHER, "/cloud/".to_owned())
    );
    let gone = call_service(
        &app,
        on_box(TestRequest::get().uri("/auth/"), &cookie).to_request(),
    )
    .await;
    assert_eq!(gone.status(), StatusCode::SEE_OTHER, "signed in now");

    let script = call_service(
        &app,
        TestRequest::get().uri("/auth/passkey.js").to_request(),
    )
    .await;
    assert!(header(&script, "content-type").starts_with("text/javascript"));
}
