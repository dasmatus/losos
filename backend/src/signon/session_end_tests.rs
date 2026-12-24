//! Sign-ins that must end, and people who must not be kept out, when
//! something is taken away, breaks, or is guessed at meanwhile.

use super::manage::gate::Gate;
use super::oauth::clients::Clients;
use super::oauth::store::Grants;
use super::oauth::token_rows::Pair;
use super::oauth::Oauth;
use super::password_sign_in::Origin;
use super::rules::{Decision, Level};
use super::service::{Refusal, Service};
use super::store::Store;
use super::token::Token;
use crate::people::People;
use crate::setup::Secret;

/// A password that is nobody's.
fn guess() -> String {
    Token::fresh(&crate::ring_crypto::RingCrypto)
        .expect("random")
        .expose()
        .to_owned()
}

struct Fixture {
    dir: tempfile::TempDir,
    service: Service,
    password: String,
}

impl Fixture {
    fn people(dir: &tempfile::TempDir) -> People {
        People::new(dir.path().join("users.yml"), None)
    }

    /// Eva, and an administrator who stays.
    fn new() -> Fixture {
        let dir = tempfile::tempdir().expect("dir");
        let password = Token::fresh(&crate::ring_crypto::RingCrypto)
            .expect("random")
            .expose()
            .to_owned();
        let people = Self::people(&dir);
        for (name, groups) in [("oma", &["losos-admins"][..]), ("eva", &[])] {
            people
                .add(name, name, "", &Secret::new(&password), groups)
                .expect("add");
        }
        let service = Service::new(people, Store::memory().expect("store"));
        Fixture {
            dir,
            service,
            password,
        }
    }

    fn sign_in(&self, origin: Origin<'_>, now: u64) -> Result<Token, Refusal> {
        self.service
            .sign_in("eva", &self.password, origin, true, now)
    }

    fn now() -> u64 {
        super::http::Asked::now()
    }
}

#[test]
fn an_unused_session_does_not_outlive_a_disabled_account() {
    let f = Fixture::new();
    let now = Fixture::now();
    let token = f.sign_in("192.0.2.1".into(), now).expect("signed in");
    let people = Fixture::people(&f.dir);
    people.set_disabled("eva", true, None).expect("disable");
    people.set_disabled("eva", false, None).expect("enable");
    let later = Fixture::now() + 2;
    let decision = |token: &Token| f.service.check(Some(token), "/", later).decision;
    assert_eq!(decision(&token), Decision::SignIn);
    let again = f.sign_in("192.0.2.1".into(), later).expect("signed in");
    assert_eq!(decision(&again), Decision::Allow);
}

#[test]
fn a_name_given_to_someone_else_brings_no_session_along() {
    let f = Fixture::new();
    let now = Fixture::now();
    let token = f.sign_in("192.0.2.1".into(), now).expect("signed in");
    let people = Fixture::people(&f.dir);
    people.remove("eva", None).expect("remove");
    let secret = Secret::new(&f.password);
    people
        .add("eva", "Another Eva", "", &secret, &[])
        .expect("add");
    let verdict = f.service.check(Some(&token), "/", now + 2);
    assert_eq!(verdict.decision, Decision::SignIn);
    assert!(verdict.person.is_none());
}

#[test]
fn an_unused_token_does_not_outlive_a_disabled_account() {
    let f = Fixture::new();
    let now = Fixture::now();
    let grants = Grants::memory().expect("grants");
    let pair = Pair {
        grant_id: "grant".into(),
        client: "losos-tui".into(),
        name: "eva".into(),
        scope: "openid".into(),
        host: "box.local".into(),
        level: Level::OneFactor,
        issued: now,
        access: ("digest".into(), now + 3_600),
        refresh: None,
    };
    grants.issue(&pair, None).expect("issued");
    let clients = Clients::default();
    let oauth = Oauth::new(clients, grants, Fixture::people(&f.dir));
    let row = oauth.grants.token("digest").expect("read").expect("kept");
    assert!(oauth.still_held(&row));
    let people = Fixture::people(&f.dir);
    people.set_disabled("eva", true, None).expect("disable");
    people.set_disabled("eva", false, None).expect("enable");
    assert!(!oauth.still_held(&row));
}

#[test]
fn not_knowing_the_second_step_keeps_the_box_closed() {
    let f = Fixture::new();
    let token = f.sign_in("192.0.2.1".into(), 10).expect("signed in");
    assert!(f.service.signed(Some(&token), 11).is_ok());
    f.service
        .store
        .db()
        .execute_batch(&["DROP TABLE passkeys", "DROP TABLE totp"])
        .expect("broken");
    let verdict = f.service.check(Some(&token), "/", 12);
    assert_eq!(verdict.decision, Decision::SignIn);
    let refused = f.service.signed(Some(&token), 12).err();
    assert_eq!(refused, Some(Gate::Unavailable));
}

#[test]
fn guesses_from_elsewhere_do_not_keep_the_person_out() {
    let f = Fixture::new();
    let guess = guess();
    let wrong = |address: &str, at| f.service.sign_in("eva", &guess, address, false, at);
    for at in 0..3 {
        assert_eq!(wrong("192.0.2.66", at), Err(Refusal::Wrong));
    }
    assert_eq!(wrong("192.0.2.66", 3), Err(Refusal::Banned));
    assert!(f.sign_in("192.0.2.7".into(), 4).is_ok());
}

#[test]
fn a_known_browser_is_let_in_past_every_ban_but_its_own() {
    let f = Fixture::new();
    f.sign_in("127.0.0.1".into(), 0).expect("signed in");
    let browser = f.service.greet_browser(None, "eva", 0).expect("known");
    // Guesses from many addresses, the person's own among them.
    let guess = guess();
    let wrong = |origin: Origin<'_>, at| f.service.sign_in("eva", &guess, origin, false, at);
    for source in 0..30 {
        let address = format!("198.51.100.{}", source / 3);
        let _ = wrong(address.as_str().into(), 1);
        let _ = wrong("127.0.0.1".into(), 1);
    }
    assert_eq!(f.sign_in("192.0.2.7".into(), 2), Err(Refusal::Banned));
    let known = Origin {
        address: "127.0.0.1",
        browser: Some(&browser),
    };
    assert!(f.sign_in(known, 2).is_ok());
    let kept = f.service.greet_browser(Some(browser.clone()), "eva", 2);
    assert_eq!(kept, Some(browser.clone()));
    let other = f.service.greet_browser(Some(browser.clone()), "oma", 2);
    assert!(other.is_some_and(|other| other != browser));
    for _ in 0..3 {
        assert_eq!(wrong(known, 3), Err(Refusal::Wrong));
    }
    assert_eq!(f.sign_in(known, 4), Err(Refusal::Banned));
}
