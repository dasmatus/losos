//! `losos auth` and `--json`, as the `LosOS` app runs them: the sign-in in
//! events, who is signed in, the token handed over, and a refusal.

use std::sync::Arc;

use crate::common::{mock, owner, Client, Mock, Run};
use losos::commands::Event;
use losos::keychain::MemoryKeychain;
use losos::vault::Vault;
use serde_json::json;

struct Desk {
    host: Mock,
    keychain: Arc<MemoryKeychain>,
    client: Client,
}

impl Desk {
    fn new() -> Desk {
        let host = mock(
            false,
            owner().key().armored_public(),
            Box::new(|method, path, _| match (method, path) {
                ("GET", "/api/me") => (
                    200,
                    json!({ "name": "matus", "role": "owner", "admin": true, "sections": [] }),
                ),
                _ => (404, json!({ "error": "no such route" })),
            }),
        );
        let keychain = Arc::new(MemoryKeychain::new());
        let client = Client::with(keychain.clone());
        Desk {
            host,
            keychain,
            client,
        }
    }

    fn events(run: &Run) -> Vec<Event> {
        run.out()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap_or_else(|e| panic!("{line}: {e}")))
            .collect()
    }
}

#[test]
fn a_sign_in_tells_the_app_where_to_approve_and_who_came_in() {
    let desk = Desk::new();
    let url = desk.host.url().clone();
    let r = desk.client.run(&["auth", "login", &url, "--json"], "");
    assert_eq!(r.code(), 0, "{}{}", *r.out(), *r.err());
    let events = Desk::events(&r);
    assert!(matches!(&events[0], Event::Approve { link, code }
        if link.starts_with(&url) && code == "WDJBMJHT"));
    assert!(matches!(&events[1], Event::SignedIn { url: at, name, role }
        if *at == url && name == "matus" && role == "owner"));

    let r = desk.client.run(&["--json", "auth", "status"], "");
    assert!(matches!(&Desk::events(&r)[..], [Event::SignedIn { .. }]));
}

#[test]
fn the_token_is_the_kept_one_and_is_renewed_when_it_ran_out() {
    let desk = Desk::new();
    let url = desk.host.url().clone();
    assert_eq!(desk.client.run(&["auth", "login", &url], "").code(), 0);
    let vault = Vault::new(desk.keychain.clone());
    let mut record = vault.get_host(&url).unwrap().unwrap();
    let kept = record.access_token().clone().unwrap();
    let r = desk.client.run(&["auth", "token"], "");
    assert_eq!(r.out().trim(), kept);

    record.set_expires_at(Some(0));
    vault.put_host(&record).unwrap();
    let r = desk.client.run(&["auth", "token", "--json"], "");
    assert!(matches!(&Desk::events(&r)[..], [Event::Token { token }] if *token != kept));
}

#[test]
fn signing_out_ends_the_token_and_a_refusal_is_an_event() {
    let desk = Desk::new();
    let url = desk.host.url().clone();
    assert_eq!(desk.client.run(&["auth", "login", &url], "").code(), 0);
    assert_eq!(desk.client.run(&["auth", "logout"], "").code(), 0);
    for command in ["status", "token"] {
        let r = desk
            .client
            .run(&["auth", command, "--host", &url, "--json"], "");
        assert_eq!(r.code(), 1);
        assert!(
            matches!(&Desk::events(&r)[..], [Event::Problem { code, .. }]
            if code == "losos::host")
        );
        assert_eq!(*r.err(), "");
    }
}

#[test]
fn a_denied_sign_in_keeps_nothing() {
    let desk = Desk::new();
    desk.host.login().lock().unwrap().set_deny(true);
    let r = desk
        .client
        .run(&["auth", "login", desk.host.url(), "--json"], "");
    assert_eq!(r.code(), 1);
    assert!(matches!(
        &Desk::events(&r)[..],
        [Event::Approve { .. }, Event::Problem { .. }]
    ));
    assert!(desk.keychain.is_empty());
}
