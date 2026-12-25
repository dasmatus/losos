//! LosOS Login's sign-in page: a form that works without a script.

use actix_web::dev::ServiceResponse;
use actix_web::http::StatusCode;
use actix_web::test::{call_service, init_service, read_body, TestRequest};
use actix_web::App;
use losos_ctl::signon::http::Route;
use losos_ctl::signon::page::{Assets, SignInPage};
use signon_common::Eva;

mod signon_common;

fn header(r: &ServiceResponse, name: &str) -> String {
    r.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned()
}

fn post(form: &str) -> TestRequest {
    TestRequest::post()
        .uri("/auth/")
        .insert_header(("host", "abcdefghij.onion"))
        .insert_header(("content-type", "application/x-www-form-urlencoded"))
        .set_payload(form.to_owned())
}

#[actix_web::test]
async fn the_form_signs_in_without_a_script_and_goes_back() {
    let dir = tempfile::tempdir().expect("dir");
    let tokens_file = dir.path().join("tokens.css");
    std::fs::write(&tokens_file, ":root { --accent: #0e6e7d; }").expect("tokens");
    let field_file = dir.path().join("field.js");
    std::fs::write(&field_file, "(()=>{})();").expect("field");
    let eva = Eva::on(&dir, &[]);
    let s = eva.service().clone();
    let app = init_service(
        App::new()
            .configure(|c| Route::register(c, s.clone()))
            .configure(|c| {
                SignInPage::register(
                    c,
                    Assets::build()
                        .tokens(Some(tokens_file.clone()))
                        .logo(None)
                        .field(Some(field_file.clone()))
                        .still(None)
                        .done(),
                );
            }),
    )
    .await;

    let shown = call_service(
        &app,
        TestRequest::get()
            .uri("/auth/?rd=%2Fcloud%2F")
            .insert_header(("host", "abcdefghij.onion"))
            .to_request(),
    )
    .await;
    assert_eq!(shown.status(), StatusCode::OK);
    let policy = header(&shown, "content-security-policy");
    assert!(policy.contains("style-src 'self'") && policy.contains("script-src 'self'"));
    let html = String::from_utf8(read_body(shown).await.to_vec()).expect("utf-8");
    assert!(html.contains("to abcdefghij.onion") && html.contains("value=\"/cloud/\""));
    assert!(!html.contains("<script>"), "no inline script");
    assert!(html.contains("data-passkey=\"first\" hidden"));
    assert!(html.contains("<script src=\"/auth/field.js\" defer>"));

    let palette = call_service(
        &app,
        TestRequest::get().uri("/auth/tokens.css").to_request(),
    )
    .await;
    assert_eq!(read_body(palette).await, ":root { --accent: #0e6e7d; }");
    let logo = call_service(
        &app,
        TestRequest::get().uri("/auth/salmon.png").to_request(),
    )
    .await;
    assert_eq!(
        logo.status(),
        StatusCode::NOT_FOUND,
        "no salmon given, none served"
    );
    let field = call_service(&app, TestRequest::get().uri("/auth/field.js").to_request()).await;
    assert!(header(&field, "content-type").starts_with("text/javascript"));
    assert_eq!(read_body(field).await, "(()=>{})();");
    let still = call_service(
        &app,
        TestRequest::get().uri("/auth/pixels.svg").to_request(),
    )
    .await;
    assert_eq!(still.status(), StatusCode::NOT_FOUND, "no still given");

    let signed = call_service(
        &app,
        post(&format!(
            "username=eva&password={}&remember=1&rd=%2Fcloud%2F",
            eva.password()
        ))
        .insert_header(("sec-fetch-site", "same-origin"))
        .to_request(),
    )
    .await;
    assert_eq!(signed.status(), StatusCode::SEE_OTHER);
    assert_eq!(header(&signed, "location"), "/cloud/");
    let set = header(&signed, "set-cookie");
    assert!(set.starts_with("losos_session=") && set.contains("Max-Age="));

    let cookie = set.split(';').next().unwrap_or_default().to_owned();
    let again = TestRequest::get()
        .uri("/auth/")
        .insert_header(("host", "abcdefghij.onion"))
        .insert_header(("cookie", cookie));
    let again = call_service(&app, again.to_request()).await;
    assert_eq!(
        (again.status(), header(&again, "location")),
        (StatusCode::SEE_OTHER, "/".to_owned())
    );
}

#[actix_web::test]
async fn a_refusal_and_a_foreign_form_show_the_page_again() {
    let dir = tempfile::tempdir().expect("dir");
    let eva = Eva::on(&dir, &[]);
    let s = eva.service().clone();
    let app = init_service(
        App::new()
            .configure(|c| SignInPage::register(c, Assets::default()))
            .app_data(s),
    )
    .await;

    let wrong = call_service(
        &app,
        post("username=eva&password=nope&rd=https%3A%2F%2Fevil.example%2F")
            .insert_header(("origin", "https://abcdefghij.onion"))
            .to_request(),
    )
    .await;
    assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
    assert!(!header(&wrong, "set-cookie").contains("losos_session"));
    let html = String::from_utf8(read_body(wrong).await.to_vec()).expect("utf-8");
    assert!(html.contains("did not work") && html.contains("value=\"eva\""));
    assert!(
        !html.contains("evil.example"),
        "a target off the box is dropped"
    );

    let foreign = post(&format!("username=eva&password={}", eva.password()))
        .insert_header(("origin", "https://evil.example"));
    let foreign = call_service(&app, foreign.to_request()).await;
    assert_eq!(foreign.status(), StatusCode::FORBIDDEN);
    assert!(!header(&foreign, "set-cookie").contains("losos_session"));

    let cross = post(&format!("username=eva&password={}", eva.password()))
        .insert_header(("sec-fetch-site", "cross-site"));
    assert_eq!(
        call_service(&app, cross.to_request()).await.status(),
        StatusCode::FORBIDDEN
    );
}
