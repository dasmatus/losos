//! `losos-login` over HTTP: Authelia's paths and answers, as callers use them.

use actix_web::dev::{Service as _, ServiceResponse};
use actix_web::http::StatusCode;
use actix_web::test::{call_service, init_service, read_body_json, TestRequest};
use actix_web::{web, App};
use losos_ctl::people::People;
use losos_ctl::setup::validate_password;
use losos_ctl::signon::http::Route;
use losos_ctl::signon::service::Service;
use losos_ctl::signon::store::Store;
use serde_json::{json, Value};

fn service(dir: &tempfile::TempDir, groups: &[&str]) -> web::Data<Service> {
    let people = People::new(dir.path().join("users.yml"), None);
    let secret = validate_password("Correct horse 1!").expect("a valid password");
    people
        .add("eva", "Eva Nová", "eva@example.org", &secret, groups)
        .expect("add");
    web::Data::new(Service::new(people, Store::memory().expect("store")))
}

fn from_box(req: TestRequest) -> TestRequest {
    req.insert_header(("host", "box.local"))
        .insert_header(("x-forwarded-for", "192.0.2.7"))
}

fn header(r: &ServiceResponse, name: &str) -> String {
    r.headers()
        .get(name)
        .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
        .unwrap_or_default()
}

fn cookie_of(set_cookie: &str) -> String {
    set_cookie.split(';').next().unwrap_or_default().to_owned()
}

#[actix_web::test]
async fn sign_in_then_nginx_learns_who_it_is_then_sign_out() {
    let dir = tempfile::tempdir().expect("dir");
    let app = init_service(
        App::new().configure(|c| Route::register(c, service(&dir, &["losos-admins"]))),
    )
    .await;

    let health = call_service(
        &app,
        from_box(TestRequest::get().uri("/auth/api/health")).to_request(),
    )
    .await;
    assert_eq!(health.status(), StatusCode::OK);

    let body = json!({ "username": "eva", "password": "Correct horse 1!", "targetURL": "https://box.local/cloud/" });
    let signed = call_service(
        &app,
        from_box(TestRequest::post().uri("/auth/api/firstfactor"))
            .set_json(&body)
            .to_request(),
    )
    .await;
    assert_eq!(signed.status(), StatusCode::OK);
    let set = header(&signed, "set-cookie");
    assert!(
        set.starts_with("losos_session=") && set.contains("HttpOnly") && !set.contains("Domain")
    );
    let answer: Value = read_body_json(signed).await;
    assert_eq!(
        answer,
        json!({ "status": "OK", "data": { "redirect": "https://box.local/cloud/" } })
    );
    let cookie = cookie_of(&set);

    let asked = TestRequest::get()
        .uri("/auth/api/authz/auth-request")
        .insert_header(("x-original-url", "https://box.local/cloud/files"))
        .insert_header(("x-original-method", "GET"))
        .insert_header(("cookie", cookie.as_str()));
    let allowed = call_service(&app, from_box(asked).to_request()).await;
    assert_eq!(allowed.status(), StatusCode::OK);
    assert_eq!(header(&allowed, "remote-user"), "eva");
    assert_eq!(header(&allowed, "remote-groups"), "losos-admins");
    assert_eq!(header(&allowed, "remote-name"), "Eva Nová");
    assert_eq!(header(&allowed, "remote-email"), "eva@example.org");

    let state = call_service(
        &app,
        from_box(
            TestRequest::get()
                .uri("/auth/api/state")
                .insert_header(("cookie", cookie.as_str())),
        )
        .to_request(),
    )
    .await;
    let state: Value = read_body_json(state).await;
    assert_eq!(state["data"]["username"], "eva");
    assert_eq!(state["data"]["authentication_level"], 1);

    let out = TestRequest::get()
        .uri("/auth/logout?rd=https%3A%2F%2Fevil.example%2F")
        .insert_header(("cookie", cookie.as_str()));
    let out = call_service(&app, from_box(out).to_request()).await;
    assert_eq!(out.status(), StatusCode::FOUND);
    assert_eq!(
        header(&out, "location"),
        "/",
        "a target off the box is dropped"
    );
    assert!(header(&out, "set-cookie").contains("Max-Age=0"));

    let again = TestRequest::get()
        .uri("/auth/api/authz/auth-request")
        .insert_header(("cookie", cookie.as_str()));
    let again = call_service(&app, from_box(again).to_request()).await;
    assert_eq!(again.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn wrong_passwords_get_authelias_answer_and_a_ban() {
    let dir = tempfile::tempdir().expect("dir");
    let app = init_service(App::new().configure(|c| Route::register(c, service(&dir, &[])))).await;
    let wrong = json!({ "username": "eva", "password": "nope" });
    for _ in 0..3 {
        let r = app
            .call(
                from_box(TestRequest::post().uri("/auth/api/firstfactor"))
                    .set_json(&wrong)
                    .to_request(),
            )
            .await
            .expect("answer");
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
        assert!(header(&r, "set-cookie").is_empty());
        let body: Value = read_body_json(r).await;
        assert_eq!(body["status"], "KO");
    }
    let right = json!({ "username": "eva", "password": "Correct horse 1!" });
    let r = call_service(
        &app,
        from_box(TestRequest::post().uri("/auth/api/firstfactor"))
            .set_json(&right)
            .to_request(),
    )
    .await;
    assert_eq!(
        r.status(),
        StatusCode::UNAUTHORIZED,
        "banned: the right password is not even checked"
    );
}

#[actix_web::test]
async fn a_locked_person_is_kept_out_of_the_apps_and_strangers_are_asked_to_sign_in() {
    let dir = tempfile::tempdir().expect("dir");
    let app = init_service(
        App::new().configure(|c| Route::register(c, service(&dir, &["losos-locked"]))),
    )
    .await;
    let body = json!({ "username": "eva", "password": "Correct horse 1!" });
    let signed = call_service(
        &app,
        from_box(TestRequest::post().uri("/auth/api/firstfactor"))
            .set_json(&body)
            .to_request(),
    )
    .await;
    let cookie = cookie_of(&header(&signed, "set-cookie"));
    let ask = |url: &'static str, cookie: String| {
        from_box(TestRequest::get().uri("/auth/api/authz/auth-request"))
            .insert_header(("x-original-url", url))
            .insert_header(("cookie", cookie))
            .to_request()
    };
    assert_eq!(
        call_service(&app, ask("https://box.local/settings", cookie.clone()))
            .await
            .status(),
        StatusCode::OK
    );
    assert_eq!(
        call_service(&app, ask("https://box.local/cloud/", cookie))
            .await
            .status(),
        StatusCode::FORBIDDEN
    );
    let forged = format!("losos_session={}", "a".repeat(43));
    assert_eq!(
        call_service(&app, ask("https://box.local/", forged))
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );
    let info = call_service(
        &app,
        from_box(TestRequest::get().uri("/auth/api/user/info")).to_request(),
    )
    .await;
    assert_eq!(info.status(), StatusCode::FORBIDDEN);
}
