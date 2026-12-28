//! LosOS Login's device code flow, called directly with the clock in the
//! test's hands: waiting, slowing down, denial, expiry, bad clients, and
//! a person held to their own account.

use losos_ctl::signon::oauth::problem::Problem;
use losos_ctl::signon::oauth::Oauth;
use losos_ctl::signon::rules::{Decision, Level};
use signon_oauth_common::{now, Fixture, Someone};

mod signon_oauth_common;

fn approved(oauth: &Oauth, client: &str, scope: Option<&str>, at: u64) -> String {
    let started = oauth
        .authorize(client, scope, "box.local", at)
        .expect("started");
    assert!(oauth.decide(started.user_code(), ("eva", Level::OneFactor), true, at));
    started.into_device_code()
}

#[test]
fn a_waiting_code_asks_for_patience_then_for_slower_polls() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let at = now();
    let started = box_
        .oauth()
        .authorize("losos-tui", None, "box.local", at)
        .expect("started");
    assert_eq!((started.interval(), started.expires_in()), (5, 600));
    let poll = |when| box_.oauth().poll("losos-tui", started.device_code(), when);
    assert_eq!(poll(at), Err(Problem::AuthorizationPending));
    assert_eq!(poll(at + 1), Err(Problem::SlowDown));
    // The interval is now ten seconds.
    assert_eq!(poll(at + 6), Err(Problem::SlowDown));
    assert_eq!(poll(at + 30), Err(Problem::AuthorizationPending));
    assert_eq!(
        box_.oauth()
            .poll("losos-companion", started.device_code(), at + 60),
        Err(Problem::InvalidGrant)
    );
    assert_eq!(poll(at + 600), Err(Problem::ExpiredToken));
    assert_eq!(poll(at + 601), Err(Problem::InvalidGrant));
}

#[test]
fn a_denied_code_says_so_once() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let at = now();
    let started = box_
        .oauth()
        .authorize("losos-companion", None, "box.local", at)
        .expect("started");
    assert!(box_.oauth().decide(
        &started.user_code().to_lowercase(),
        ("eva", Level::OneFactor),
        false,
        at
    ));
    assert!(
        !box_
            .oauth()
            .decide(started.user_code(), ("eva", Level::OneFactor), true, at),
        "answered once"
    );
    assert_eq!(
        box_.oauth()
            .poll("losos-companion", started.device_code(), at),
        Err(Problem::AccessDenied)
    );
    assert_eq!(
        box_.oauth()
            .poll("losos-companion", started.device_code(), at),
        Err(Problem::InvalidGrant)
    );
}

#[test]
fn an_expired_code_cannot_be_approved() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let at = now();
    let started = box_
        .oauth()
        .authorize("losos-tui", None, "box.local", at)
        .expect("started");
    assert!(box_
        .oauth()
        .waiting(started.user_code(), at + 599)
        .is_some());
    assert!(box_
        .oauth()
        .waiting(started.user_code(), at + 600)
        .is_none());
    assert!(!box_.oauth().decide(
        started.user_code(),
        ("eva", Level::OneFactor),
        true,
        at + 600
    ));
}

#[test]
fn clients_and_scopes_are_checked() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[]);
    let at = now();
    assert_eq!(
        box_.oauth()
            .authorize("gitlab", None, "box.local", at)
            .err(),
        Some(Problem::InvalidClient)
    );
    assert_eq!(
        box_.oauth()
            .authorize("lososd", None, "box.local", at)
            .err(),
        Some(Problem::UnauthorizedClient)
    );
    assert_eq!(
        box_.oauth()
            .authorize("losos-backups", Some("offline_access"), "box.local", at)
            .err(),
        Some(Problem::InvalidScope)
    );
    assert_eq!(
        box_.oauth().refresh("losos-backups", "losos_rt_x", at),
        Err(Problem::UnauthorizedClient)
    );
}

#[test]
fn a_person_held_or_removed_loses_their_tokens() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let at = now();
    let code = approved(box_.oauth(), "losos-tui", None, at);
    let issued = box_.oauth().poll("losos-tui", &code, at).expect("tokens");
    let file = dir.path().join("users.yml");
    let mut doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).expect("read")).expect("json");
    doc["users"]["eva"]["groups"] = serde_json::json!(["losos-locked"]);
    std::fs::write(&file, doc.to_string()).expect("write");
    let answer = box_
        .oauth()
        .introspect(Some(&box_.basic()), issued.access_token(), "box.local", at)
        .expect("asked");
    assert_eq!(answer["active"], false);
    let session = box_
        .service()
        .check(Some(&box_.sessions()[0]), "/settings", at);
    assert_eq!(session.decision(), Decision::Allow, "the admin pages stay");
    let refresh = issued.refresh_token().as_ref().expect("refresh");
    assert_eq!(
        box_.oauth().refresh("losos-tui", refresh, at),
        Err(Problem::InvalidGrant)
    );
    let later = approved(box_.oauth(), "losos-tui", None, at);
    assert_eq!(
        box_.oauth().poll("losos-tui", &later, at),
        Err(Problem::AccessDenied)
    );
}
