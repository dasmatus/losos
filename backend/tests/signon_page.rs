//! LosOS Login's sign-in page: a form that works without a script.

use actix_web::dev::ServiceResponse;
use actix_web::http::StatusCode;
use actix_web::test::{call_service, init_service, read_body, TestRequest};
use actix_web::{web, App};
use losos_ctl::people::People;
use losos_ctl::setup::validate_password;
use losos_ctl::signon::http::Route;
use losos_ctl::signon::page::{Assets, SignInPage};
use losos_ctl::signon::service::Service;
use losos_ctl::signon::store::Store;

fn service(dir: &tempfile::TempDir) -> web::Data<Service> {
    let people = People::new(dir.path().join("users.yml"), None);
    let secret = validate_password("Correct horse 1!").expect("a valid password");
    people.add("eva", "Eva", "", &secret, &[]).expect("add");
    web::Data::new(Service::new(people, Store::memory().expect("store")))
}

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
    let s = service(&dir);
    let app = init_service(
        App::new()
            .configure(|c| Route::register(c, s.clone()))
            .configure(|c| {
                SignInPage::register(
                    c,
                    Assets {
                        tokens: Some(tokens_file.clone()),
                        logo: None,
                    },
                )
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
    assert!(header(&shown, "content-security-policy").contains("style-src 'self'"));
    let html = String::from_utf8(read_body(shown).await.to_vec()).expect("utf-8");
    assert!(html.contains("to abcdefghij.onion") && html.contains("value=\"/cloud/\""));
    assert!(!html.contains("<script"));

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

    let signed = call_service(
        &app,
        post("username=eva&password=Correct+horse+1%21&remember=1&rd=%2Fcloud%2F")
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
    let s = service(&dir);
    let app = init_service(
        App::new()
            .configure(|c| SignInPage::register(c, Assets::default()))
            .app_data(s),
    )
    .await;

    let wrong = call_service(
        &app,
        post("username=eva&password=nope&rd=https%3A%2F%2Fevil.example%2F").to_request(),
    )
    .await;
    assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
    assert!(header(&wrong, "set-cookie").is_empty());
    let html = String::from_utf8(read_body(wrong).await.to_vec()).expect("utf-8");
    assert!(html.contains("did not work") && html.contains("value=\"eva\""));
    assert!(
        !html.contains("evil.example"),
        "a target off the box is dropped"
    );

    let foreign = post("username=eva&password=Correct+horse+1%21")
        .insert_header(("origin", "https://evil.example"));
    let foreign = call_service(&app, foreign.to_request()).await;
    assert_eq!(foreign.status(), StatusCode::FORBIDDEN);
    assert!(header(&foreign, "set-cookie").is_empty());

    let cross = post("username=eva&password=Correct+horse+1%21")
        .insert_header(("sec-fetch-site", "cross-site"));
    assert_eq!(
        call_service(&app, cross.to_request()).await.status(),
        StatusCode::FORBIDDEN
    );
}
