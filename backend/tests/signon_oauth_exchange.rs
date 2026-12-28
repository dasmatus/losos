//! Token exchange: the terminal's sign-in gives the companion its own
//! tokens with no second approval, and no other pair of clients may.

use losos_ctl::signon::oauth::problem::Problem;
use losos_ctl::signon::rules::Level;
use signon_oauth_common::{now, Fixture, Someone};

mod signon_oauth_common;

/// An access token `client` was given for eva at `box.local`.
fn token(fixture: &Fixture, client: &str, level: Level, at: u64) -> String {
    let started = fixture
        .oauth()
        .authorize(client, None, "box.local", at)
        .expect("started");
    assert!(fixture
        .oauth()
        .decide(started.user_code(), ("eva", level), true, at));
    fixture
        .oauth()
        .poll(client, started.device_code(), at)
        .expect("tokens")
        .into_access_token()
}

#[test]
fn the_terminals_sign_in_covers_the_companion() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let at = now();
    let terminal = token(&box_, "losos-tui", Level::OneFactor, at);
    let companion = box_
        .oauth()
        .exchange("losos-companion", &terminal, "box.local", at)
        .expect("tokens");
    let asked = |token: &str| {
        box_.oauth()
            .introspect(Some(&box_.basic()), token, "box.local", at)
            .expect("asked")
    };
    let answer = asked(companion.access_token());
    assert_eq!(answer["client_id"], "losos-companion");
    assert_eq!(answer["username"], "eva");
    assert_eq!(
        asked(&terminal)["active"],
        true,
        "the terminal keeps its own"
    );
    let browser = box_.service().check(Some(&box_.sessions()[0]), "/", at);
    assert_eq!(
        *browser.person().as_ref().expect("still signed in").name(),
        "eva"
    );
    let refresh = companion.refresh_token().clone().expect("refresh");
    assert!(box_
        .oauth()
        .refresh("losos-companion", &refresh, at)
        .is_ok());
}

#[test]
fn nothing_else_is_exchanged() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let at = now();
    let terminal = token(&box_, "losos-tui", Level::OneFactor, at);
    let companion = token(&box_, "losos-companion", Level::OneFactor, at);
    let backups = token(&box_, "losos-backups", Level::OneFactor, at);
    let exchange = |client: &str, subject: &str, host: &str, at: u64| {
        box_.oauth().exchange(client, subject, host, at).err()
    };
    for client in ["losos-tui", "losos-backups"] {
        let refused = exchange(client, &terminal, "box.local", at);
        assert_eq!(refused, Some(Problem::UnauthorizedClient));
    }
    for subject in [companion.as_str(), &backups, "losos_at_made-up", ""] {
        let refused = exchange("losos-companion", subject, "box.local", at);
        assert_eq!(refused, Some(Problem::InvalidGrant));
    }
    let elsewhere = exchange("losos-companion", &terminal, "other.local", at);
    assert_eq!(elsewhere, Some(Problem::InvalidGrant));
    let late = exchange("losos-companion", &terminal, "box.local", at + 3600);
    assert_eq!(late, Some(Problem::InvalidGrant));
    box_.oauth()
        .revoke("losos-tui", &terminal)
        .expect("revoked");
    let ended = exchange("losos-companion", &terminal, "box.local", at);
    assert_eq!(ended, Some(Problem::InvalidGrant));
}

#[test]
fn a_locked_person_gets_nothing() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let at = now();
    let terminal = token(&box_, "losos-tui", Level::OneFactor, at);
    let file = dir.path().join("users.yml");
    let mut people: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).expect("read")).expect("json");
    people["users"]["eva"]["groups"] = serde_json::json!(["losos-locked"]);
    std::fs::write(&file, people.to_string()).expect("write");
    let refused = box_
        .oauth()
        .exchange("losos-companion", &terminal, "box.local", at);
    assert_eq!(refused.err(), Some(Problem::InvalidGrant));
}
