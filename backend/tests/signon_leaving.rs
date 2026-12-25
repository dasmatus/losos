//! Signing out and in from somewhere else: only a page of the box does it
//! at once, and a form must show it came from there.

use actix_web::dev::ServiceResponse;
use actix_web::http::StatusCode;
use actix_web::test::{call_service, init_service, read_body, TestRequest};
use actix_web::App;
use losos_ctl::signon::http::{Asked, Route};
use losos_ctl::signon::page::{Assets, SignInPage};
use losos_ctl::signon::service::Service;
use losos_ctl::signon::token::Token;
use signon_common::Eva;

mod signon_common;

macro_rules! box_with {
    ($eva:expr) => {{
        let service = $eva.service().clone();
        init_service(
            App::new()
                .configure(|c| Route::register(c, service.clone()))
                .configure(|c| SignInPage::register(c, Assets::default())),
        )
        .await
    }};
}

fn cookies(r: &ServiceResponse) -> Vec<String> {
    r.headers()
        .get_all("set-cookie")
        .map(|v| v.to_str().expect("text").to_owned())
        .collect()
}

fn session(eva: &Eva) -> Token {
    eva.service()
        .sign_in("eva", eva.password(), "192.0.2.7", false, Asked::now())
        .expect("signed in")
}

fn lives(service: &Service, token: &Token) -> bool {
    service
        .check(Some(token), "/", Asked::now())
        .person()
        .is_some()
}

fn form(uri: &str, cookie: &str, body: &str) -> TestRequest {
    TestRequest::post()
        .uri(uri)
        .insert_header(("host", "box.local"))
        .insert_header(("cookie", cookie))
        .insert_header(("content-type", "application/x-www-form-urlencoded"))
        .set_payload(body.to_owned())
}

/// The form's cookie and hidden field on `page`.
async fn proof_on(page: ServiceResponse) -> (String, String) {
    let cookie = cookies(&page)
        .iter()
        .find(|c| c.starts_with("__Host-losos_form="))
        .and_then(|c| c.split(';').next().map(ToOwned::to_owned))
        .expect("the form's cookie");
    let html = String::from_utf8(read_body(page).await.to_vec()).expect("utf-8");
    let (_, rest) = html
        .split_once("name=\"proof\" value=\"")
        .expect("the field");
    let proof = rest.split('"').next().unwrap_or_default().to_owned();
    (cookie, proof)
}

#[actix_web::test]
async fn a_link_from_another_site_asks_before_signing_out() {
    let dir = tempfile::tempdir().expect("dir");
    let eva = Eva::on(&dir, &[]);
    let app = box_with!(eva);
    let token = session(&eva);
    let held = format!("losos_session={}", token.expose());
    for site in ["cross-site", "none", ""] {
        let mut asked = TestRequest::get()
            .uri("/auth/logout?rd=%2Fcloud%2F")
            .insert_header(("host", "box.local"))
            .insert_header(("sec-fetch-mode", "navigate"))
            .insert_header(("cookie", held.as_str()));
        if !site.is_empty() {
            asked = asked.insert_header(("sec-fetch-site", site));
        }
        let shown = call_service(&app, asked.to_request()).await;
        assert_eq!(shown.status(), StatusCode::OK, "{site:?}");
        assert!(!cookies(&shown).iter().any(|c| c.contains("losos_session")));
        assert!(lives(eva.service(), &token), "{site:?}");
    }

    let bare = form("/auth/logout", &held, "rd=%2Fcloud%2F");
    let asked = call_service(&app, bare.to_request()).await;
    assert_eq!(asked.status(), StatusCode::FORBIDDEN);
    assert!(lives(eva.service(), &token));

    // Yes, from a browser that never says where a form was.
    let (cookie, proof) = proof_on(asked).await;
    let yes = form(
        "/auth/logout",
        &format!("{held}; {cookie}"),
        &format!("rd=%2Fcloud%2F&proof={proof}"),
    );
    let gone = call_service(&app, yes.to_request()).await;
    assert_eq!(gone.status(), StatusCode::FOUND);
    let to = gone.headers().get("location").expect("a place to go");
    assert_eq!(to, "/cloud/");
    assert!(!lives(eva.service(), &token));
}

#[actix_web::test]
async fn another_sites_post_does_not_sign_out() {
    let dir = tempfile::tempdir().expect("dir");
    let eva = Eva::on(&dir, &[]);
    let app = box_with!(eva);
    let token = session(&eva);
    let held = format!("losos_session={}", token.expose());
    for (name, value) in [
        ("sec-fetch-site", "cross-site"),
        ("origin", "https://evil.example"),
    ] {
        for uri in ["/auth/logout", "/auth/api/logout"] {
            let post = form(uri, &held, "").insert_header((name, value));
            let answer = call_service(&app, post.to_request()).await;
            assert_eq!(answer.status(), StatusCode::FORBIDDEN, "{uri} {name}");
            assert!(lives(eva.service(), &token), "{uri} {name}");
        }
    }
    let program = TestRequest::post()
        .uri("/auth/api/logout")
        .insert_header(("cookie", held));
    let answer = call_service(&app, program.to_request()).await;
    assert_eq!(answer.status(), StatusCode::OK);
    assert!(!lives(eva.service(), &token));
}

#[actix_web::test]
async fn a_sign_in_form_of_unknown_origin_needs_the_pages_own_field() {
    let dir = tempfile::tempdir().expect("dir");
    let eva = Eva::on(&dir, &[]);
    let app = box_with!(eva);
    let login = format!("username=eva&password={}", eva.password());
    let bare = call_service(&app, form("/auth/", "", &login).to_request()).await;
    assert_eq!(bare.status(), StatusCode::FORBIDDEN);
    assert!(!cookies(&bare).iter().any(|c| c.contains("losos_session")));

    let page = TestRequest::get()
        .uri("/auth/")
        .insert_header(("host", "box.local"));
    let (cookie, proof) = proof_on(call_service(&app, page.to_request()).await).await;
    let filled = format!("{login}&proof={proof}");
    let guessed = form("/auth/", "", &filled).insert_header(("origin", "null"));
    let guessed = call_service(&app, guessed.to_request()).await;
    assert_eq!(guessed.status(), StatusCode::FORBIDDEN, "no cookie");

    let own = form("/auth/", &cookie, &filled).insert_header(("origin", "null"));
    let own = call_service(&app, own.to_request()).await;
    assert_eq!(own.status(), StatusCode::SEE_OTHER);
    let set = cookies(&own);
    assert!(set[0].starts_with("losos_session="), "the session first");
    assert!(set[1].starts_with("losos_browser=") && set[1].contains("Path=/auth"));
}
