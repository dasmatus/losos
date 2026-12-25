//! `POST /auth/api/oidc/session`: the terminal's token opens a session for
//! the LosOS app's window, and nothing else does.

use actix_web::http::StatusCode;
use actix_web::test::{call_service, TestRequest};
use losos_ctl::signon::cookie::Cookie;
use losos_ctl::signon::rules::Level;

use crate::signon_oauth_common::{now, Fixture, Someone};
use crate::web::{from_box, header};

/// An access token of `client` for `name`, approved at `box.local`.
fn token(fixture: &Fixture, client: &str, name: &str) -> String {
    token_at(fixture, client, (name, Level::OneFactor))
}

/// The same, approved in a session of that level.
fn token_at(fixture: &Fixture, client: &str, by: (&str, Level)) -> String {
    let at = now();
    let code = fixture
        .oauth()
        .authorize(client, Some("openid profile"), "box.local", at)
        .expect("code");
    assert!(fixture.oauth().decide(code.user_code(), by, true, at));
    fixture
        .oauth()
        .poll(client, code.device_code(), at)
        .expect("tokens")
        .into_access_token()
}

fn ask(bearer: &str) -> TestRequest {
    from_box(TestRequest::post().uri("/auth/api/oidc/session"))
        .insert_header(("authorization", format!("Bearer {bearer}")))
}

#[actix_web::test]
async fn the_terminals_token_opens_a_session_of_one_factor() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let app = app!(box_);
    let access = token(&box_, "losos-tui", "eva");
    let r = call_service(&app, ask(&access).to_request()).await;
    assert_eq!(r.status(), StatusCode::OK);
    let set = header(&r, "set-cookie");
    assert!(set.contains("Secure; HttpOnly; SameSite=Lax; Max-Age=2592000"));
    let session = Cookie::Session.read(&set).expect("a session");
    let verdict = box_.service().check(Some(&session), "/", now());
    assert_eq!(*verdict.person().as_ref().expect("eva").name(), "eva");
    assert_eq!(
        verdict.session().as_ref().expect("session").level(),
        Level::OneFactor
    );
}

#[actix_web::test]
async fn a_second_step_passed_at_the_approval_is_not_asked_again() {
    let dir = tempfile::tempdir().expect("dir");
    let people = [Someone::new("eva", &["losos-two-factor"], Level::TwoFactor)];
    let box_ = Fixture::on(&dir, &people);
    let app = app!(box_);
    for (level, asked) in [(Level::TwoFactor, false), (Level::OneFactor, true)] {
        let access = token_at(&box_, "losos-tui", ("eva", level));
        let r = call_service(&app, ask(&access).to_request()).await;
        let session = Cookie::Session
            .read(&header(&r, "set-cookie"))
            .expect("a session");
        let waiting = box_.service().waiting(&session, now()).is_some();
        assert_eq!(waiting, asked, "approved at {level:?}");
    }
}

#[actix_web::test]
async fn no_other_token_opens_one() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(
        &dir,
        &[
            Someone::new("eva", &[], Level::OneFactor),
            Someone::new("ada", &[], Level::OneFactor),
        ],
    );
    let app = app!(box_);
    let ended = token(&box_, "losos-tui", "eva");
    box_.oauth().revoke("losos-tui", &ended).expect("revoked");
    let held = token(&box_, "losos-tui", "ada");
    let file = dir.path().join("users.yml");
    let mut people: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).expect("read")).expect("json");
    people["users"]["ada"]["groups"] = serde_json::json!(["losos-locked"]);
    std::fs::write(&file, people.to_string()).expect("write");
    let refused = [
        token(&box_, "losos-companion", "eva"),
        token(&box_, "losos-backups", "eva"),
        held,
        ended,
        "losos_at_made-up".to_owned(),
        String::new(),
    ];
    for bearer in refused {
        let r = call_service(&app, ask(&bearer).to_request()).await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(header(&r, "set-cookie"), "");
    }
    let elsewhere = token(&box_, "losos-tui", "eva");
    let r = call_service(
        &app,
        ask(&elsewhere)
            .insert_header(("x-forwarded-host", "other.local"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
}
