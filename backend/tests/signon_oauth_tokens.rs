//! LosOS Login's tokens once a device code is approved: refresh with
//! rotation, revocation, introspection, and what a held person keeps.

use losos_ctl::signon::oauth::problem::Problem;
use losos_ctl::signon::oauth::Oauth;
use losos_ctl::signon::rules::Level;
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
fn a_refresh_token_counts_once_and_a_second_try_ends_the_grant() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let at = now();
    let code = approved(
        box_.oauth(),
        "losos-tui",
        Some("openid profile offline_access"),
        at,
    );
    let first = box_.oauth().poll("losos-tui", &code, at).expect("tokens");
    assert!(first.access_token().starts_with("losos_at_"));
    assert_eq!(first.expires_in(), 3600);
    let old_refresh = first.refresh_token().as_ref().expect("refresh");
    let second = box_
        .oauth()
        .refresh("losos-tui", old_refresh, at + 10)
        .expect("rotated");
    let new_refresh = second.refresh_token().clone().expect("refresh");
    assert_ne!(new_refresh, *old_refresh);
    let auth = box_.basic();
    let active = |token: &str| {
        box_.oauth()
            .introspect(Some(&auth), token, "box.local", at + 20)
            .expect("asked")["active"]
            == true
    };
    assert!(
        !active(first.access_token()),
        "the old access token ends with its refresh"
    );
    assert!(active(second.access_token()));
    assert_eq!(
        box_.oauth().refresh("losos-tui", old_refresh, at + 30),
        Err(Problem::InvalidGrant)
    );
    assert!(!active(second.access_token()), "reuse ends the whole grant");
    assert_eq!(
        box_.oauth().refresh("losos-tui", &new_refresh, at + 40),
        Err(Problem::InvalidGrant)
    );
}

#[test]
fn backups_get_a_short_token_and_no_refresh() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let at = now();
    let code = approved(box_.oauth(), "losos-backups", Some("openid profile"), at);
    let issued = box_
        .oauth()
        .poll("losos-backups", &code, at)
        .expect("tokens");
    assert_eq!((issued.expires_in(), issued.refresh_token()), (600, &None));
    let answer = box_
        .oauth()
        .introspect(Some(&box_.basic()), issued.access_token(), "box.local", at)
        .expect("asked");
    assert_eq!(answer["client_id"], "losos-backups");
    assert_eq!(answer["username"], "eva");
    assert_eq!(answer["exp"], at + 600);
    let late = box_
        .oauth()
        .introspect(
            Some(&box_.basic()),
            issued.access_token(),
            "box.local",
            at + 600,
        )
        .expect("asked");
    assert_eq!(late["active"], false);
}

#[test]
fn revoking_a_refresh_token_ends_the_sign_in() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let at = now();
    let code = approved(box_.oauth(), "losos-companion", None, at);
    let issued = box_
        .oauth()
        .poll("losos-companion", &code, at)
        .expect("tokens");
    let refresh = issued.refresh_token().as_ref().expect("refresh");
    assert_eq!(
        box_.oauth().revoke("losos-tui", refresh),
        Err(Problem::UnauthorizedClient)
    );
    assert_eq!(
        box_.oauth().revoke("nobody", refresh),
        Err(Problem::InvalidClient)
    );
    assert_eq!(box_.oauth().revoke("losos-companion", refresh), Ok(()));
    assert_eq!(
        box_.oauth().revoke("losos-companion", "losos_at_unknown"),
        Ok(())
    );
    let answer = box_
        .oauth()
        .introspect(Some(&box_.basic()), issued.access_token(), "box.local", at)
        .expect("asked");
    assert_eq!(answer["active"], false);
    assert_eq!(
        box_.oauth().refresh("losos-companion", refresh, at),
        Err(Problem::InvalidGrant)
    );
    let browser = box_.service().check(Some(&box_.sessions()[0]), "/", at);
    assert!(
        browser.person().is_some(),
        "the browser session is not a token"
    );
}

#[test]
fn introspection_needs_lososd_and_the_name_the_token_was_issued_at() {
    let dir = tempfile::tempdir().expect("dir");
    let box_ = Fixture::on(&dir, &[Someone::new("eva", &[], Level::OneFactor)]);
    let at = now();
    let code = approved(box_.oauth(), "losos-companion", None, at);
    let token = box_
        .oauth()
        .poll("losos-companion", &code, at)
        .expect("tokens")
        .into_access_token();
    let wrong = format!("{}x", box_.basic());
    for header in [
        None,
        Some("Basic bG9zb3NkOg=="),
        Some(wrong.as_str()),
        Some("Bearer x"),
    ] {
        assert_eq!(
            box_.oauth().introspect(header, &token, "box.local", at),
            Err(Problem::InvalidClient)
        );
    }
    let ask = |host: &str| {
        box_.oauth()
            .introspect(Some(&box_.basic()), &token, host, at)
            .expect("asked")
    };
    assert_eq!(ask("BOX.local")["active"], true);
    assert_eq!(ask("other.example")["active"], false);
}
